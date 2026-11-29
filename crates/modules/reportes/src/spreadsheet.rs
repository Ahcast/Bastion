use rust_xlsxwriter::{Format, Workbook, XlsxError};

#[derive(Clone, Debug)]
pub enum SpreadsheetCell {
    Text(String),
    Number(String),
}

pub struct SpreadsheetSheet {
    pub name: &'static str,
    pub headers: &'static [&'static str],
    pub rows: Vec<Vec<SpreadsheetCell>>,
}

pub fn workbook<L: AsRef<str>>(
    summary: &[(L, SpreadsheetCell)],
    headers: &[&str],
    rows: &[Vec<SpreadsheetCell>],
    extra_sheets: &[SpreadsheetSheet],
) -> Result<Vec<u8>, XlsxError> {
    let mut book = Workbook::new();
    let summary_rows = summary
        .iter()
        .map(|(label, value)| vec![SpreadsheetCell::Text(label.as_ref().into()), value.clone()])
        .collect::<Vec<_>>();
    write_sheet(&mut book, "Resumen", &["Indicador", "Valor"], &summary_rows)?;
    for sheet in extra_sheets {
        write_sheet(&mut book, sheet.name, sheet.headers, &sheet.rows)?;
    }
    write_sheet(&mut book, "Detalle", headers, rows)?;
    book.save_to_buffer()
}

fn write_sheet(
    book: &mut Workbook,
    name: &str,
    headers: &[&str],
    rows: &[Vec<SpreadsheetCell>],
) -> Result<(), XlsxError> {
    let sheet = book.add_worksheet();
    sheet.set_name(name)?;
    let heading = Format::new()
        .set_bold()
        .set_font_color("FFFFFF")
        .set_background_color("243D59");
    let money = Format::new().set_num_format("#,##0.00;[Red](#,##0.00);0.00");
    for (column, header) in headers.iter().enumerate() {
        sheet.write_string_with_format(0, column as u16, *header, &heading)?;
    }
    for (index, row) in rows.iter().enumerate() {
        let row_number = index as u32 + 1;
        for (column, cell) in row.iter().enumerate() {
            let col_number = column as u16;
            match cell {
                SpreadsheetCell::Number(raw) if let Some(value) = excel_number(raw) => {
                    if raw.contains('.') {
                        sheet.write_number_with_format(row_number, col_number, value, &money)?;
                    } else {
                        sheet.write_number(row_number, col_number, value)?;
                    }
                }
                SpreadsheetCell::Text(text) | SpreadsheetCell::Number(text) => {
                    // Explicit string cells keep business identifiers and formula-like input literal.
                    // Drop characters that aren't legal in XML 1.0 (including U+FFFE/U+FFFF).
                    let text: String = text
                        .chars()
                        .filter(|c| {
                            matches!(*c as u32,
                        0x9 | 0xA | 0xD | 0x20..=0xD7FF | 0xE000..=0xFFFD | 0x10000..=0x10FFFF)
                        })
                        .collect();
                    sheet.write_string(row_number, col_number, text)?;
                }
            }
        }
    }
    sheet.set_row_height(0, 24)?;
    sheet.set_freeze_panes(1, 0)?;
    if name != "Resumen" && !rows.is_empty() && !headers.is_empty() {
        sheet.autofilter(0, 0, rows.len() as u32, headers.len() as u16 - 1)?;
    }
    sheet.autofit_to_max_width(440);
    Ok(())
}

// Excel retains at most 15 significant decimal digits in numeric cells.
fn excel_number(raw: &str) -> Option<f64> {
    let unsigned = raw.strip_prefix('-').unwrap_or(raw);
    let (whole, fraction) = unsigned.split_once('.').unwrap_or((unsigned, ""));
    if whole.is_empty()
        || !whole
            .bytes()
            .chain(fraction.bytes())
            .all(|b| b.is_ascii_digit())
        || whole
            .bytes()
            .chain(fraction.bytes())
            .skip_while(|&b| b == b'0')
            .count()
            > 15
    {
        return None;
    }
    raw.parse::<f64>().ok().filter(|value| value.is_finite())
}

#[cfg(test)]
mod tests {
    use super::*;
    use calamine::{Data, Reader, Xlsx};
    use std::io::Cursor;

    #[test]
    fn excel_reader_opens_all_sheets_with_safe_text_and_exact_amounts() {
        let bytes = workbook(
            &[("Total", SpreadsheetCell::Number("135.02".into()))],
            &["Cliente", "Importe"],
            &[vec![
                SpreadsheetCell::Text("=HYPERLINK(\"x\") <&>\u{1}\u{fffe}".into()),
                SpreadsheetCell::Number("123456789012345.67".into()),
            ]],
            &[SpreadsheetSheet {
                name: "Por estado",
                headers: &["Estado", "Órdenes"],
                rows: vec![vec![
                    SpreadsheetCell::Text("Listo".into()),
                    SpreadsheetCell::Number("2".into()),
                ]],
            }],
        )
        .unwrap();
        assert!(bytes.starts_with(b"PK\x03\x04"));
        let mut book = Xlsx::new(Cursor::new(bytes)).unwrap();
        assert_eq!(book.sheet_names(), ["Resumen", "Por estado", "Detalle"]);
        assert_eq!(
            book.worksheet_range("Resumen").unwrap()[(1, 1)],
            Data::Float(135.02)
        );
        assert_eq!(
            book.worksheet_range("Por estado").unwrap()[(1, 0)],
            Data::String("Listo".into())
        );
        let details = book.worksheet_range("Detalle").unwrap();
        assert_eq!(
            details[(1, 0)],
            Data::String("=HYPERLINK(\"x\") <&>".into())
        );
        assert_eq!(details[(1, 1)], Data::String("123456789012345.67".into()));
        assert!(book.worksheet_formula("Detalle").unwrap().is_empty());
    }
}
