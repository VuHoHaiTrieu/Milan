use std::{
    io::{Cursor, Read, Write},
    process::{Command, Stdio},
    time::Instant,
};

use milan_agent_core::{
    office::{encode_single_sheet, text_cell},
    runtime::{self, Request, Status},
};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};

fn invoke(input: Value) -> (i32, Value) {
    let start = Instant::now();
    let mut agent = Command::new(env!("CARGO_BIN_EXE_milan-agent"))
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    agent
        .stdin
        .take()
        .unwrap()
        .write_all(input.to_string().as_bytes())
        .unwrap();
    let output = agent.wait_with_output().unwrap();
    let trace: Value = serde_json::from_slice(&output.stdout).unwrap();
    eprintln!(
        "independent-agent elapsed_ms={} status={} receipts={}",
        start.elapsed().as_millis(),
        trace["status"],
        trace["receipts"]
    );
    (output.status.code().unwrap(), trace)
}

fn workbook(rows: &[(&str, &str)]) -> Vec<u8> {
    let mut xml = r#"<worksheet xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main"><sheetData>"#.to_string();
    for (index, (id, value)) in rows.iter().enumerate() {
        let index = index + 1;
        xml.push_str(&format!(r#"<row r="{index}">"#));
        text_cell(&mut xml, 'A', index, id);
        text_cell(&mut xml, 'B', index, value);
        xml.push_str("</row>");
    }
    xml.push_str("</sheetData></worksheet>");
    encode_single_sheet("Input", &xml).unwrap()
}

fn scoped_workbooks() -> Value {
    json!([
        {"name":"inventory-a.xlsx", "bytes":workbook(&[("SKU","Stock"),("filter-A","7"),("pump-B","1")])},
        {"name":"inventory-b.xlsx", "bytes":workbook(&[("SKU","Stock"),("filter-A","9"),("pump-B","1")])}
    ])
}

fn document_scope() -> Value {
    json!([
        {"name":"bien-ban.txt","text":"Đợt kiểm kê xác nhận bộ lọc cần bổ sung trước 15 tháng 1.\n\nNhãn nội bộ khác."},
        {"name":"nhat-ky.md","text":"Bộ lọc được ghi nhận tại kho phía Bắc.\n\n<> & chỉ là dữ liệu bộ lọc."}
    ])
}

fn open_artifact(result: &Value, format: &str, part: &str) -> String {
    let artifact = result["artifacts"]
        .as_array()
        .unwrap()
        .iter()
        .find(|item| item["format"] == format)
        .unwrap();
    let bytes: Vec<u8> = serde_json::from_value(artifact["bytes"].clone()).unwrap();
    let hash: String = Sha256::digest(&bytes)
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect();
    assert_eq!(artifact["sha256"], hash);
    let mut xml = String::new();
    zip::ZipArchive::new(Cursor::new(bytes))
        .unwrap()
        .by_name(part)
        .unwrap()
        .read_to_string(&mut xml)
        .unwrap();
    xml
}

#[test]
fn searches_two_supplied_documents_and_encodes_cited_word_content() {
    let (exit, result) = invoke(json!({
        "version":1,"language":"vi",
        "goal":{"query":"bộ lọc","deliverables":["wordReport"]},
        "scope":{"documents":document_scope()}
    }));
    assert_eq!(exit, 0);
    assert_eq!(result["status"], "complete");
    assert_eq!(result["receipts"].as_array().unwrap().len(), 2);
    assert_eq!(result["receipts"][0]["skill"], "documentEvidence");
    let doc = open_artifact(&result, "docx", "word/document.xml");
    for text in [
        "bien-ban.txt",
        "nhat-ky.md",
        "15 tháng 1",
        "&lt;&gt; &amp;",
        "kho phía Bắc",
    ] {
        assert!(doc.contains(text), "{text}");
    }
}

#[test]
fn reconciles_user_selected_columns_and_generates_an_independent_spreadsheet() {
    let (exit, result) = invoke(json!({
        "version":1,"language":"en",
        "goal":{"comparison":{"key":"SKU","field":"Stock"},"deliverables":["reconciliation"]},
        "scope":{"workbooks":scoped_workbooks()}
    }));
    assert_eq!(exit, 0);
    assert_eq!(result["observations"]["reconciliation"]["different"], 1);
    assert_eq!(result["observations"]["reconciliation"]["matched"], 1);
    assert_eq!(result["receipts"].as_array().unwrap().len(), 1);
    let sheet = open_artifact(&result, "xlsx", "xl/worksheets/sheet1.xml");
    for text in ["filter-A", "pump-B", "Different values", "inventory-a.xlsx"] {
        assert!(sheet.contains(text), "{text}");
    }
    assert!(!sheet.contains("<f>"));
}

#[test]
fn composes_both_capabilities_and_checks_the_single_word_deliverable() {
    let (exit, result) = invoke(json!({
        "version":1,"language":"en",
        "goal":{
            "query":"bộ lọc","comparison":{"key":"SKU","field":"Stock"},
            "deliverables":["wordReport"]
        },
        "scope":{"documents":document_scope(),"workbooks":scoped_workbooks()}
    }));
    assert_eq!(exit, 0);
    assert_eq!(result["receipts"].as_array().unwrap().len(), 3);
    assert_eq!(result["artifacts"].as_array().unwrap().len(), 1);
    let doc = open_artifact(&result, "docx", "word/document.xml");
    for text in [
        "15 tháng 1",
        "inventory-b.xlsx",
        "2 / 1 / 1 / 0 / 0",
        "filter-A",
    ] {
        assert!(doc.contains(text), "{text}");
    }
}

#[test]
fn preserves_independent_output_after_a_required_source_cannot_be_read() {
    let (exit, result) = invoke(json!({
        "version":1,"language":"en",
        "goal":{
            "query":"filter","comparison":{"key":"SKU","field":"Stock"},
            "deliverables":["reconciliation","wordReport"]
        },
        "scope":{
            "documents":[{"name":"unavailable.csv", "text":"Filter,Status\nFilter,Failed,Extra"}],
            "workbooks":scoped_workbooks()
        }
    }));
    assert_eq!(exit, 3);
    assert_eq!(result["status"], "partial");
    assert_eq!(result["receipts"][0]["verified"], false);
    assert_eq!(result["receipts"][1]["verified"], true);
    assert_eq!(result["artifacts"].as_array().unwrap().len(), 1);
    assert!(open_artifact(&result, "xlsx", "xl/worksheets/sheet1.xml").contains("filter-A"));
}

#[test]
fn refuses_filesystem_paths_and_stops_before_invoking_a_skill() {
    let request = json!({
        "version":1,"language":"en",
        "goal":{"query":"filter","deliverables":["findings"]},
        "scope":{"documents":[{"name":"notes.txt","text":"Filter validated."}]}
    });
    let mut out_of_scope = request.clone();
    out_of_scope["scope"]["path"] = json!("/outside");
    let (exit, output) = invoke(out_of_scope);
    assert_eq!(exit, 2);
    assert_eq!(output["error"], "agent_invalid_request");
    let parsed: Request = serde_json::from_value(request).unwrap();
    let result = runtime::run(parsed, || true).unwrap();
    assert!(result.status == Status::Stopped);
    assert!(result.receipts.is_empty() && result.artifacts.is_empty());
}
