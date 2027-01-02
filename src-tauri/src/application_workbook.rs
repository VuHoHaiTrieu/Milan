use std::{
    fmt::Write,
    sync::{
        Arc, Mutex,
        atomic::{AtomicU32, Ordering},
    },
    time::{Duration, Instant},
};

use crate::{
    assistant::report_file::{office_archive, push_xml_text},
    domain::{
        ApplicationInfo, ApplicationReport, ApplicationWorkbookPreview, Metric, MetricStatus,
    },
};

const SNAPSHOT_TTL: Duration = Duration::from_secs(600);
const MAX_CELL_CHARS: usize = 256;
static LATEST: Mutex<Option<(u32, Arc<Snapshot>)>> = Mutex::new(None);
static NEXT_ID: AtomicU32 = AtomicU32::new(1);

pub(crate) struct Snapshot {
    created: Instant,
    rows: Vec<Row>,
    observed: u32,
    inaccessible: u32,
    truncated: bool,
}

struct Row {
    name: String,
    publisher: String,
    version: String,
    kib: Option<u64>,
    estimated: bool,
}

impl Row {
    fn new(item: &ApplicationInfo) -> Self {
        Self {
            name: bounded_text(&item.name),
            publisher: bounded_text(&item.publisher),
            version: bounded_text(&item.version),
            kib: item
                .installed_size_bytes
                .value
                .filter(|bytes| {
                    matches!(item.installed_size_bytes.status, MetricStatus::Available)
                        && bytes % 1024 == 0
                        && bytes / 1024 <= u32::MAX as u64
                })
                .map(|bytes| bytes / 1024),
            estimated: item.installed_size_estimated,
        }
    }
}

fn bounded_text(metric: &Metric<String>) -> String {
    let Some(text) = metric
        .value
        .as_deref()
        .filter(|_| matches!(metric.status, MetricStatus::Available))
    else {
        return String::new();
    };
    let mut chars = text.chars();
    let mut bounded: String = chars.by_ref().take(MAX_CELL_CHARS).collect();
    if chars.next().is_some() {
        bounded.push('…');
    }
    bounded
}

pub(crate) fn prepare(report: &ApplicationReport) -> Option<ApplicationWorkbookPreview> {
    let mut latest = LATEST.lock().ok()?;
    *latest = None;
    if report.applications.is_empty() {
        return None;
    }
    let id = NEXT_ID.fetch_add(1, Ordering::Relaxed);
    let rows: Vec<_> = report.applications.iter().map(Row::new).collect();
    let preview = ApplicationWorkbookPreview {
        id,
        rows: rows.len() as u32,
        reported_sizes: rows.iter().filter(|row| row.kib.is_some()).count() as u32,
    };
    *latest = Some((
        id,
        Arc::new(Snapshot {
            created: Instant::now(),
            rows,
            observed: report.observed_count,
            inaccessible: report.inaccessible_count,
            truncated: report.truncated,
        }),
    ));
    Some(preview)
}

pub(crate) fn get(id: u32) -> Result<Arc<Snapshot>, &'static str> {
    let latest = LATEST.lock().map_err(|_| "worker_unavailable")?;
    latest
        .as_ref()
        .filter(|(latest_id, snapshot)| *latest_id == id && !snapshot.expired())
        .map(|(_, snapshot)| Arc::clone(snapshot))
        .ok_or("report_expired")
}

pub(crate) fn text_cell(sheet: &mut String, column: char, row: usize, value: &str) {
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

fn number_cell(sheet: &mut String, column: char, row: usize, value: u64) {
    write!(sheet, r#"<c r="{column}{row}"><v>{value}</v></c>"#).unwrap();
}

pub(crate) fn encode_single_sheet(name: &str, sheet: &str) -> Result<Vec<u8>, &'static str> {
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

impl Snapshot {
    pub(crate) fn expired(&self) -> bool {
        self.created.elapsed() >= SNAPSHOT_TTL
    }

    pub(crate) fn encode(&self, vi: bool) -> Result<Vec<u8>, &'static str> {
        let text =
            |vi_text: &'static str, en_text: &'static str| if vi { vi_text } else { en_text };
        let name = text("Ứng dụng", "Applications");
        let mut sheet = String::from(
            r#"<?xml version="1.0" encoding="UTF-8"?>
<worksheet xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main">
<cols><col min="1" max="1" width="45" customWidth="1"/><col min="2" max="5" width="24" customWidth="1"/></cols>
<sheetData><row r="1">"#,
        );
        for (column, label) in [
            ('A', text("Ứng dụng", "Application")),
            ('B', text("Nhà phát hành", "Publisher")),
            ('C', text("Phiên bản", "Version")),
            ('D', text("Dung lượng (KiB)", "Installed size (KiB)")),
            ('E', text("Nguồn dung lượng", "Size provenance")),
        ] {
            text_cell(&mut sheet, column, 1, label);
        }
        sheet.push_str("</row>");
        let mut rows: Vec<_> = self.rows.iter().collect();
        rows.sort_by(|a, b| b.kib.cmp(&a.kib).then(a.name.cmp(&b.name)));
        let mut known = 0;
        let mut sum = 0;
        for (index, app) in rows.iter().enumerate() {
            let row = index + 2;
            write!(sheet, r#"<row r="{row}">"#).unwrap();
            text_cell(&mut sheet, 'A', row, &app.name);
            text_cell(&mut sheet, 'B', row, &app.publisher);
            text_cell(&mut sheet, 'C', row, &app.version);
            let provenance = if let Some(kib) = app.kib {
                known += 1;
                sum += kib;
                number_cell(&mut sheet, 'D', row, kib);
                if app.estimated {
                    text("Ước tính từ bộ cài", "Installer estimate")
                } else {
                    text("Do hệ thống báo cáo", "Reported by system")
                }
            } else {
                text("Không khả dụng", "Unavailable")
            };
            text_cell(&mut sheet, 'E', row, provenance);
            sheet.push_str("</row>");
        }
        let last = rows.len() + 1;
        let total_row = last + 1;
        write!(sheet, r#"<row r="{total_row}">"#).unwrap();
        text_cell(
            &mut sheet,
            'A',
            total_row,
            text(
                "Tổng dung lượng đã báo cáo (KiB)",
                "Total reported size (KiB)",
            ),
        );
        if known > 0 {
            write!(
                sheet,
                r#"<c r="D{total_row}"><f>SUM(D2:D{last})</f><v>{sum}</v></c>"#
            )
            .unwrap();
        }
        sheet.push_str("</row>");
        for (offset, (label, value)) in [
            (
                text("Mục trong bảng", "Entries in worksheet"),
                rows.len() as u64,
            ),
            (text("Mục có dung lượng", "Entries with sizes"), known),
            (
                text("Mục hệ thống quan sát", "Entries observed by system"),
                self.observed.into(),
            ),
            (
                text("Nguồn bị từ chối", "Inaccessible sources"),
                self.inaccessible.into(),
            ),
            (
                text(
                    "Đã chạm giới hạn thu thập (1 = có)",
                    "Collection limit reached (1 = yes)",
                ),
                u64::from(self.truncated),
            ),
        ]
        .into_iter()
        .enumerate()
        {
            let row = total_row + offset + 1;
            write!(sheet, r#"<row r="{row}">"#).unwrap();
            text_cell(&mut sheet, 'A', row, label);
            number_cell(&mut sheet, 'D', row, value);
            sheet.push_str("</row>");
        }
        let note_row = total_row + 6;
        write!(sheet, r#"<row r="{note_row}">"#).unwrap();
        text_cell(
            &mut sheet,
            'A',
            note_row,
            text(
                "Số liệu bao gồm ước tính từ bộ cài và có thể thiếu ứng dụng. Tổng là dung lượng được báo cáo.",
                "Includes installer estimates and may omit applications. The total reflects reported sizes.",
            ),
        );
        write!(
            sheet,
            r#"</row></sheetData><autoFilter ref="A1:E{last}"/></worksheet>"#
        )
        .unwrap();
        encode_single_sheet(name, &sheet)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::{Cursor, Read};

    #[test]
    fn workbook_sorts_numeric_sizes_and_keeps_application_names_as_text() {
        let app = |name: &str, bytes: Option<u64>| ApplicationInfo {
            identity: name.to_owned(),
            name: Metric::available(name.to_owned()),
            publisher: Metric::unavailable("fixture"),
            version: Metric::unavailable("fixture"),
            installed_size_bytes: bytes
                .map_or_else(|| Metric::unavailable("fixture"), Metric::available),
            installed_size_estimated: bytes.is_some(),
            source: "fixture".into(),
        };
        let apps = [
            app("Missing", None),
            app("Lower", Some(2048)),
            app("=1+2<&_x0041_", Some(5120)),
            app("Zero", Some(0)),
        ];
        let snapshot = Snapshot {
            created: Instant::now(),
            rows: apps.iter().map(Row::new).collect(),
            observed: 6,
            inaccessible: 1,
            truncated: true,
        };
        let mut archive =
            zip::ZipArchive::new(Cursor::new(snapshot.encode(false).unwrap())).unwrap();
        assert_eq!(archive.len(), 5);
        let mut worksheet = String::new();
        archive
            .by_name("xl/worksheets/sheet1.xml")
            .unwrap()
            .read_to_string(&mut worksheet)
            .unwrap();
        assert!(worksheet.contains(
            r#"<c r="A2" t="inlineStr"><is><t xml:space="preserve">=1+2&lt;&amp;_x005F_x0041_</t>"#
        ));
        assert!(worksheet.contains(r#"<c r="D2"><v>5</v></c>"#));
        assert!(worksheet.contains(r#"<c r="D3"><v>2</v></c>"#));
        assert!(worksheet.contains(r#"<c r="D4"><v>0</v></c>"#));
        assert!(!worksheet.contains(r#"r="D5""#));
        assert_eq!(worksheet.matches("<f>").count(), 1);
        assert!(worksheet.contains(r#"<c r="D6"><f>SUM(D2:D5)</f><v>7</v></c>"#));
    }
}
