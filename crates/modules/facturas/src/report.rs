use super::{InvoiceService, append_invoice_search};
use crate::{
    InvoiceReport, InvoiceReportFilter, InvoiceReportRow, InvoiceReportTotals, InvoiceStatusTotals,
};
use bastion_core::CoreError;
use sqlx::{MySql, QueryBuilder};

const AMOUNTS: &[(&str, &str)] = &[
    ("subtotal", "$.totals.subtotal"),
    ("discounts", "$.totals.descuentos_rebajas"),
    ("isv_15", "$.totals.isv_15"),
    ("isv_18", "$.totals.isv_18"),
    ("total", "$.totals.total"),
    ("paid_total", "$.paid_total"),
    ("balance", "$.balance"),
];

fn report_query(columns: &str, filter: &InvoiceReportFilter) -> QueryBuilder<MySql> {
    let mut query = QueryBuilder::new(format!(
        "SELECT {columns} FROM facturas_drafts WHERE deleted_at IS NULL AND invoice_date BETWEEN "
    ));
    query
        .push_bind(filter.date_from)
        .push(" AND ")
        .push_bind(filter.date_to);
    append_invoice_search(&mut query, filter.search.as_deref());
    if let Some(status) = &filter.status {
        query.push(" AND status=").push_bind(status.clone());
    }
    query
}

impl InvoiceService {
    pub async fn report(
        &self,
        actor: u64,
        filter: &InvoiceReportFilter,
    ) -> Result<InvoiceReport, CoreError> {
        let (page, page_size) = filter.bounds()?;
        let mut tx = self.begin(actor, "ver").await?;
        let mut aggregates = String::from("CAST(COUNT(*) AS UNSIGNED) AS records");
        let mut columns = String::from(
            "id,invoice_number,client_name,order_number,CAST(invoice_date AS CHAR) AS invoice_date,status",
        );
        for &(alias, path) in AMOUNTS {
            let amount = format!("JSON_UNQUOTE(JSON_EXTRACT(calculation_json,'{path}'))");
            aggregates.push_str(&format!(
                ",CAST(COALESCE(SUM(CAST({amount} AS DECIMAL(30,2))),0) AS CHAR) AS {alias}"
            ));
            columns.push_str(&format!(",{amount} AS {alias}"));
        }
        let totals = report_query(&aggregates, filter)
            .build_query_as::<InvoiceReportTotals>()
            .fetch_one(&mut *tx)
            .await?;
        let status_totals = report_query(&format!("status,{aggregates}"), filter)
            .push(" GROUP BY status ORDER BY FIELD(status,'Borrador','Enviado','Pagado'),status")
            .build_query_as::<InvoiceStatusTotals>()
            .fetch_all(&mut *tx)
            .await?;
        let mut items = report_query(&columns, filter)
            .push(" ORDER BY invoice_date DESC,id DESC LIMIT ")
            .push_bind(page_size + 1)
            .push(" OFFSET ")
            .push_bind((page - 1) * page_size)
            .build_query_as::<InvoiceReportRow>()
            .fetch_all(&mut *tx)
            .await?;
        let has_more = items.len() > page_size as usize;
        items.truncate(page_size as usize);
        tx.commit().await?;
        Ok(InvoiceReport {
            items,
            totals,
            status_totals,
            page,
            page_size,
            has_more,
        })
    }
}
