use super::{OrderService, append_order_search};
use crate::{
    OrderReport, OrderReportFilter, OrderReportRow, OrderReportTotals, OrderStatusTotals,
    PendingOrderItem, PendingOrderItems, ProductStatus,
};
use bastion_core::CoreError;
use futures_util::TryStreamExt;
use sqlx::{MySql, QueryBuilder, Transaction, types::Json};

const AMOUNTS: &[(&str, &str)] = &[
    ("subtotal", "subtotal"),
    ("isv", "tax"),
    ("total", "total"),
    ("products_investment", "products_investment"),
    ("other_expenses", "other_expenses"),
    ("investment_total", "investment_total"),
    ("profit", "profit"),
];

fn report_query(columns: &str, filter: &OrderReportFilter) -> QueryBuilder<MySql> {
    let mut query = QueryBuilder::new(format!(
        "SELECT {columns} FROM ordenes_orders WHERE archived_at IS NULL AND order_date BETWEEN "
    ));
    query
        .push_bind(filter.date_from)
        .push(" AND ")
        .push_bind(filter.date_to);
    append_order_search(&mut query, filter.search.as_deref());
    if let Some(status) = &filter.status {
        query.push(" AND status=").push_bind(status.clone());
    }
    query
}

impl OrderService {
    pub async fn report(
        &self,
        actor: u64,
        filter: &OrderReportFilter,
    ) -> Result<OrderReport, CoreError> {
        let (page, page_size) = filter.bounds()?;
        let mut tx = self.begin(actor, "documentos", "ver").await?;
        let mut aggregates = String::from("CAST(COUNT(*) AS UNSIGNED) AS records");
        let mut columns = String::from(
            "id,n_orders,n_bill,client_name,CAST(order_date AS CHAR) AS order_date,status",
        );
        for &(alias, key) in AMOUNTS {
            let amount = format!("JSON_UNQUOTE(JSON_EXTRACT(calculation_json,'$.totals.{key}'))");
            aggregates.push_str(&format!(
                ",CAST(COALESCE(SUM(CAST({amount} AS DECIMAL(30,2))),0) AS CHAR) AS {alias}"
            ));
            columns.push_str(&format!(",{amount} AS {alias}"));
        }
        let totals = report_query(&aggregates, filter)
            .build_query_as::<OrderReportTotals>()
            .fetch_one(&mut *tx)
            .await?;
        let status_totals = report_query(&format!("status,{aggregates}"), filter)
            .push(" GROUP BY status ORDER BY FIELD(status,'Pendiente','Listo','Entregado'),status")
            .build_query_as::<OrderStatusTotals>()
            .fetch_all(&mut *tx)
            .await?;
        let mut items = report_query(&columns, filter)
            .push(" ORDER BY order_date DESC,id DESC LIMIT ")
            .push_bind(page_size + 1)
            .push(" OFFSET ")
            .push_bind((page - 1) * page_size)
            .build_query_as::<OrderReportRow>()
            .fetch_all(&mut *tx)
            .await?;
        let has_more = items.len() > page_size as usize;
        items.truncate(page_size as usize);
        let pending = pending_items(&mut tx, filter, page_size).await?;
        tx.commit().await?;
        Ok(OrderReport {
            items,
            totals,
            status_totals,
            pending,
            page,
            page_size,
            has_more,
        })
    }
}

#[derive(serde::Deserialize)]
struct PendingProduct {
    status: ProductStatus,
    description: String,
    #[serde(default)]
    supplier_name: String,
    cantidad: u32,
}

#[derive(sqlx::FromRow)]
struct PendingOrder {
    id: u64,
    n_orders: String,
    order_date: String,
    client_name: String,
    status: String,
    products: Json<Vec<PendingProduct>>,
}

async fn pending_items(
    tx: &mut Transaction<'_, MySql>,
    filter: &OrderReportFilter,
    page_size: u32,
) -> Result<PendingOrderItems, CoreError> {
    let page = filter.pending_page.unwrap_or(1);
    let offset = u64::from(page - 1) * u64::from(page_size);
    let mut result = PendingOrderItems {
        records: 0,
        units: 0,
        items: Vec::new(),
        page,
        page_size,
        has_more: false,
    };
    // MySQL 5.7 stores up to 200 products per order in JSON. Stream qualifying
    // orders in display order so only the requested page of lines is retained.
    let mut query = report_query(
        "id,n_orders,CAST(order_date AS CHAR) AS order_date,client_name,status,JSON_EXTRACT(data_json,'$.products') AS products",
        filter,
    );
    query.push(" AND JSON_SEARCH(data_json,'one','Pendiente',NULL,'$.products[*].status') IS NOT NULL ORDER BY order_date DESC,id DESC");
    let mut orders = query.build_query_as::<PendingOrder>().fetch(&mut **tx);
    while let Some(order) = orders.try_next().await? {
        for (index, product) in order.products.0.into_iter().enumerate() {
            if product.status != ProductStatus::Pendiente {
                continue;
            }
            if result.records >= offset && result.items.len() < page_size as usize {
                result.items.push(PendingOrderItem {
                    order_id: order.id,
                    n_orders: order.n_orders.clone(),
                    order_date: order.order_date.clone(),
                    client_name: order.client_name.clone(),
                    order_status: order.status.clone(),
                    line_number: index as u32 + 1,
                    description: product.description,
                    supplier_name: product.supplier_name,
                    quantity: product.cantidad,
                });
            }
            result.records += 1;
            result.units += u64::from(product.cantidad);
        }
    }
    result.has_more = result.records > offset + u64::from(page_size);
    Ok(result)
}
