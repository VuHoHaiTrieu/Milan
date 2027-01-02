use std::{
    collections::{BTreeMap, BTreeSet},
    fmt::Write,
    io::{self, Cursor, Read},
};

use calamine::{DataRef, Reader, SheetType, SheetVisible, Xlsx};
use serde::{Deserialize, Serialize};

use crate::{
    application_workbook::{encode_single_sheet, text_cell},
    assistant::Language,
};

const FILE_BYTES: usize = 512 * 1024;
const EXPANDED_BYTES: u64 = 8 * 1024 * 1024;
const MAX_ROWS: u32 = 1024;
const MAX_COLUMNS: u32 = 64;
const MAX_TEXT_BYTES: usize = 256;
const SAMPLE_ROWS: usize = 16;

#[derive(Deserialize)]
pub(crate) struct Source {
    name: String,
    bytes: Vec<u8>,
}

#[derive(Clone, Copy, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
enum Outcome {
    Match,
    Different,
    MissingRow,
    MissingValue,
}

impl Outcome {
    fn label(self, language: Language) -> &'static str {
        match self {
            Self::Match => language.text("Khớp", "Match"),
            Self::Different => language.text("Khác giá trị", "Different values"),
            Self::MissingRow => language.text("Thiếu khóa", "Missing row"),
            Self::MissingValue => language.text("Thiếu giá trị", "Missing value"),
        }
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Row {
    key: String,
    outcome: Outcome,
    values: Vec<Option<String>>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Preview {
    sources: Vec<String>,
    keys: usize,
    matched: usize,
    different: usize,
    missing_rows: usize,
    missing_values: usize,
    sample: Vec<Row>,
    pub(crate) report_id: String,
}

#[derive(PartialEq, Eq)]
enum Value {
    Text(String),
    Number(String),
    Bool(bool),
}

impl Value {
    fn display(&self, language: Language) -> String {
        match self {
            Self::Text(value) => format!("{value} [{}]", language.text("văn bản", "text")),
            Self::Number(value) => format!("{value} [{}]", language.text("số", "number")),
            Self::Bool(value) => format!("{value} [boolean]"),
        }
    }
}

fn safe_text(value: &str) -> bool {
    value.len() <= MAX_TEXT_BYTES
        && !value.chars().any(|ch| {
            (ch.is_control() && !matches!(ch, '\n' | '\r' | '\t'))
                || matches!(ch, '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}' | '\u{fffe}' | '\u{ffff}')
        })
}

fn validate_archive(bytes: &[u8], stopped: &impl Fn() -> bool) -> Result<(), &'static str> {
    if bytes.is_empty() || bytes.len() > FILE_BYTES {
        return Err("workbook_invalid_source");
    }
    let mut archive =
        zip::ZipArchive::new(Cursor::new(bytes)).map_err(|_| "workbook_invalid_source")?;
    if archive.len() > 128 {
        return Err("workbook_limits");
    }
    let mut names = BTreeSet::new();
    let mut remaining = EXPANDED_BYTES;
    for index in 0..archive.len() {
        if stopped() {
            return Err("workbook_stopped");
        }
        let entry = archive
            .by_index(index)
            .map_err(|_| "workbook_invalid_source")?;
        let name = entry
            .name()
            .map_err(|_| "workbook_invalid_source")?
            .to_ascii_lowercase();
        if entry.encrypted()
            || entry.enclosed_name().is_none()
            || name.contains('\\')
            || name.split('/').any(|part| matches!(part, "." | ".."))
            || name.starts_with("xl/externallinks/")
            || name == "xl/connections.xml"
            || name.ends_with("vbaproject.bin")
            || !names.insert(name)
        {
            return Err("workbook_invalid_source");
        }
        let expected = entry.size();
        remaining = remaining.checked_sub(expected).ok_or("workbook_limits")?;
        // Read through the checked inflater with a hard cap even if metadata is untrusted.
        let actual = io::copy(&mut entry.take(expected + 1), &mut io::sink())
            .map_err(|_| "workbook_invalid_source")?;
        if actual != expected {
            return Err("workbook_invalid_source");
        }
    }
    Ok(())
}

fn cell_text<'a>(value: &'a DataRef<'_>) -> Option<&'a str> {
    match value {
        DataRef::String(value) => Some(value),
        DataRef::SharedString(value) => Some(value),
        _ => None,
    }
}

fn compare_value(value: &DataRef<'_>) -> Result<Option<Value>, &'static str> {
    if let Some(text) = cell_text(value) {
        if !safe_text(text) {
            return Err("workbook_cell_value");
        }
        return Ok((!text.trim().is_empty()).then(|| Value::Text(text.to_owned())));
    }
    match value {
        DataRef::Empty => Ok(None),
        DataRef::Int(value) => Ok(Some(Value::Number(value.to_string()))),
        DataRef::Float(value) if value.is_finite() => {
            let value = if *value == 0.0 { 0.0 } else { *value };
            Ok(Some(Value::Number(value.to_string())))
        }
        DataRef::Bool(value) => Ok(Some(Value::Bool(*value))),
        _ => Err("workbook_cell_value"),
    }
}

type Table = BTreeMap<String, Option<Value>>;

fn read_source(
    source: &Source,
    key_name: &str,
    field_name: &str,
    stopped: &impl Fn() -> bool,
) -> Result<Table, &'static str> {
    validate_archive(&source.bytes, stopped)?;
    let mut workbook: Xlsx<_> = calamine::open_workbook_from_rs(Cursor::new(&source.bytes))
        .map_err(|_| "workbook_invalid_source")?;
    let sheets = workbook.sheets_metadata();
    let [sheet] = sheets else {
        return Err("workbook_sheet");
    };
    if sheet.typ != SheetType::WorkSheet || sheet.visible != SheetVisible::Visible {
        return Err("workbook_sheet");
    }
    let name = sheet.name.clone();
    let mut cells = workbook
        .worksheet_cells_reader(&name)
        .map_err(|_| "workbook_invalid_source")?;
    let mut columns = [None, None];
    let mut seen = BTreeSet::new();
    let mut rows: BTreeMap<u32, [Option<Value>; 2]> = BTreeMap::new();
    while let Some(cell) = cells
        .next_cell_with_formula_metadata()
        .map_err(|_| "workbook_invalid_source")?
    {
        if stopped() {
            return Err("workbook_stopped");
        }
        let (row, column) = cell.pos;
        if row > MAX_ROWS || column >= MAX_COLUMNS || !seen.insert(cell.pos) {
            return Err("workbook_limits");
        }
        if row == 0 {
            if cell.formula.is_some() {
                return Err("workbook_formula");
            }
            let Some(label) = cell_text(&cell.value) else {
                continue;
            };
            let header = label.trim().to_lowercase();
            for (wanted, slot) in [key_name, field_name].into_iter().zip(&mut columns) {
                if header == wanted && slot.replace(column).is_some() {
                    return Err("workbook_header");
                }
            }
            continue;
        }
        let [Some(key_column), Some(field_column)] = columns else {
            return Err("workbook_header");
        };
        if cell.formula.is_none() && matches!(cell.value, DataRef::Empty) {
            continue;
        }
        let values = rows.entry(row).or_default();
        if column == key_column || column == field_column {
            if cell.formula.is_some() {
                return Err("workbook_formula");
            }
            values[usize::from(column == field_column)] = compare_value(&cell.value)?;
        }
    }
    if columns.iter().any(Option::is_none) {
        return Err("workbook_header");
    }
    let mut table = Table::new();
    for [key, value] in rows.into_values() {
        // Preserve literal text identifiers, including leading zeroes. Numeric IDs must
        // be represented as safe, whole values before they can become textual keys.
        let key = match key {
            Some(Value::Text(text)) if !text.chars().any(char::is_control) => {
                text.trim().to_owned()
            }
            Some(Value::Number(number))
                if number
                    .parse::<i64>()
                    .is_ok_and(|v| v.unsigned_abs() <= 9_007_199_254_740_991) =>
            {
                number
            }
            _ => return Err("workbook_key"),
        };
        if table.insert(key, value).is_some() {
            return Err("workbook_duplicate_key");
        }
    }
    Ok(table)
}

pub(crate) fn reconcile(
    sources: &[Source],
    key: &str,
    field: &str,
    language: Language,
    stopped: impl Fn() -> bool,
) -> Result<(Preview, Vec<u8>), &'static str> {
    let key = key.trim();
    let field = field.trim();
    let normalized_key = key.to_lowercase();
    let normalized_field = field.to_lowercase();
    if !(2..=3).contains(&sources.len())
        || key.is_empty()
        || field.is_empty()
        || !safe_text(key)
        || !safe_text(field)
        || key.chars().any(char::is_control)
        || field.chars().any(char::is_control)
        || normalized_key == normalized_field
    {
        return Err("workbook_header");
    }
    let mut unique_names = BTreeSet::new();
    for source in sources {
        let name = source.name.to_lowercase();
        if !name.ends_with(".xlsx")
            || !safe_text(&source.name)
            || source.name.len() > 120
            || source.name.contains(['/', '\\', ':'])
            || source.name.chars().any(char::is_control)
            || !unique_names.insert(name)
        {
            return Err("workbook_invalid_source");
        }
    }
    let tables = sources
        .iter()
        .map(|source| read_source(source, &normalized_key, &normalized_field, &stopped))
        .collect::<Result<Vec<_>, _>>()?;
    let keys = tables
        .iter()
        .flat_map(|table| table.keys())
        .collect::<BTreeSet<_>>();
    if keys.is_empty() {
        return Err("workbook_empty");
    }
    let mut preview = Preview {
        sources: sources.iter().map(|source| source.name.clone()).collect(),
        keys: keys.len(),
        matched: 0,
        different: 0,
        missing_rows: 0,
        missing_values: 0,
        sample: Vec::new(),
        report_id: String::new(),
    };
    let mut sheet = String::from(
        r#"<?xml version="1.0" encoding="UTF-8"?><worksheet xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main"><sheetData><row r="1">"#,
    );
    text_cell(&mut sheet, 'A', 1, key);
    text_cell(&mut sheet, 'B', 1, language.text("Kết quả", "Outcome"));
    for (column, source) in ('C'..='E').zip(sources) {
        text_cell(&mut sheet, column, 1, &format!("{field} — {}", source.name));
    }
    sheet.push_str("</row>");
    for (index, key) in keys.into_iter().enumerate() {
        if stopped() {
            return Err("workbook_stopped");
        }
        let entries = tables
            .iter()
            .map(|table| table.get(key))
            .collect::<Vec<_>>();
        let outcome = if entries.iter().any(Option::is_none) {
            preview.missing_rows += 1;
            Outcome::MissingRow
        } else if entries
            .iter()
            .any(|entry| entry.is_some_and(Option::is_none))
        {
            preview.missing_values += 1;
            Outcome::MissingValue
        } else if !entries.windows(2).all(|items| items[0] == items[1]) {
            preview.different += 1;
            Outcome::Different
        } else {
            preview.matched += 1;
            Outcome::Match
        };
        let values = entries
            .iter()
            .map(|entry| {
                entry
                    .and_then(Option::as_ref)
                    .map(|value| value.display(language))
            })
            .collect::<Vec<_>>();
        let row = index + 2;
        write!(sheet, r#"<row r="{row}">"#).unwrap();
        text_cell(&mut sheet, 'A', row, key);
        text_cell(&mut sheet, 'B', row, outcome.label(language));
        for (column, value) in ('C'..='E').zip(&values) {
            if let Some(value) = value {
                text_cell(&mut sheet, column, row, value);
            }
        }
        sheet.push_str("</row>");
        if preview.sample.len() < SAMPLE_ROWS && outcome != Outcome::Match {
            preview.sample.push(Row {
                key: key.clone(),
                outcome,
                values,
            });
        }
    }
    sheet.push_str("</sheetData></worksheet>");
    let bytes = encode_single_sheet(language.text("Đối soát", "Reconciliation"), &sheet)?;
    Ok((preview, bytes))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn source(name: &str, items: &[(&str, &str)], formula: bool) -> Source {
        let mut sheet = String::from(
            r#"<?xml version="1.0" encoding="UTF-8"?><worksheet xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main"><sheetData><row r="1">"#,
        );
        text_cell(&mut sheet, 'A', 1, "Mã");
        text_cell(&mut sheet, 'B', 1, "Số lượng");
        sheet.push_str("</row>");
        for (index, (key, value)) in items.iter().enumerate() {
            let row = index + 2;
            write!(sheet, "<row r=\"{row}\">").unwrap();
            text_cell(&mut sheet, 'A', row, key);
            if formula {
                write!(sheet, r#"<c r="B{row}"><f>1+1</f><v>2</v></c>"#).unwrap();
            } else {
                text_cell(&mut sheet, 'B', row, value);
            }
            sheet.push_str("</row>");
        }
        sheet.push_str("</sheetData></worksheet>");
        Source {
            name: name.to_owned(),
            bytes: encode_single_sheet("Dữ liệu", &sheet).unwrap(),
        }
    }

    #[test]
    fn full_join_keeps_missing_rows_distinct_from_missing_values_and_formula_text_inert() {
        let sources = [
            source(
                "Trước.xlsx",
                &[("001", "10"), ("1", "=1+1"), ("A", ""), ("B", "7")],
                false,
            ),
            source(
                "Sau.xlsx",
                &[("001", "10"), ("1", "12"), ("A", "9"), ("C", "25")],
                false,
            ),
            source(
                "Kiểm.xlsx",
                &[
                    ("001", "10"),
                    ("1", "=1+1"),
                    ("A", "9"),
                    ("B", "7"),
                    ("C", "25"),
                ],
                false,
            ),
        ];
        let (result, bytes) =
            reconcile(&sources, "mã", "SỐ LƯỢNG", Language::Vi, || false).unwrap();
        assert_eq!(
            (
                result.keys,
                result.matched,
                result.different,
                result.missing_rows,
                result.missing_values
            ),
            (5, 1, 1, 2, 1)
        );
        assert_eq!(result.sample[0].key, "1");
        let fixture = crate::fixture_verification::Fixture::new();
        let destination = fixture.slot("reconciled.xlsx");
        crate::assistant::report_file::write_new_file(&destination, "xlsx", &bytes).unwrap();
        let written = std::fs::read(destination).unwrap();
        assert_eq!(written, bytes);
        let mut archive = zip::ZipArchive::new(Cursor::new(written)).unwrap();
        let mut xml = String::new();
        archive
            .by_name("xl/worksheets/sheet1.xml")
            .unwrap()
            .read_to_string(&mut xml)
            .unwrap();
        assert!(xml.contains(">001</t>") && xml.contains(">=1+1 [văn bản]</t>"));
        assert!(
            xml.contains("Khác giá trị")
                && xml.contains("Thiếu khóa")
                && xml.contains("Thiếu giá trị")
        );
        assert!(!xml.contains("<f>"));
    }

    #[test]
    fn refuses_duplicate_keys_selected_formulas_and_cancellation() {
        let reference = || source("A.xlsx", &[("A-1", "10")], false);
        let duplicate = [
            reference(),
            source("B.xlsx", &[("A-1", "5"), ("A-1", "8")], false),
        ];
        assert!(matches!(
            reconcile(&duplicate, "Mã", "Số lượng", Language::En, || false),
            Err("workbook_duplicate_key")
        ));
        let formula = [reference(), source("Formula.xlsx", &[("A-1", "2")], true)];
        assert!(matches!(
            reconcile(&formula, "Mã", "Số lượng", Language::En, || false),
            Err("workbook_formula")
        ));
        assert!(matches!(
            reconcile(&formula, "Mã", "Số lượng", Language::En, || true),
            Err("workbook_stopped")
        ));
    }
}
