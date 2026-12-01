use crate::{
    Expedient, TenderService,
    service::{bump, editable, event, load},
};
use bastion_core::CoreError;
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

pub const BASIC_COLUMNS: [&str; 5] = [
    "descripcion",
    "fecha_entrega",
    "cantidad",
    "unidad",
    "precio_unitario",
];
const STANDARD_COLUMNS: [&str; 11] = [
    "numero",
    "descripcion",
    "pais_origen",
    "fecha_entrega",
    "cantidad",
    "unidad",
    "precio_unitario",
    "transporte",
    "subtotal",
    "isv",
    "total",
];

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PriceColumn {
    pub key: String,
    pub label: String,
    pub visible: bool,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PriceColumnsInput {
    pub columns: Vec<PriceColumn>,
}

pub(crate) fn valid_custom_key(key: &str) -> bool {
    key.starts_with("custom_")
        && key.len() <= 64
        && key.len() > 7
        && key
            .bytes()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == b'_')
}

pub(crate) fn validate(columns: &[PriceColumn]) -> Result<(), CoreError> {
    validate_stored(columns)?;
    if columns.iter().filter(|c| valid_custom_key(&c.key)).count() > 12 {
        return Err(CoreError::Invalid);
    }
    Ok(())
}

// Previously accepted API configurations remain readable/renderable. Enforce
// the documented custom limit on new saves without deleting historical values.
pub(crate) fn validate_stored(columns: &[PriceColumn]) -> Result<(), CoreError> {
    if columns.len() > 24
        || !columns.iter().any(|c| c.visible)
        || columns.iter().filter(|c| c.visible).count() > 16
    {
        return Err(CoreError::Invalid);
    }
    let mut keys = BTreeSet::new();
    for column in columns {
        if !keys.insert(&column.key)
            || (!STANDARD_COLUMNS.contains(&column.key.as_str()) && !valid_custom_key(&column.key))
            || column.label.trim().is_empty()
            || column.label.chars().count() > 80
            || column.label.chars().any(char::is_control)
        {
            return Err(CoreError::Invalid);
        }
    }
    if BASIC_COLUMNS
        .iter()
        .any(|key| !columns.iter().any(|c| c.key == *key))
    {
        return Err(CoreError::Invalid);
    }
    Ok(())
}

pub(crate) fn basic_columns() -> Vec<PriceColumn> {
    BASIC_COLUMNS
        .into_iter()
        .zip([
            "Descripción",
            "Entrega",
            "Cantidad",
            "Unidad",
            "Precio unitario",
        ])
        .map(|(key, label)| PriceColumn {
            key: key.into(),
            label: label.into(),
            visible: true,
        })
        .collect()
}

impl TenderService {
    pub async fn save_price_columns(
        &self,
        actor: u64,
        id: u64,
        version: u64,
        input: PriceColumnsInput,
    ) -> Result<Expedient, CoreError> {
        validate(&input.columns)?;
        let mut tx = self.begin(actor, "editar").await?;
        let current = load(&mut tx, id).await?;
        editable(&current, version)?;
        let json = serde_json::to_value(input.columns).map_err(|_| CoreError::Invalid)?;
        sqlx::query("UPDATE licitaciones_expedientes SET price_columns_json=? WHERE id=?")
            .bind(json)
            .bind(id)
            .execute(&mut *tx)
            .await?;
        bump(&mut tx, actor, id, version).await?;
        let result = load(&mut tx, id).await?;
        event(&mut tx, actor, "price_columns.update", id, result.version).await?;
        tx.commit().await?;
        Ok(result)
    }
}

/// Replace the single price table call while leaving the approved document's
/// headings, signatures, calculations and exported total in their original scope.
pub(crate) fn customize_template(
    template: &str,
    columns: &[PriceColumn],
    number: u32,
    style: &str,
) -> Result<String, CoreError> {
    validate_stored(columns)?;
    if template.matches("table(").count() != 1 {
        return Err(CoreError::Invalid);
    }
    Ok(format!(
        "#import \"price-table-{number}-{style}.typ\": bastion_price_table\n{}",
        template.replacen("table(", "bastion_price_table(", 1)
    ))
}

pub(crate) fn table_source(number: u32, style: &str) -> String {
    TABLE_SOURCE
        .replace("LOT_NUMBER", &number.to_string())
        .replace("LOT_STYLE", style)
}

const TABLE_SOURCE: &str = r#"#import "itemsLOT_NUMBER_LOT_STYLE.typ": items
#import "funciones.typ": formato_moneda
#let columnas = json("price-columns.json").filter(c => c.visible)
#let estilo = "LOT_STYLE"
#let base(p) = p.cantidad * p.precio_unitario
#let impuesto(p) = if estilo == "jica" { decimal("0.00") } else { base(p) * decimal("0.15") }
#let transporte(p) = if estilo == "bid" { p.transporte } else { decimal("0.00") }
#let total(p) = if estilo == "jica" { calc.round(base(p), digits: 2) } else { base(p) + impuesto(p) + transporte(p) }
#let valor(p, key) = {
  if p.at("pendientes", default: ()).contains(key) { "Pendiente" }
  else if key == "numero" { str(p.numero) }
  else if key == "descripcion" { p.descripcion }
  else if key == "pais_origen" { p.at("pais_origen", default: "") }
  else if key == "fecha_entrega" { p.fecha_entrega }
  else if key == "cantidad" { str(p.cantidad) }
  else if key == "unidad" { p.unidad }
  else if key == "precio_unitario" { formato_moneda(p.precio_unitario) }
  else if key == "transporte" { formato_moneda(transporte(p)) }
  else if key == "subtotal" { formato_moneda(base(p)) }
  else if key == "isv" { formato_moneda(if estilo == "jica" { total(p) - calc.round(total(p) / decimal("1.15"), digits: 2) } else { impuesto(p) }) }
  else if key == "total" { formato_moneda(total(p)) }
  else { p.extras.at(key, default: "") }
}
#let bastion_price_table(..original) = {
  let widths = columnas.map(c => if c.key == "descripcion" { 3fr } else if c.key.starts-with("custom_") { 1.5fr } else { 1fr })
  let cells = items.map(p => columnas.map(c => [#valor(p, c.key)])).flatten()
  table(columns: widths, inset: 3pt, stroke: 0.5pt,
    table.header(..columnas.map(c => [#strong(c.label)])),
    ..cells,
  )
  align(right)[*Total del lote: #formato_moneda(items.map(total).sum(default: decimal("0.00")))*]
}
"#;

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn custom_limit_is_enforced_even_when_columns_are_hidden() {
        let mut columns = basic_columns();
        columns.extend((0..12).map(|index| PriceColumn {
            key: format!("custom_{index}"),
            label: format!("Columna {index}"),
            visible: false,
        }));
        assert!(validate(&columns).is_ok());
        columns.push(PriceColumn {
            key: "custom_exceso".into(),
            label: "Exceso".into(),
            visible: false,
        });
        assert!(validate(&columns).is_err());
        assert!(validate_stored(&columns).is_ok());
    }
    #[test]
    fn requires_basics_and_unique_safe_keys_but_allows_custom_labels() {
        let mut columns = basic_columns();
        columns.push(PriceColumn {
            key: "custom_marca".into(),
            label: "Marca".into(),
            visible: true,
        });
        assert!(validate(&columns).is_ok());
        columns.push(columns.last().unwrap().clone());
        assert!(validate(&columns).is_err());
        columns.pop();
        columns[0].visible = false;
        assert!(validate(&columns).is_ok());
        for column in &mut columns {
            column.visible = false;
        }
        assert!(validate(&columns).is_err());
    }
}
