use std::fmt::Write;

pub fn word_document(markdown: &str) -> Result<Vec<u8>, zip::result::ZipError> {
    const CONTENT_TYPES: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types">
<Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/>
<Override PartName="/word/document.xml" ContentType="application/vnd.openxmlformats-officedocument.wordprocessingml.document.main+xml"/>
</Types>"#;
    const RELATIONSHIPS: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">
<Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument" Target="word/document.xml"/>
</Relationships>"#;

    let mut body = String::from(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<w:document xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main"><w:body>"#,
    );
    for line in markdown.lines() {
        let heading = line.strip_prefix("# ").or_else(|| line.strip_prefix("## "));
        let text = heading.unwrap_or_else(|| line.strip_prefix("    ").unwrap_or(line));
        body.push_str("<w:p><w:r>");
        if heading.is_some() {
            body.push_str("<w:rPr><w:b/></w:rPr>");
        }
        body.push_str(r#"<w:t xml:space="preserve">"#);
        push_xml_text(&mut body, text);
        body.push_str("</w:t></w:r></w:p>");
        if body.len() > 128 * 1024 {
            return Err(std::io::Error::other("Word document exceeds its size limit").into());
        }
    }
    body.push_str("</w:body></w:document>");
    office_archive(&[
        ("[Content_Types].xml", CONTENT_TYPES),
        ("_rels/.rels", RELATIONSHIPS),
        ("word/document.xml", &body),
    ])
}

pub fn push_xml_text(xml: &mut String, text: &str) {
    for ch in text.chars() {
        match ch {
            '&' => xml.push_str("&amp;"),
            '<' => xml.push_str("&lt;"),
            '>' => xml.push_str("&gt;"),
            '\u{0}'..='\u{8}' | '\u{b}'..='\u{1f}' | '\u{fffe}' | '\u{ffff}' => xml.push('�'),
            _ => xml.push(ch),
        }
    }
}

pub fn office_archive(parts: &[(&str, &str)]) -> Result<Vec<u8>, zip::result::ZipError> {
    use std::io::{Cursor, Write};
    use zip::{CompressionMethod, ZipWriter, write::SimpleFileOptions};

    let mut archive = ZipWriter::new(Cursor::new(Vec::new()));
    let options = SimpleFileOptions::default().compression_method(CompressionMethod::Stored);
    for (name, data) in parts {
        archive.start_file(*name, options)?;
        archive.write_all(data.as_bytes())?;
    }
    Ok(archive.finish()?.into_inner())
}

pub fn text_cell(sheet: &mut String, column: char, row: usize, value: &str) {
    write!(
        sheet,
        r#"<c r="{column}{row}" t="inlineStr"><is><t xml:space="preserve">"#
    )
    .unwrap();
    // SpreadsheetML reserves the _xNNNN_ syntax inside strings.
    let mut start = 0;
    for (index, _) in value.match_indices("_x") {
        let Some(escape) = value.as_bytes().get(index + 2..index + 7) else {
            continue;
        };
        if escape[4] == b'_' && escape[..4].iter().all(u8::is_ascii_hexdigit) {
            push_xml_text(sheet, &value[start..index]);
            sheet.push_str("_x005F_");
            start = index + 1;
        }
    }
    push_xml_text(sheet, &value[start..]);
    sheet.push_str("</t></is></c>");
}

pub fn encode_single_sheet(name: &str, sheet: &str) -> Result<Vec<u8>, &'static str> {
    const CONTENT_TYPES: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types">
<Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/>
<Override PartName="/xl/workbook.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.sheet.main+xml"/>
<Override PartName="/xl/worksheets/sheet1.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.worksheet+xml"/>
</Types>"#;
    const RELATIONSHIPS: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">
<Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument" Target="xl/workbook.xml"/>
</Relationships>"#;
    const WORKBOOK_RELATIONSHIPS: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">
<Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/worksheet" Target="worksheets/sheet1.xml"/>
</Relationships>"#;
    // All callers supply a fixed, translated worksheet name.
    let workbook = format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<workbook xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main"
 xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships">
<sheets><sheet name="{name}" sheetId="1" r:id="rId1"/></sheets><calcPr fullCalcOnLoad="1"/>
</workbook>"#
    );
    office_archive(&[
        ("[Content_Types].xml", CONTENT_TYPES),
        ("_rels/.rels", RELATIONSHIPS),
        ("xl/workbook.xml", &workbook),
        ("xl/_rels/workbook.xml.rels", WORKBOOK_RELATIONSHIPS),
        ("xl/worksheets/sheet1.xml", sheet),
    ])
    .map_err(|_| "report_encode_failed")
}
