use crate::{GlobalVariable, GlobalVariablesInput, LotInput, LotItem};
use bastion_core::CoreError;
use serde_json::{Map, Value, json};
use std::collections::BTreeMap;

/// Prepares data files only. The caller must supply an approved template and run
/// the compiler in a separately isolated environment; this function executes nothing.
pub struct TypstLotSources {
    pub files: BTreeMap<String, Vec<u8>>,
    pub offered_lots: Vec<u32>,
}
fn is_table_font_declaration(line: &str) -> bool {
    line.trim_start()
        .strip_prefix("#let ")
        .and_then(|rest| rest.split_once('='))
        .is_some_and(|(name, _)| name.trim() == "tamano_tabla")
}

pub fn prepare_typst_lot_sources(
    variables: &[GlobalVariable],
    lots: &BTreeMap<u32, Vec<LotItem>>,
    total_pages: u32,
    lot_template: &str,
) -> Result<TypstLotSources, CoreError> {
    prepare_typst_lot_sources_with_sizes(
        variables,
        lots,
        &BTreeMap::new(),
        total_pages,
        lot_template,
    )
}
fn prepare_typst_lot_sources_with_sizes(
    variables: &[GlobalVariable],
    lots: &BTreeMap<u32, Vec<LotItem>>,
    sizes: &BTreeMap<u32, String>,
    total_pages: u32,
    lot_template: &str,
) -> Result<TypstLotSources, CoreError> {
    prepare_typst_lot_sources_with_columns(variables, lots, sizes, total_pages, lot_template, None)
}

fn prepare_typst_lot_sources_with_columns(
    variables: &[GlobalVariable],
    lots: &BTreeMap<u32, Vec<LotItem>>,
    sizes: &BTreeMap<u32, String>,
    total_pages: u32,
    lot_template: &str,
    columns: Option<&[crate::PriceColumn]>,
) -> Result<TypstLotSources, CoreError> {
    prepare_typst_lot_sources_for_mode(
        variables,
        lots,
        sizes,
        total_pages,
        lot_template,
        columns,
        false,
    )
}

fn prepare_typst_lot_sources_for_mode(
    variables: &[GlobalVariable],
    lots: &BTreeMap<u32, Vec<LotItem>>,
    sizes: &BTreeMap<u32, String>,
    total_pages: u32,
    lot_template: &str,
    columns: Option<&[crate::PriceColumn]>,
    economic_preview: bool,
) -> Result<TypstLotSources, CoreError> {
    if total_pages == 0 || lot_template.len() > 100_000 {
        return Err(CoreError::Invalid);
    }
    let input = GlobalVariablesInput {
        variables: variables.to_vec(),
    };
    input.validate()?;
    input.validate_form_config()?;
    let get = |key: &str| -> Option<&str> {
        variables
            .iter()
            .find(|v| v.key == key)
            .and_then(|v| v.value.as_ref())
            .and_then(Value::as_str)
            .filter(|v| !v.trim().is_empty())
    };
    let count = get("lotes")
        .ok_or(CoreError::Invalid)?
        .parse::<u32>()
        .map_err(|_| CoreError::Invalid)?;
    let style = get("stylo").ok_or(CoreError::Invalid)?;
    if !(1..=1000).contains(&count) || !matches!(style, "bid" | "std" | "jica") {
        return Err(CoreError::Invalid);
    }
    let marker = format!("items1_{style}.typ");
    if lot_template.matches(&marker).count() != 1 || lots.keys().any(|n| *n == 0 || *n > count) {
        return Err(CoreError::Invalid);
    }
    let mut draft = false;
    let mut data = Map::new();
    let required = ["lpn", "inst", "dia", "mes", "year", "stylo", "descripcion"];
    for key in required
        .into_iter()
        .chain((style == "jica").then_some("destino"))
    {
        let value = match get(key) {
            Some(value) => value,
            None if economic_preview => {
                draft = true;
                "Pendiente"
            }
            None => return Err(CoreError::Invalid),
        };
        data.insert(key.into(), Value::String(value.to_owned()));
    }
    data.insert("lotes".into(), json!(count));
    data.insert("total_paginas".into(), json!(total_pages));
    let mut files = crate::globals_typst::prepare_global_typst_sources(variables, total_pages)?;
    if let Some(columns) = columns {
        crate::price_columns::validate(columns)?;
        files.insert(
            "price-columns.json".into(),
            serde_json::to_vec(columns).map_err(|_| CoreError::Invalid)?,
        );
    }
    files.insert(
        "config.json".into(),
        serde_json::to_vec(&data).map_err(|_| CoreError::Invalid)?,
    );
    files.insert(
        "config.typ".into(),
        b"#let datos_base = json(\"config.json\")\n".to_vec(),
    );
    let mut offered_lots = Vec::new();
    for number in 1..=count {
        let mut items = lots.get(&number).cloned().unwrap_or_default();
        let input = LotInput {
            items: items.clone(),
        };
        if economic_preview {
            // Validate supplied values before making a render-only copy. Empty
            // values stay empty in the expediente and in persisted lot rows.
            input.draft_total(style)?;
        } else {
            input.total_for_columns(style, columns)?;
        }
        let mut rows = Vec::with_capacity(items.len());
        let origin_required = matches!(style, "bid" | "jica")
            && columns
                .map(|cols| cols.iter().any(|c| c.key == "pais_origen" && c.visible))
                .unwrap_or(true);
        for item in &mut items {
            let mut pending = Vec::new();
            if economic_preview {
                for (key, value) in [
                    ("descripcion", &mut item.descripcion),
                    ("fecha_entrega", &mut item.fecha_entrega),
                    ("unidad", &mut item.unidad),
                ] {
                    if value.is_empty() {
                        *value = "Pendiente".into();
                        pending.push(key);
                    }
                }
                if item.pais_origen.is_empty() && origin_required {
                    item.pais_origen = "Pendiente".into();
                    pending.push("pais_origen");
                }
                for (key, value) in [
                    ("cantidad", &mut item.cantidad),
                    ("precio_unitario", &mut item.precio_unitario),
                    ("transporte", &mut item.transporte),
                ] {
                    if value.is_empty() {
                        *value = "0.00".into();
                        if key != "transporte" || style == "bid" {
                            pending.push(key);
                        }
                    }
                }
                if pending.contains(&"cantidad") || pending.contains(&"precio_unitario") {
                    pending.extend(["subtotal", "isv", "total"]);
                } else if pending.contains(&"transporte") {
                    pending.push("total");
                }
            }
            let mut row = serde_json::to_value(&*item).map_err(|_| CoreError::Invalid)?;
            if !pending.is_empty() {
                draft = true;
                row.as_object_mut()
                    .ok_or(CoreError::Invalid)?
                    .insert("pendientes".into(), json!(pending));
            }
            rows.push(row);
        }
        let json_name = format!("items{number}_{style}.json");
        let typ_name = format!("items{number}_{style}.typ");
        files.insert(
            json_name.clone(),
            serde_json::to_vec(&rows).map_err(|_| CoreError::Invalid)?,
        );
        // All user content is read as data; no value is interpolated into code.
        let country = if style == "bid" {
            "pais_origen: p.pais_origen, transporte: decimal(p.transporte),"
        } else if style == "jica" {
            "pais_origen: p.pais_origen,"
        } else {
            if columns.is_some() {
                "pais_origen: p.pais_origen,"
            } else {
                ""
            }
        };
        let source = format!(
            "#let items = json(\"{json_name}\").enumerate().map(((index, p)) => (numero: index + 1, descripcion: p.descripcion, {country} fecha_entrega: p.fecha_entrega, cantidad: decimal(p.cantidad), unidad: p.unidad, precio_unitario: decimal(p.precio_unitario), extras: p.at(\"extras\", default: (:)), pendientes: p.at(\"pendientes\", default: ())))\n"
        );
        files.insert(typ_name, source.into_bytes());
        let lot_name = format!("lote{number}-{style}.typ");
        if items.is_empty() {
            files.insert(lot_name, b"#let total_lote = decimal(\"0.00\")\n".to_vec());
        } else {
            offered_lots.push(number);
            let size = sizes.get(&number).map(String::as_str).unwrap_or("7");
            crate::lots::validate_table_font_size(size)?;
            let size_name = format!("lote{number}-{style}-config.json");
            files.insert(
                size_name.clone(),
                serde_json::to_vec(&json!({"tamano_tabla":size}))
                    .map_err(|_| CoreError::Invalid)?,
            );
            let declaration =
                format!("#let tamano_tabla = float(json(\"{size_name}\").tamano_tabla) * 1pt");
            let original = lot_template.replace(&marker, &format!("items{number}_{style}.typ"));
            let declarations = original
                .lines()
                .filter(|line| is_table_font_declaration(line))
                .count();
            if declarations > 1 {
                return Err(CoreError::Invalid);
            }
            let source = if declarations == 1 {
                original
                    .lines()
                    .map(|line| {
                        if is_table_font_declaration(line) {
                            declaration.as_str()
                        } else {
                            line
                        }
                    })
                    .collect::<Vec<_>>()
                    .join("\n")
            } else {
                format!("{declaration}\n#show table: set text(size: tamano_tabla)\n{original}")
            };
            let source = if let Some(columns) = columns {
                files.insert(
                    format!("price-table-{number}-{style}.typ"),
                    crate::price_columns::table_source(number, style).into_bytes(),
                );
                crate::price_columns::customize_template(&source, columns, number, style)?
            } else {
                source
            };
            files.insert(lot_name, source.into_bytes());
        }
    }
    let mut totals = String::from("#import \"config.typ\": datos_base\n");
    for number in &offered_lots {
        totals.push_str(&format!(
            "#import \"lote{number}-{style}.typ\" as lote{number}\n"
        ));
    }
    totals.push_str("#let totales_lotes = (");
    for number in &offered_lots {
        totals.push_str(&format!(
            "\"total_lote{number}\": lote{number}.total_lote, "
        ));
    }
    if offered_lots.is_empty() {
        totals.push_str(":");
    }
    totals.push_str(")\n#let total_general = totales_lotes.values().sum(default: decimal(\"0.00\"))\n#let datos = datos_base + (totales_lotes: totales_lotes, lpn_total: total_general)\n");
    files.insert("variables.typ".into(), totals.into_bytes());
    if economic_preview {
        files.insert(
            "preview.json".into(),
            serde_json::to_vec(&json!({"draft": draft})).map_err(|_| CoreError::Invalid)?,
        );
    }
    Ok(TypstLotSources {
        files,
        offered_lots,
    })
}

/// A versioned database snapshot for the future isolated renderer. Attachment
/// bytes and template approvals are intentionally not captured by this method;
/// the renderer must authorize and verify those independently before use.
pub struct TenderTypstSnapshot {
    pub expediente: crate::Expedient,
    pub order: Vec<crate::PdfOrderItem>,
    pub sources: TypstLotSources,
}
impl crate::TenderService {
    pub async fn prepare_typst_snapshot(
        &self,
        actor: u64,
        id: u64,
        expected: u64,
        total_pages: u32,
        lot_template: &str,
    ) -> Result<TenderTypstSnapshot, CoreError> {
        self.prepare_typst_snapshot_scoped(actor, id, expected, total_pages, lot_template, false)
            .await
    }

    pub(crate) async fn prepare_typst_snapshot_scoped(
        &self,
        actor: u64,
        id: u64,
        expected: u64,
        total_pages: u32,
        lot_template: &str,
        economic_only: bool,
    ) -> Result<TenderTypstSnapshot, CoreError> {
        let mut tx = self.begin(actor, "ver").await?;
        // load locks the expediente row: its variables, order and lots are a
        // consistent version while this transaction is reading them.
        let expediente = crate::service::load(&mut tx, id).await?;
        if expediente.version != expected {
            return Err(CoreError::PreconditionFailed);
        }
        if !economic_only
            && expediente
                .forms
                .iter()
                .any(|form| !form.missing_required.is_empty())
        {
            return Err(CoreError::Invalid);
        }
        let rows: Vec<(u32, serde_json::Value, String)> = sqlx::query_as("SELECT numero,items_json,tamano_tabla FROM licitaciones_lotes WHERE expediente_id=? ORDER BY numero")
            .bind(id).fetch_all(&mut *tx).await?;
        let mut lots = BTreeMap::new();
        let mut sizes = BTreeMap::new();
        for (number, raw, size) in rows {
            lots.insert(
                number,
                serde_json::from_value(raw).map_err(|_| CoreError::Invalid)?,
            );
            sizes.insert(number, size);
        }
        let sources = prepare_typst_lot_sources_for_mode(
            &expediente.variables,
            &lots,
            &sizes,
            total_pages,
            lot_template,
            expediente.price_columns.as_deref(),
            economic_only,
        )?;
        let mut candidates = if economic_only {
            let mut entries = vec![crate::PdfOrderItem {
                title_editable: true,
                key: "oferta".into(),
                label: "Oferta económica".into(),
            }];
            entries.extend(
                sources
                    .offered_lots
                    .iter()
                    .map(|number| crate::PdfOrderItem {
                        title_editable: true,
                        key: format!("lote:{number}"),
                        label: format!("Lote {number}"),
                    }),
            );
            entries
        } else {
            crate::order::candidates(self, &mut tx, actor, &expediente).await?
        };
        let stored: Option<serde_json::Value> =
            sqlx::query_scalar("SELECT pdf_order_json FROM licitaciones_expedientes WHERE id=?")
                .bind(id)
                .fetch_one(&mut *tx)
                .await?;
        let order = crate::order::resolve_order(stored, &mut candidates)?;
        tx.commit().await?;
        Ok(TenderTypstSnapshot {
            expediente,
            order,
            sources,
        })
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use bastion_colaboracion::VariableKind;
    fn variable(key: &str, kind: VariableKind, value: &str) -> GlobalVariable {
        GlobalVariable {
            key: key.into(),
            label: key.into(),
            kind,
            value: Some(json!(value)),
        }
    }
    fn variables() -> Vec<GlobalVariable> {
        vec![
            variable("lpn", VariableKind::Text, "#panic(\"input\")"),
            variable("inst", VariableKind::Text, "Entidad"),
            variable("dia", VariableKind::Integer, "1"),
            variable("mes", VariableKind::Text, "enero"),
            variable("year", VariableKind::Integer, "2026"),
            variable("lotes", VariableKind::Integer, "2"),
            variable("stylo", VariableKind::Text, "bid"),
            variable("descripcion", VariableKind::Text, "Prueba"),
        ]
    }
    fn item() -> LotItem {
        LotItem {
            extras: Default::default(),
            descripcion: "#panic(\"item\")".into(),
            pais_origen: "HN".into(),
            fecha_entrega: "30 días".into(),
            cantidad: "2.5".into(),
            unidad: "und".into(),
            transporte: "10.00".into(),
            precio_unitario: "100.00".into(),
        }
    }
    #[test]
    fn preview_renders_pending_data_without_changing_the_inputs_or_final_rules() {
        for style in ["bid", "std", "jica"] {
            let mut vars = variables();
            vars.iter_mut().find(|v| v.key == "stylo").unwrap().value = Some(json!(style));
            vars.retain(|v| !["dia", "mes", "year", "descripcion"].contains(&v.key.as_str()));
            let mut row = item();
            row.fecha_entrega.clear();
            row.precio_unitario.clear();
            if style != "bid" {
                row.transporte = "0.00".into();
            }
            let lots = BTreeMap::from([(1, vec![row])]);
            let columns = crate::price_columns::basic_columns();
            let template =
                format!("#import \"items1_{style}.typ\": items\n#table(columns:1,[Original])");
            let original = serde_json::to_value((&vars, &lots)).unwrap();
            let sources = prepare_typst_lot_sources_for_mode(
                &vars,
                &lots,
                &BTreeMap::new(),
                1,
                &template,
                Some(&columns),
                true,
            )
            .unwrap();
            let preview: Value = serde_json::from_slice(&sources.files["preview.json"]).unwrap();
            assert_eq!(preview["draft"], true);
            let config: Value = serde_json::from_slice(&sources.files["config.json"]).unwrap();
            for key in ["dia", "mes", "year", "descripcion"] {
                assert_eq!(config[key], "Pendiente");
            }
            if style == "jica" {
                assert_eq!(config["destino"], "Pendiente");
            }
            let rows: Value =
                serde_json::from_slice(&sources.files[&format!("items1_{style}.json")]).unwrap();
            assert_eq!(rows[0]["fecha_entrega"], "Pendiente");
            assert_eq!(rows[0]["precio_unitario"], "0.00");
            let pending = rows[0]["pendientes"].as_array().unwrap();
            for key in [
                "fecha_entrega",
                "precio_unitario",
                "subtotal",
                "isv",
                "total",
            ] {
                assert!(pending.contains(&json!(key)));
            }
            let table =
                std::str::from_utf8(&sources.files[&format!("price-table-1-{style}.typ")]).unwrap();
            assert!(table.contains("p.at(\"pendientes\", default: ()).contains(key)"));
            assert_eq!(serde_json::to_value((&vars, &lots)).unwrap(), original);
            assert!(
                prepare_typst_lot_sources_with_columns(
                    &vars,
                    &lots,
                    &BTreeMap::new(),
                    1,
                    &template,
                    Some(&columns),
                )
                .is_err()
            );
        }
    }
    #[test]
    fn preview_requires_style_and_lot_count_and_rejects_invalid_supplied_prices() {
        let template = "#import \"items1_bid.typ\": items";
        let mut vars = variables();
        vars.retain(|v| v.key != "stylo");
        assert!(
            prepare_typst_lot_sources_for_mode(
                &vars,
                &BTreeMap::new(),
                &BTreeMap::new(),
                1,
                template,
                None,
                true,
            )
            .is_err()
        );
        let mut vars = variables();
        vars.retain(|v| v.key != "lotes");
        assert!(
            prepare_typst_lot_sources_for_mode(
                &vars,
                &BTreeMap::new(),
                &BTreeMap::new(),
                1,
                template,
                None,
                true,
            )
            .is_err()
        );
        let mut row = item();
        row.precio_unitario = "abc".into();
        assert!(
            prepare_typst_lot_sources_for_mode(
                &variables(),
                &BTreeMap::from([(1, vec![row])]),
                &BTreeMap::new(),
                1,
                template,
                None,
                true,
            )
            .is_err()
        );
    }
    #[test]
    fn complete_std_preview_preserves_optional_empty_origin() {
        let mut vars = variables();
        vars.iter_mut().find(|v| v.key == "stylo").unwrap().value = Some(json!("std"));
        let mut row = item();
        row.pais_origen.clear();
        row.transporte = "0.00".into();
        let source = prepare_typst_lot_sources_for_mode(
            &vars,
            &BTreeMap::from([(1, vec![row])]),
            &BTreeMap::new(),
            1,
            "items1_std.typ",
            None,
            true,
        )
        .unwrap();
        let preview: Value = serde_json::from_slice(&source.files["preview.json"]).unwrap();
        assert_eq!(preview["draft"], false);
        let rows: Value = serde_json::from_slice(&source.files["items1_std.json"]).unwrap();
        assert_eq!(rows[0]["pais_origen"], "");
    }
    #[test]
    fn complete_preview_keeps_zero_prices_and_final_generation_strict() {
        let mut row = item();
        row.precio_unitario = "0.00".into();
        let lots = BTreeMap::from([(1, vec![row])]);
        let sources = prepare_typst_lot_sources_for_mode(
            &variables(),
            &lots,
            &BTreeMap::new(),
            1,
            "items1_bid.typ",
            None,
            true,
        )
        .unwrap();
        let preview: Value = serde_json::from_slice(&sources.files["preview.json"]).unwrap();
        assert_eq!(preview["draft"], false);
        let rows: Value = serde_json::from_slice(&sources.files["items1_bid.json"]).unwrap();
        assert_eq!(rows[0]["precio_unitario"], "0.00");
        assert!(rows[0].get("pendientes").is_none());
        let final_sources =
            prepare_typst_lot_sources(&variables(), &lots, 1, "items1_bid.typ").unwrap();
        assert!(!final_sources.files.contains_key("preview.json"));
        let mut vars = variables();
        vars.retain(|v| v.key != "dia");
        assert!(prepare_typst_lot_sources(&vars, &lots, 1, "items1_bid.typ").is_err());
        let mut row = item();
        row.precio_unitario.clear();
        assert!(
            prepare_typst_lot_sources(
                &variables(),
                &BTreeMap::from([(1, vec![row])]),
                1,
                "items1_bid.typ",
            )
            .is_err()
        );
    }
    #[test]
    fn prepares_only_offered_lots_and_keeps_user_input_as_data() {
        let source = prepare_typst_lot_sources(
            &variables(),
            &BTreeMap::from([(2, vec![item()])]),
            7,
            "#import \"items1_bid.typ\": items",
        )
        .unwrap();
        assert_eq!(source.offered_lots, vec![2]);
        let config: Value = serde_json::from_slice(&source.files["config.json"]).unwrap();
        assert_eq!(config["total_paginas"], 7);
        assert_eq!(config["lpn"], "#panic(\"input\")");
        let code = String::from_utf8(source.files["items2_bid.typ"].clone()).unwrap();
        assert!(!code.contains("#panic"));
        let totals = String::from_utf8(source.files["variables.typ"].clone()).unwrap();
        assert!(totals.contains("total_lote2"));
        assert!(!totals.contains("total_lote1"));
        assert!(
            String::from_utf8(source.files["lote2-bid.typ"].clone())
                .unwrap()
                .contains("items2_bid.typ")
        );
    }
    #[test]
    fn table_font_size_is_per_lot_and_remains_data() {
        let source = prepare_typst_lot_sources_with_sizes(
            &variables(),
            &BTreeMap::from([(1, vec![item()]), (2, vec![item()])]),
            &BTreeMap::from([(1, "8.5".into()), (2, "10".into())]),
            1,
            "#import \"items1_bid.typ\": items\n#let tamano_tabla = 7pt\n#table()",
        )
        .unwrap();
        for (number, expected) in [(1, "8.5"), (2, "10")] {
            let data: Value =
                serde_json::from_slice(&source.files[&format!("lote{number}-bid-config.json")])
                    .unwrap();
            assert_eq!(data["tamano_tabla"], expected);
            let text =
                String::from_utf8(source.files[&format!("lote{number}-bid.typ")].clone()).unwrap();
            assert_eq!(text.matches("#let tamano_tabla =").count(), 1);
            assert!(!text.contains("#let tamano_tabla = 7pt"));
        }
    }
    #[test]
    fn custom_font_size_compiles_in_bid_and_std_table_contexts() {
        let Some(bin) = std::env::var_os("BASTION_TYPST_BIN") else {
            return;
        };
        let root = std::env::temp_dir().join(format!("bastion-tender-font-{}", std::process::id()));
        std::fs::create_dir_all(&root).unwrap();
        for style in ["bid", "std", "jica"] {
            let mut input = variables();
            input.iter_mut().find(|v| v.key == "stylo").unwrap().value = Some(json!(style));
            if style == "jica" {
                input.push(GlobalVariable {
                    key: "destino".into(),
                    label: "Destino".into(),
                    kind: bastion_colaboracion::VariableKind::Text,
                    value: Some(json!("Tegucigalpa")),
                });
            }
            let body = if style == "bid" {
                "#{ set text(size: tamano_tabla)\n table(columns: 1, [Prueba]) }"
            } else {
                "#text(size: tamano_tabla)[#table(columns: 1, [Prueba])]"
            };
            let template = format!(
                "#import \"items1_{style}.typ\": items\n#let tamano_tabla = 7pt\n#assert.eq(tamano_tabla, 9.5pt)\n#let total_lote = decimal(\"0.00\")\n{body}\n"
            );
            let mut sample = item();
            if style == "std" {
                sample.pais_origen.clear();
            }
            if style != "bid" {
                sample.transporte = "0.00".into();
            }
            let built = prepare_typst_lot_sources_with_sizes(
                &input,
                &BTreeMap::from([(1, vec![sample])]),
                &BTreeMap::from([(1, "9.5".into())]),
                1,
                &template,
            )
            .unwrap();
            for (name, content) in built.files {
                std::fs::write(root.join(name), content).unwrap();
            }
            let output = std::process::Command::new(&bin)
                .arg("compile")
                .arg("--root")
                .arg(&root)
                .arg(root.join(format!("lote1-{style}.typ")))
                .arg(root.join(format!("{style}.pdf")))
                .output()
                .unwrap();
            assert!(
                output.status.success(),
                "{}",
                String::from_utf8_lossy(&output.stderr)
            );
        }
        let _ = std::fs::remove_dir_all(&root);
    }
    #[test]
    fn rejects_missing_or_invalid_data_and_unexpected_lots() {
        let mut data = variables();
        data.retain(|v| v.key != "inst");
        assert!(prepare_typst_lot_sources(&data, &BTreeMap::new(), 1, "items1_bid.typ").is_err());
        assert!(
            prepare_typst_lot_sources(
                &variables(),
                &BTreeMap::from([(3, vec![])]),
                1,
                "items1_bid.typ"
            )
            .is_err()
        );
        assert!(
            prepare_typst_lot_sources(&variables(), &BTreeMap::new(), 0, "items1_bid.typ").is_err()
        );
        assert!(
            prepare_typst_lot_sources(
                &variables(),
                &BTreeMap::new(),
                1,
                "items1_bid.typ items1_bid.typ"
            )
            .is_err()
        );
    }
    #[test]
    fn generated_sources_compile_with_typst_when_available() {
        let Some(bin) = std::env::var_os("BASTION_TYPST_BIN") else {
            return;
        };
        let root =
            std::env::temp_dir().join(format!("bastion-tender-typst-{}", std::process::id()));
        std::fs::create_dir_all(&root).unwrap();
        let template = "#import \"items1_bid.typ\": items\n#assert.eq(tamano_tabla, 7pt)\n#table(columns: 1, [Prueba])\n#let total_lote = items.map(p => p.cantidad * p.precio_unitario * decimal(\"1.15\") + p.transporte).sum(default: decimal(\"0.00\"))\n";
        let built = prepare_typst_lot_sources(
            &variables(),
            &BTreeMap::from([(2, vec![item()])]),
            7,
            template,
        )
        .unwrap();
        for (name, content) in built.files {
            std::fs::write(root.join(name), content).unwrap();
        }
        std::fs::write(root.join("main.typ"), "#import \"variables.typ\": datos\n#import \"items2_bid.typ\": items\n#assert.eq(datos.lpn_total, decimal(\"297.50\"))\n#assert.eq(items.first().numero, 1)\n#datos.lpn\n").unwrap();
        let output = std::process::Command::new(bin)
            .arg("compile")
            .arg("--root")
            .arg(&root)
            .arg(root.join("main.typ"))
            .arg(root.join("result.pdf"))
            .output()
            .unwrap();
        let _ = std::fs::remove_dir_all(&root);
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
    }
}
