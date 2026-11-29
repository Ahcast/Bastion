use super::ExpenseService;
use crate::{
    ExpenseCurrencyTotals, ExpenseMonthTotals, ExpenseReport, ExpenseReportFilter, ExpenseReportRow,
};
use bastion_core::CoreError;
use sqlx::{MySql, QueryBuilder};

const TOTALS: &str = "currency,CAST(COUNT(*) AS UNSIGNED) AS records,
    CAST(SUM(taxable_amount) AS CHAR) AS taxable_amount,
    CAST(SUM(exempt_amount) AS CHAR) AS exempt_amount,
    CAST(SUM(isv_15) AS CHAR) AS isv_15,
    CAST(SUM(total) AS CHAR) AS total";

fn report_query(columns: &str, filter: &ExpenseReportFilter) -> QueryBuilder<MySql> {
    let mut query = QueryBuilder::new(format!(
        "SELECT {columns} FROM gastos_records WHERE deleted_at IS NULL AND expense_date BETWEEN "
    ));
    query
        .push_bind(filter.date_from)
        .push(" AND ")
        .push_bind(filter.date_to);
    if let Some(term) = filter.search() {
        query
            .push(" AND (LOCATE(")
            .push_bind(term.to_owned())
            .push(",invoice_number)>0 OR LOCATE(")
            .push_bind(term.to_owned())
            .push(",provider)>0)");
    }
    query
}

impl ExpenseService {
    pub async fn report(
        &self,
        actor: u64,
        filter: &ExpenseReportFilter,
    ) -> Result<ExpenseReport, CoreError> {
        let (page, page_size) = filter.bounds()?;
        let mut tx = self.begin(actor, "ver").await?;
        let totals = report_query(TOTALS, filter)
            .push(" GROUP BY currency ORDER BY currency")
            .build_query_as::<ExpenseCurrencyTotals>()
            .fetch_all(&mut *tx)
            .await?;
        let monthly_totals = report_query(
            &format!("DATE_FORMAT(expense_date,'%Y-%m') AS month,{TOTALS}"),
            filter,
        )
        .push(" GROUP BY month,currency ORDER BY month,currency")
        .build_query_as::<ExpenseMonthTotals>()
        .fetch_all(&mut *tx)
        .await?;
        let mut items = report_query(
            "id,invoice_number,CAST(expense_date AS CHAR) AS expense_date,provider,currency,
             CAST(taxable_amount AS CHAR) AS taxable_amount,CAST(exempt_amount AS CHAR) AS exempt_amount,
             CAST(isv_15 AS CHAR) AS isv_15,CAST(total AS CHAR) AS total",
            filter,
        )
        .push(" ORDER BY expense_date DESC,id DESC LIMIT ")
        .push_bind(page_size + 1)
        .push(" OFFSET ")
        .push_bind((page - 1) * page_size)
        .build_query_as::<ExpenseReportRow>()
        .fetch_all(&mut *tx)
        .await?;
        let has_more = items.len() > page_size as usize;
        items.truncate(page_size as usize);
        tx.commit().await?;
        Ok(ExpenseReport {
            items,
            totals,
            monthly_totals,
            page,
            page_size,
            has_more,
        })
    }
}
