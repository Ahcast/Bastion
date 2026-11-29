#![forbid(unsafe_code)]

mod calculation;
mod service;
pub use calculation::{OrderCalculation, OrderTotals, calculate};
pub use service::{
    MAX_DOCUMENT_BYTES, OrderDocument, OrderDocumentContent, OrderDocumentInput,
    OrderDocumentWrite, OrderDocuments,
};
pub use service::{OrderService, quote_order_input};

use bastion_core::CoreError;
use chrono::{Datelike, NaiveDate};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Deserialize, Serialize, PartialEq, Eq)]
pub enum ProductStatus {
    Pendiente,
    Comprado,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct OrderProduct {
    #[serde(default)]
    pub line_id: String,
    #[serde(default)]
    pub id_supplier: Option<u64>,
    #[serde(default)]
    pub supplier_name: String,
    pub description: String,
    pub cantidad: u32,
    // Legacy names: sale_price is cost; purchase_price is selling price.
    pub sale_price: String,
    pub purchase_price: String,
    pub tracking: String,
    pub isv: bool,
    pub status: ProductStatus,
    pub coments: String,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct OrderExpense {
    pub description: String,
    pub amount: String,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct OrderInput {
    pub n_orders: String,
    pub n_bill: String,
    pub order_date: NaiveDate,
    pub received_date: Option<NaiveDate>,
    pub client_name: String,
    pub client_rtn: String,
    pub id_destination: Option<u64>,
    pub comments: String,
    pub products: Vec<OrderProduct>,
    pub expenses: Vec<OrderExpense>,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct PurchaseOrder {
    #[serde(default)]
    pub source_quote: Option<bastion_cotizaciones::QuoteOrigin>,
    pub id: u64,
    pub version: u64,
    pub status: String,
    pub currency: String,
    pub data: OrderInput,
    pub calculation: OrderCalculation,
}

#[derive(Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct OrderFilter {
    pub search: Option<String>,
    pub client: Option<String>,
    pub date_from: Option<NaiveDate>,
    pub date_to: Option<NaiveDate>,
    pub status: Option<String>,
    pub min_total: Option<String>,
    pub max_total: Option<String>,
    pub page: Option<u32>,
    pub page_size: Option<u32>,
}
impl OrderFilter {
    pub fn bounds(&self) -> Result<(u32, u32), CoreError> {
        let page = self.page.unwrap_or(1);
        let size = self.page_size.unwrap_or(25);
        if !(1..=10000).contains(&page)
            || !(1..=100).contains(&size)
            || self
                .search
                .as_ref()
                .is_some_and(|s| s.chars().count() > 200)
            || self
                .status
                .as_deref()
                .is_some_and(|s| !["Pendiente", "Listo", "Entregado"].contains(&s))
            || self
                .client
                .as_ref()
                .is_some_and(|s| s.chars().count() > 200)
            || self
                .date_from
                .is_some_and(|date| !(1000..=9999).contains(&date.year()))
            || self
                .date_to
                .is_some_and(|date| !(1000..=9999).contains(&date.year()))
            || matches!((self.date_from, self.date_to), (Some(from), Some(to)) if from > to)
        {
            return Err(CoreError::Invalid);
        }
        let min = self
            .min_total
            .as_deref()
            .map(calculation::decimal)
            .transpose()?;
        let max = self
            .max_total
            .as_deref()
            .map(calculation::decimal)
            .transpose()?;
        if matches!((min, max), (Some(a), Some(b)) if a > b) {
            return Err(CoreError::Invalid);
        }
        Ok((page, size))
    }
}

#[derive(Serialize)]
pub struct OrderPage {
    pub items: Vec<OrderSummary>,
    pub page: u32,
    pub page_size: u32,
    pub has_more: bool,
}
#[derive(Serialize, sqlx::FromRow)]
pub struct OrderSummary {
    pub id: u64,
    pub version: u64,
    pub n_orders: String,
    pub n_bill: String,
    pub client_name: String,
    pub order_date: String,
    pub status: String,
    pub total: String,
}

#[derive(Debug, Serialize, sqlx::FromRow)]
pub struct Destination {
    pub id: u64,
    pub version: u64,
    pub destination: String,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DestinationInput {
    pub destination: String,
}

#[derive(Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct OrderReportFilter {
    pub date_from: chrono::NaiveDate,
    pub date_to: chrono::NaiveDate,
    pub search: Option<String>,
    pub status: Option<String>,
    pub page: Option<u32>,
    pub pending_page: Option<u32>,
    pub page_size: Option<u32>,
}

impl OrderReportFilter {
    pub fn bounds(&self) -> Result<(u32, u32), CoreError> {
        let page = self.page.unwrap_or(1);
        let page_size = self.page_size.unwrap_or(25);
        if !(1000..=9999).contains(&self.date_from.year())
            || !(1000..=9999).contains(&self.date_to.year())
            || self.date_from > self.date_to
            || self
                .date_to
                .signed_duration_since(self.date_from)
                .num_days()
                > 365
            || self
                .search
                .as_ref()
                .is_some_and(|value| value.chars().count() > 200)
            || !(1..=10000).contains(&page)
            || !(1..=10000).contains(&self.pending_page.unwrap_or(1))
            || !(1..=1000).contains(&page_size)
            || self
                .status
                .as_deref()
                .is_some_and(|status| !["Pendiente", "Listo", "Entregado"].contains(&status))
        {
            return Err(CoreError::Invalid);
        }
        Ok((page, page_size))
    }
}

#[derive(Debug, Serialize, sqlx::FromRow)]
pub struct OrderReportRow {
    pub id: u64,
    pub n_orders: String,
    pub n_bill: String,
    pub client_name: String,
    pub order_date: String,
    pub status: String,
    pub subtotal: String,
    pub isv: String,
    pub total: String,
    pub products_investment: String,
    pub other_expenses: String,
    pub investment_total: String,
    pub profit: String,
}

#[derive(Debug, Serialize, sqlx::FromRow)]
pub struct OrderReportTotals {
    pub records: u64,
    pub subtotal: String,
    pub isv: String,
    pub total: String,
    pub products_investment: String,
    pub other_expenses: String,
    pub investment_total: String,
    pub profit: String,
}

#[derive(Debug, Serialize)]
pub struct PendingOrderItem {
    pub order_id: u64,
    pub n_orders: String,
    pub order_date: String,
    pub client_name: String,
    pub order_status: String,
    pub line_number: u32,
    pub description: String,
    pub supplier_name: String,
    pub quantity: u32,
}

#[derive(Debug, Serialize)]
pub struct PendingOrderItems {
    pub records: u64,
    pub units: u64,
    pub page: u32,
    pub page_size: u32,
    pub has_more: bool,
    pub items: Vec<PendingOrderItem>,
}

#[derive(Debug, Serialize, sqlx::FromRow)]
pub struct OrderStatusTotals {
    pub status: String,
    #[serde(flatten)]
    #[sqlx(flatten)]
    pub totals: OrderReportTotals,
}

#[derive(Debug, Serialize)]
pub struct OrderReport {
    pub items: Vec<OrderReportRow>,
    pub totals: OrderReportTotals,
    pub status_totals: Vec<OrderStatusTotals>,
    pub pending: PendingOrderItems,
    pub page: u32,
    pub page_size: u32,
    pub has_more: bool,
}

#[cfg(test)]
mod list_filter_tests {
    use super::*;
    #[test]
    fn rejects_invalid_date_ranges_status_and_long_client() {
        for filter in [
            OrderFilter {
                date_from: Some("2026-11-16".parse().unwrap()),
                date_to: Some("2026-11-01".parse().unwrap()),
                ..Default::default()
            },
            OrderFilter {
                date_from: Some("0999-12-31".parse().unwrap()),
                ..Default::default()
            },
            OrderFilter {
                status: Some("unknown".into()),
                ..Default::default()
            },
            OrderFilter {
                client: Some("a".repeat(201)),
                ..Default::default()
            },
        ] {
            assert!(filter.bounds().is_err());
        }
        assert!(
            OrderFilter {
                date_from: Some("2026-11-16".parse().unwrap()),
                date_to: Some("2026-11-16".parse().unwrap()),
                ..Default::default()
            }
            .bounds()
            .is_ok()
        );
    }
}
