pub(crate) use milan_agent_core::workbook::{Preview, Source, reconcile};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::assistant::Language;
    use milan_agent_core::office::{encode_single_sheet, text_cell};
    use std::{
        fmt::Write,
        io::{Cursor, Read},
    };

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
