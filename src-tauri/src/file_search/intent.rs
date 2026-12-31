use super::{FileKind, Query, Sort};
use crate::assistant::normalize;

const DAY_MS: u64 = 86_400_000;
const EXTENSIONS: &[&str] = &[
    "pdf", "docx", "xlsx", "csv", "txt", "md", "pptx", "png", "jpg", "mp4", "zip", "log",
];

fn strip<'a>(text: &'a str, phrases: &[&str]) -> Option<&'a str> {
    phrases.iter().find_map(|phrase| {
        let rest = text.strip_prefix(phrase)?;
        (rest.is_empty() || rest.starts_with(' ')).then(|| rest.trim_start())
    })
}

fn take(text: &str) -> (&str, &str) {
    text.split_once(' ').unwrap_or((text, ""))
}

fn once<T>(slot: &mut Option<T>, value: T) -> Result<(), ()> {
    if slot.is_some() {
        return Err(());
    }
    *slot = Some(value);
    Ok(())
}

fn duration(text: &str) -> Result<(u64, &str), ()> {
    let (number, rest) = take(text);
    let days = match number {
        "mot" | "one" => 1,
        "hai" | "two" => 2,
        "ba" | "three" => 3,
        "bay" | "seven" => 7,
        value => value.parse::<u64>().map_err(|_| ())?,
    };
    let rest = strip(rest, &["ngay gan day", "days", "day", "ngay"]).ok_or(())?;
    if !(1..=365).contains(&days) {
        return Err(());
    }
    Ok((days * DAY_MS, rest))
}

fn size(text: &str) -> Result<(u64, &str), ()> {
    let (number, rest) = take(text);
    let (unit, rest) = take(rest);
    let multiplier = match unit {
        "kb" => 1_000,
        "mb" => 1_000_000,
        "gb" => 1_000_000_000,
        "kib" => 1024,
        "mib" => 1024 * 1024,
        "gib" => 1024 * 1024 * 1024,
        "byte" | "bytes" => 1,
        _ => return Err(()),
    };
    Ok((
        number
            .parse::<u64>()
            .ok()
            .and_then(|n| n.checked_mul(multiplier))
            .ok_or(())?,
        rest,
    ))
}

fn filters(mut text: &str, now_ms: u64, name: Option<String>) -> Result<Query, ()> {
    let mut query = Query::default();
    let mut sort = None;
    let mut scope = false;
    let mut name = name;
    while !text.is_empty() {
        let (head, tail) = take(text);
        if let Some(rest) = strip(
            text,
            &[
                "trong thu muc toi chon",
                "trong thu muc da chon",
                "in the selected folder",
                "in a folder i select",
                "in the folder i choose",
            ],
        ) {
            scope = true;
            text = rest;
        } else if let Some(rest) = strip(
            text,
            &[
                "sua trong",
                "duoc sua trong",
                "thay doi trong",
                "trong",
                "modified in the last",
                "updated in the last",
                "from the last",
            ],
        ) {
            let (window, rest) = duration(rest)?;
            once(
                &mut query.modified_after_ms,
                now_ms.checked_sub(window).ok_or(())?,
            )?;
            once(&mut query.modified_before_ms, now_ms)?;
            text = rest;
        } else if let Some(rest) = strip(text, &["lon hon", "tren", "larger than", "over"]) {
            let (bytes, rest) = size(rest)?;
            once(&mut query.min_bytes, bytes.checked_add(1).ok_or(())?)?;
            text = rest;
        } else if let Some(rest) = strip(text, &["nho hon", "duoi", "smaller than", "under"]) {
            let (bytes, rest) = size(rest)?;
            once(&mut query.max_bytes, bytes.checked_sub(1).ok_or(())?)?;
            text = rest;
        } else if let Some(rest) = strip(text, &["it nhat", "at least", "tu"]) {
            let (bytes, rest) = size(rest)?;
            once(&mut query.min_bytes, bytes)?;
            text = rest;
        } else if let Some(rest) = strip(text, &["toi da", "up to", "at most"]) {
            let (bytes, rest) = size(rest)?;
            once(&mut query.max_bytes, bytes)?;
            text = rest;
        } else if let Some(rest) = strip(
            text,
            &[
                "ten chua milansearchtext",
                "name contains milansearchtext",
                "named with milansearchtext",
            ],
        ) {
            query.name_contains = Some(name.take().ok_or(())?);
            text = rest;
        } else if let Some(rest) = strip(
            text,
            &[
                "sap xep theo dung luong",
                "sap theo dung luong",
                "sap dung luong giam dan",
                "lon nhat truoc",
                "largest first",
                "by size",
            ],
        ) {
            once(&mut sort, Sort::Largest)?;
            text = rest;
        } else if let Some(rest) = strip(
            text,
            &[
                "sua moi nhat truoc",
                "sap theo ngay sua",
                "newest first",
                "by modification date",
            ],
        ) {
            once(&mut sort, Sort::Recent)?;
            text = rest;
        } else if let Some(rest) = strip(
            text,
            &[
                "sap theo ten",
                "theo thu tu chu cai",
                "alphabetically",
                "by name",
            ],
        ) {
            once(&mut sort, Sort::Name)?;
            text = rest;
        } else if EXTENSIONS.contains(&head) {
            once(&mut query.extension, head.to_owned())?;
            text = tail;
        } else if let Some((rest, kind)) = [
            (&["tai lieu", "documents"][..], FileKind::Documents),
            (&["hinh anh", "images", "photos"][..], FileKind::Images),
            (&["tep nen", "archives"][..], FileKind::Archives),
            (&["video", "videos"][..], FileKind::Videos),
            (&["am thanh", "audio"][..], FileKind::Audio),
            (&["bo cai", "installers"][..], FileKind::Installers),
            (&["goi android", "android packages"][..], FileKind::Apk),
        ]
        .iter()
        .find_map(|(words, kind)| strip(text, words).map(|rest| (rest, *kind)))
        {
            once(&mut query.kind, kind)?;
            text = rest;
        } else if matches!(head, "va" | "and" | "roi" | "then" | "nhung" | "cac") {
            if tail.is_empty() {
                return Err(());
            }
            text = tail;
        } else {
            return Err(());
        }
    }
    if name.is_some()
        || (!scope
            && query.name_contains.is_none()
            && query.extension.is_none()
            && query.kind.is_none()
            && query.min_bytes.is_none()
            && query.max_bytes.is_none()
            && query.modified_after_ms.is_none()
            && sort.is_none())
    {
        return Err(());
    }
    if let (Some(kind), Some(ext)) = (query.kind, query.extension.as_deref())
        && !kind.extensions().contains(&ext)
    {
        return Err(());
    }
    query.sort = sort.unwrap_or_default();
    query.validate().map_err(|_| ())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn composes_file_criteria_from_different_goal_orders() {
        let now = 2_000 * DAY_MS;
        let spec = |goal| serde_json::to_value(prepare(goal, now).unwrap().unwrap()).unwrap();
        let planned = spec(
            "Trong thư mục tôi chọn, tìm các tệp PDF sửa trong bảy ngày gần đây và sắp theo dung lượng.",
        );
        assert_eq!(planned["extension"], "pdf");
        assert_eq!(planned["modifiedAfterMs"], now - 7 * DAY_MS);
        assert_eq!(planned["modifiedBeforeMs"], now);
        assert_eq!(planned["sort"], "largest");
        assert_eq!(
            spec(
                "Tim tep PDF sap theo dung luong trong thu muc toi chon va sua trong 7 ngay gan day"
            ),
            planned
        );
        assert_eq!(
            spec("Find files PDF by size modified in the last seven days in the selected folder"),
            planned
        );
        let narrow =
            spec("Tìm tệp XLSX tên chứa “Doanh số 2026” lớn hơn 2 MB dưới 5 MiB rồi sắp theo tên");
        assert_eq!(narrow["extension"], "xlsx");
        assert_eq!(narrow["nameContains"], "doanh số 2026");
        assert_eq!(narrow["minBytes"], 2_000_001);
        assert_eq!(narrow["maxBytes"], 5 * 1024 * 1024 - 1);
        assert_eq!(narrow["sort"], "name");
        assert_eq!(
            spec("Tìm tài liệu trong thư mục tôi chọn")["kind"],
            "documents"
        );
        assert_eq!(
            spec("List files images by modification date")["sort"],
            "recent"
        );
    }

    #[test]
    fn unsupported_or_mixed_goals_never_yield_a_broader_search() {
        let now = 2_000 * DAY_MS;
        for goal in [
            "Tìm tệp PDF rồi xóa",
            "Tìm tệp PDF hoặc XLSX",
            "Tìm tệp PDF trong C:/?",
            "Tìm tệp PDF ngoại trừ hồ sơ thuế",
            "Tìm tệp PDF chứa mật khẩu trong nội dung",
            "Tìm tệp PDF và",
            "Tìm tệp PDF sửa trong 0 ngày",
            "Tìm tệp PDF sửa trong 366 ngày",
            "Tìm tệp PDF lớn hơn 18446744073709551615 GB",
            "Tìm tệp PDF dưới 0 byte",
            "Tìm tệp PDF lớn hơn 5 MB dưới 2 MB",
            "Tìm tệp PDF lớn hơn 1 MB lớn hơn 2 MB",
            "Tìm tệp hình ảnh PDF",
            "Tìm tệp tên chứa \"..\\..\"",
            "Tìm tệp tên chứa \" \"",
            "Tìm tệp tên chứa \"bản nháp",
            "List files PDF or delete files",
            "List files larger than 1 widgets",
            "List files alphabetically largest first",
        ] {
            assert!(matches!(prepare(goal, now), Some(Err(()))), "{goal}");
        }
        for goal in [
            "Tìm tệp lớn",
            "Tìm tệp trùng lặp",
            "Phân tích RAM",
            "Đừng tìm tệp PDF",
        ] {
            assert!(prepare(goal, now).is_none(), "{goal}");
        }
    }
}

/// Compile a read-only metadata specification. Folder selection happens after review.
/// An unrecognized clause in a search goal requires clarification for the whole goal.
pub(crate) fn prepare(goal: &str, now_ms: u64) -> Option<Result<Query, ()>> {
    if goal.len() > crate::assistant::MAX_QUERY_BYTES {
        return None;
    }
    let normalized = |text: &str| normalize(text).replace('|', " ");
    let (text, name) = match goal.split_once(['"', '“']) {
        Some((before, after)) => match after.split_once(['"', '”']) {
            Some((literal, remaining)) => (
                format!(
                    "{} milansearchtext {}",
                    normalized(before),
                    normalized(remaining)
                ),
                Some(literal.trim().to_owned()),
            ),
            None => (normalized(goal), None),
        },
        None => (normalized(goal), None),
    };
    let text = text.split_whitespace().collect::<Vec<_>>().join(" ");
    let text = strip(&text, &["hay", "vui long", "please"]).unwrap_or(&text);
    let scope_clauses = [
        "trong thu muc toi chon",
        "trong thu muc da chon",
        "in the selected folder",
        "in a folder i select",
        "in the folder i choose",
    ];
    let leading_scope = strip(text, &scope_clauses);
    let text = leading_scope.unwrap_or(text);
    let documents = strip(text, &["tim tai lieu", "find documents"]);
    let body = documents.or_else(|| {
        strip(
            text,
            &[
                "tim giup toi cac tep",
                "tim giup toi tep",
                "tim cac tep",
                "tim tep",
                "tim cac file",
                "tim file",
                "liet ke cac tep",
                "liet ke tep",
                "find the files",
                "find files",
                "search for files",
                "list files",
            ],
        )
    })?;
    // Keep the existing storage handoff for these bare goals.
    if documents.is_none()
        && leading_scope.is_none()
        && name.is_none()
        && matches!(
            body,
            "" | "lon" | "lon nhat" | "trung lap" | "largest" | "duplicates"
        )
    {
        return None;
    }
    if goal.chars().any(char::is_control)
        || name.as_ref().is_some_and(|text| text.is_empty())
        || goal
            .trim_end_matches('?')
            .contains(['\\', '/', ':', '<', '>', '=', '*', '?'])
    {
        return Some(Err(()));
    }
    let scope = if leading_scope.is_some() {
        "trong thu muc toi chon "
    } else {
        ""
    };
    let kind = if documents.is_some() { "tai lieu " } else { "" };
    Some(filters(format!("{scope}{kind}{body}").trim(), now_ms, name))
}
