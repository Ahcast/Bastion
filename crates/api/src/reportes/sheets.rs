use bastion_facturas::InvoiceReport;
use bastion_gastos::ExpenseReport;
use bastion_ordenes_compra::OrderReport;
use bastion_reportes::{SpreadsheetCell, SpreadsheetSheet};

fn text(value: &str) -> SpreadsheetCell {
    SpreadsheetCell::Text(value.to_owned())
}

fn number(value: impl ToString) -> SpreadsheetCell {
    SpreadsheetCell::Number(value.to_string())
}

fn document_percent(count: u64, total: u64) -> SpreadsheetCell {
    let tenths = (u128::from(count) * 1000 + u128::from(total) / 2)
        .checked_div(u128::from(total))
        .unwrap_or(0);
    number(format!("{}.{:01}", tenths / 10, tenths % 10))
}

pub(super) fn order_sheets(report: &OrderReport) -> Vec<SpreadsheetSheet> {
    let states = report
        .status_totals
        .iter()
        .map(|group| {
            let t = &group.totals;
            vec![
                text(&group.status),
                number(t.records),
                document_percent(t.records, report.totals.records),
                number(&t.subtotal),
                number(&t.isv),
                number(&t.total),
                number(&t.products_investment),
                number(&t.other_expenses),
                number(&t.investment_total),
                number(&t.profit),
            ]
        })
        .collect();
    let pending = report
        .pending
        .items
        .iter()
        .map(|item| {
            vec![
                text(&item.order_id.to_string()),
                text(&item.n_orders),
                text(&item.order_date),
                text(&item.client_name),
                text(&item.order_status),
                number(item.line_number),
                text(&item.description),
                text(&item.supplier_name),
                number(item.quantity),
            ]
        })
        .collect();
    vec![
        SpreadsheetSheet {
            name: "Por estado",
            headers: &[
                "Estado",
                "Órdenes",
                "% de órdenes filtradas",
                "Subtotal HNL",
                "ISV HNL",
                "Venta total HNL",
                "Inversión productos HNL",
                "Otros gastos HNL",
                "Inversión total HNL",
                "Utilidad HNL",
            ],
            rows: states,
        },
        SpreadsheetSheet {
            name: "Ítems pendientes",
            headers: &[
                "ID orden",
                "N.º orden",
                "Fecha",
                "Cliente",
                "Estado de la orden",
                "Línea",
                "Descripción",
                "Proveedor",
                "Unidades pendientes de compra",
            ],
            rows: pending,
        },
    ]
}

pub(super) fn invoice_sheets(report: &InvoiceReport) -> Vec<SpreadsheetSheet> {
    let rows = report
        .status_totals
        .iter()
        .map(|group| {
            let t = &group.totals;
            vec![
                text(&group.status),
                number(t.records),
                document_percent(t.records, report.totals.records),
                number(&t.subtotal),
                number(&t.discounts),
                number(&t.isv_15),
                number(&t.isv_18),
                number(&t.total),
                number(&t.paid_total),
                number(&t.balance),
            ]
        })
        .collect();
    vec![SpreadsheetSheet {
        name: "Por estado",
        headers: &[
            "Estado",
            "Facturas",
            "% de facturas filtradas",
            "Subtotal HNL",
            "Descuentos HNL",
            "ISV 15% HNL",
            "ISV 18% HNL",
            "Total HNL",
            "Pagado HNL",
            "Saldo HNL",
        ],
        rows,
    }]
}

pub(super) fn expense_sheets(report: &ExpenseReport) -> Vec<SpreadsheetSheet> {
    let rows = report
        .monthly_totals
        .iter()
        .map(|group| {
            let t = &group.totals;
            vec![
                text(&group.month),
                text(&t.currency),
                number(t.records),
                number(&t.taxable_amount),
                number(&t.exempt_amount),
                number(&t.isv_15),
                number(&t.total),
            ]
        })
        .collect();
    vec![SpreadsheetSheet {
        name: "Por mes y moneda",
        headers: &[
            "Mes",
            "Moneda",
            "Gastos",
            "Base gravada",
            "Base exenta",
            "ISV 15%",
            "Total",
        ],
        rows,
    }]
}
