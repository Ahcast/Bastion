use bastion_core::{CoreError, CoreService, DashboardPeriod, Database};
use bastion_ordenes_compra::{DestinationInput, OrderFilter, OrderInput, OrderService};
use sqlx::mysql::MySqlPoolOptions;

fn input() -> OrderInput {
    serde_json::from_value(serde_json::json!({"n_orders":"OC-1","n_bill":"","order_date":"2026-10-23","received_date":null,"client_name":"Cliente % _","client_rtn":"","id_destination":1,"comments":"Privado","products":[{"description":"Equipo","cantidad":2,"sale_price":"60","purchase_price":"100","tracking":"","isv":true,"status":"Pendiente","coments":""}],"expenses":[{"description":"Flete","amount":"5"}]})).unwrap()
}
#[tokio::test]
async fn mysql57_orders_destinations_atomicity_permissions_and_conflicts() {
    let Ok(url) = std::env::var("BASTION_ORDENES_TEST_URL") else {
        eprintln!("Requires isolated BASTION_ORDENES_TEST_URL; CI supplies it.");
        return;
    };
    let pool = MySqlPoolOptions::new()
        .max_connections(5)
        .connect(&url)
        .await
        .unwrap();
    let database = Database::from_test_pool(pool.clone());
    database.migrate().await.unwrap();
    let core = CoreService::new(database.clone(), "x".repeat(32), [1; 32]).unwrap();
    let service = OrderService::new(database.clone(), core.admin());
    service.synchronize_release(true).await.unwrap();
    let allowed: bool = sqlx::query_scalar(
        "SELECT environment_allowed FROM module_registry WHERE module_id='ordenes_compra'",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    assert!(!allowed);
    OrderService::migrate(&database).await.unwrap();
    OrderService::migrate(&database).await.unwrap();
    sqlx::query("INSERT INTO persons (id,full_name) VALUES (1,'Admin test'),(2,'Viewer test')")
        .execute(&pool)
        .await
        .unwrap();
    sqlx::query("INSERT INTO roles (id,name) VALUES (2,'Viewer')")
        .execute(&pool)
        .await
        .unwrap();
    sqlx::query("INSERT INTO users (id,person_id,role_id,email,status) VALUES (1,1,1,'admin@example.test','active'),(2,2,2,'viewer@example.test','active')").execute(&pool).await.unwrap();
    service.synchronize_release(true).await.unwrap();
    assert!(matches!(
        service.list(1, &OrderFilter::default()).await,
        Err(CoreError::NotFound)
    ));
    core.admin()
        .set_module_enabled(1, "ordenes_compra", true)
        .await
        .unwrap();
    assert!(
        matches!(
            service.create(1, "synthetic-key-0001", input()).await,
            Err(CoreError::Invalid)
        ),
        "destination must exist"
    );
    let count: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM ordenes_orders")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(count, 0);
    let a = service
        .save_destination(
            1,
            None,
            None,
            DestinationInput {
                destination: "  Oficina   central ".into(),
            },
        )
        .await
        .unwrap();
    assert_eq!(a.destination, "Oficina central");
    let b = service
        .save_destination(
            1,
            None,
            None,
            DestinationInput {
                destination: "OFICINA CENTRAL".into(),
            },
        )
        .await
        .unwrap();
    assert_eq!(a.id, b.id);
    service
        .save_destination(
            1,
            Some(a.id),
            Some(1),
            DestinationInput {
                destination: "Centro".into(),
            },
        )
        .await
        .unwrap();
    assert!(matches!(
        service
            .save_destination(
                1,
                Some(a.id),
                Some(1),
                DestinationInput {
                    destination: "Obsoleto".into()
                }
            )
            .await,
        Err(CoreError::PreconditionFailed)
    ));
    assert!(matches!(
        service.destinations(2).await,
        Err(CoreError::Forbidden)
    ));
    sqlx::query("INSERT INTO role_permissions (role_id,module_id,scope_hash,scope_key,capability) VALUES (2,'ordenes_compra',UNHEX(SHA2('documentos',256)),'documentos','ver')").execute(&pool).await.unwrap();
    assert!(service.destinations(2).await.is_ok());
    assert!(matches!(
        service
            .save_destination(
                2,
                None,
                None,
                DestinationInput {
                    destination: "Prohibido".into()
                }
            )
            .await,
        Err(CoreError::Forbidden)
    ));
    assert!(matches!(
        service.create(2, "synthetic-key-0001", input()).await,
        Err(CoreError::Forbidden)
    ));
    let (a, b) = tokio::join!(
        service.create(1, "synthetic-key-0001", input()),
        service.create(1, "synthetic-key-0001", input())
    );
    let a = a.unwrap();
    assert_eq!(a.id, b.unwrap().id);
    let dashboard = service.dashboard(1, DashboardPeriod::All).await.unwrap();
    assert_eq!(dashboard["metrics"]["total"], 1);
    assert_eq!(dashboard["recent"][0]["n_orders"], "OC-1");
    assert_eq!(a.calculation.totals.total, "230.00");
    assert_eq!(a.calculation.totals.investment_total, "125.00");
    let mut changed = input();
    changed.comments = "Actualizado".into();
    assert!(matches!(
        service
            .create(1, "synthetic-key-0001", changed.clone())
            .await,
        Err(CoreError::Conflict)
    ));
    let (first, second) = tokio::join!(
        service.replace(1, a.id, 1, changed),
        service.replace(1, a.id, 1, input())
    );
    assert_eq!(usize::from(first.is_ok()) + usize::from(second.is_ok()), 1);
    assert!(matches!(
        if first.is_err() {
            first.unwrap_err()
        } else {
            second.unwrap_err()
        },
        CoreError::PreconditionFailed
    ));
    assert_eq!(
        service
            .create(1, "synthetic-key-0001", input())
            .await
            .unwrap()
            .version,
        1
    );
    assert_eq!(service.detail(2, a.id).await.unwrap().version, 2);
    // Combined filters are applied by SQL before pagination, with inclusive dates.
    for (client, from, to, status, expected) in [
        ("% _", "2026-10-23", "2026-10-23", "Pendiente", 1),
        ("missing-client", "2026-10-23", "2026-10-23", "Pendiente", 0),
        ("% _", "2026-10-24", "2026-10-25", "Pendiente", 0),
        ("% _", "2026-10-20", "2026-10-21", "Pendiente", 0),
        ("% _", "2026-10-23", "2026-10-23", "Entregado", 0),
    ] {
        let page = service
            .list(
                2,
                &OrderFilter {
                    client: Some(client.into()),
                    date_from: Some(from.parse().unwrap()),
                    date_to: Some(to.parse().unwrap()),
                    status: Some(status.into()),
                    ..Default::default()
                },
            )
            .await
            .unwrap();
        assert_eq!(
            page.items.len(),
            expected,
            "combined filters: {client}/{from}/{to}/{status}"
        );
    }
    for (search, expected) in [("%", 1), ("_", 1), ("' OR 1=1 --", 0)] {
        assert_eq!(
            service
                .list(
                    2,
                    &OrderFilter {
                        search: Some(search.into()),
                        ..Default::default()
                    }
                )
                .await
                .unwrap()
                .items
                .len(),
            expected
        );
    }
    assert!(
        service
            .list(
                2,
                &OrderFilter {
                    min_total: Some("231".into()),
                    ..Default::default()
                }
            )
            .await
            .unwrap()
            .items
            .is_empty()
    );
    let events:i64=sqlx::query_scalar("SELECT COUNT(*) FROM audit_events WHERE module_id='ordenes_compra' AND action='order.create'").fetch_one(&pool).await.unwrap();
    assert_eq!(events, 1);
    // Search every product description, once per order, without matching unrelated JSON fields.
    let current = service.detail(1, a.id).await.unwrap();
    let mut searchable = current.data.clone();
    searchable.comments = "hidden-token-987".into();
    searchable.products[0].tracking = "hidden-token-987".into();
    let mut part = searchable.products[0].clone();
    part.line_id.clear();
    part.description = "Tarjeta ZX-4400 rev A 100%_!".into();
    part.cantidad = 0;
    searchable.products.extend([part.clone(), part]);
    let searchable = service
        .replace(1, a.id, current.version, searchable)
        .await
        .unwrap();
    for (term, count) in [
        ("zx-44", 1),
        ("ZX-4400 rev a 100%_!", 1),
        ("%_!", 1),
        ("ZX-4400 rev A 100ab!", 0),
        ("hidden-token-987", 0),
    ] {
        let result = service
            .list(
                2,
                &OrderFilter {
                    search: Some(term.into()),
                    page_size: Some(1),
                    ..Default::default()
                },
            )
            .await
            .unwrap();
        assert_eq!(result.items.len(), count, "search: {term}");
        assert!(
            !result.has_more,
            "matching several products must not duplicate an order"
        );
    }
    let filter = OrderFilter {
        search: Some("ZX-4400".into()),
        page: Some(2),
        page_size: Some(1),
        ..Default::default()
    };
    assert!(service.list(2, &filter).await.unwrap().items.is_empty());
    assert!(
        service
            .list(
                2,
                &OrderFilter {
                    search: Some("zx-44".into()),
                    min_total: Some("231".into()),
                    ..Default::default()
                }
            )
            .await
            .unwrap()
            .items
            .is_empty()
    );
    let report = service
        .report(
            2,
            &bastion_ordenes_compra::OrderReportFilter {
                search: Some("zx-44".into()),
                date_from: searchable.data.order_date,
                date_to: searchable.data.order_date,
                ..Default::default()
            },
        )
        .await
        .unwrap();
    assert_eq!(report.items.len(), 1);
    assert_eq!(report.totals.records, 1);
    assert_eq!(report.items[0].id, a.id);
    assert_eq!(report.status_totals.len(), 1);
    assert_eq!(report.status_totals[0].status, report.items[0].status);
    assert_eq!(report.status_totals[0].totals.total, report.totals.total);
    assert_eq!(report.pending.records, 3);
    assert_eq!(report.pending.units, 2);
    assert_eq!(report.pending.items[0].description, "Equipo");
    assert_eq!(report.pending.items[0].quantity, 2);
    assert_eq!(report.pending.items[2].line_number, 3);
    // A supplier selection is canonical, authorized and preserved independently of catalog changes.
    bastion_proveedores::SupplierService::migrate(&database)
        .await
        .unwrap();
    let suppliers = bastion_proveedores::SupplierService::new(database.clone(), core.admin());
    suppliers.synchronize_release(true).await.unwrap();
    core.admin()
        .set_module_enabled(1, "proveedores", true)
        .await
        .unwrap();
    let supplier = suppliers
        .create(
            1,
            "order-supplier-create-01",
            bastion_proveedores::SupplierInput {
                supplier_name: "Proveedor original".into(),
                ..Default::default()
            },
        )
        .await
        .unwrap();
    sqlx::query("INSERT INTO role_permissions(role_id,module_id,scope_hash,scope_key,capability) VALUES(2,'ordenes_compra',UNHEX(SHA2('documentos',256)),'documentos','editar')").execute(&pool).await.unwrap();
    let current = service.detail(1, a.id).await.unwrap();
    let mut selected = current.data.clone();
    selected.products[0].id_supplier = Some(supplier.id);
    selected.products[0].supplier_name = "Nombre falsificado".into();
    assert!(matches!(
        service
            .replace(2, a.id, current.version, selected.clone())
            .await,
        Err(CoreError::Forbidden)
    ));
    sqlx::query("INSERT INTO role_permissions(role_id,module_id,scope_hash,scope_key,capability) VALUES(2,'proveedores',UNHEX(SHA2('catalogo',256)),'catalogo','ver')").execute(&pool).await.unwrap();
    let saved = service
        .replace(2, a.id, current.version, selected.clone())
        .await
        .unwrap();
    assert_eq!(saved.data.products[0].supplier_name, "Proveedor original");
    let mut new = input();
    new.products[0].id_supplier = Some(supplier.id);
    new.products[0].supplier_name = "Ignorar".into();
    let created = service
        .create(2, "order-supplier-linked-01", new.clone())
        .await
        .unwrap();
    assert_eq!(created.data.products[0].supplier_name, "Proveedor original");
    suppliers
        .replace(
            1,
            supplier.id,
            supplier.version,
            bastion_proveedores::SupplierInput {
                supplier_name: "Proveedor renombrado".into(),
                ..Default::default()
            },
        )
        .await
        .unwrap();
    core.admin()
        .set_module_enabled(1, "proveedores", false)
        .await
        .unwrap();
    assert_eq!(
        service
            .create(2, "order-supplier-linked-01", new)
            .await
            .unwrap()
            .id,
        created.id
    );
    let mut keep = saved.data.clone();
    keep.products[0].supplier_name = "Cambiar sin permiso".into();
    let kept = service.replace(2, a.id, saved.version, keep).await.unwrap();
    assert_eq!(kept.data.products[0].supplier_name, "Proveedor original");
    let cloned = service
        .clone_order(2, a.id, kept.version, "order-supplier-clone-01")
        .await
        .unwrap();
    assert_eq!(cloned.data.products[0].id_supplier, Some(supplier.id));
    assert_eq!(cloned.data.products[0].supplier_name, "Proveedor original");
    let mut clear = kept.data.clone();
    clear.products[0].id_supplier = None;
    let cleared = service.replace(2, a.id, kept.version, clear).await.unwrap();
    assert!(cleared.data.products[0].supplier_name.is_empty());
    core.admin()
        .set_module_enabled(1, "proveedores", true)
        .await
        .unwrap();
    let mut missing = cleared.data.clone();
    missing.products[0].id_supplier = Some(supplier.id + 999);
    assert!(matches!(
        service.replace(2, a.id, cleared.version, missing).await,
        Err(CoreError::NotFound)
    ));
    assert_eq!(
        service.detail(2, a.id).await.unwrap().version,
        cleared.version
    );
    core.admin()
        .set_module_enabled(1, "ordenes_compra", false)
        .await
        .unwrap();
    assert!(matches!(
        service.detail(1, a.id).await,
        Err(CoreError::NotFound)
    ));
    assert!(matches!(
        service.destinations(1).await,
        Err(CoreError::NotFound)
    ));
    let count: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM ordenes_orders")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(count, 3);
}
