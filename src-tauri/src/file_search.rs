use crate::domain::ScanEntry;
use serde::{Deserialize, Serialize};

pub(crate) const RESULT_LIMIT: usize = 100;
const PARAM_LIMIT: u64 = (1 << 53) - 1;

#[derive(Clone, Copy, Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) enum FileKind {
    Images,
    Videos,
    Audio,
    Documents,
    Archives,
    Installers,
    Apk,
}

impl FileKind {
    #[cfg(windows)]
    const ALL: [Self; 7] = [
        Self::Images,
        Self::Videos,
        Self::Audio,
        Self::Documents,
        Self::Archives,
        Self::Installers,
        Self::Apk,
    ];

    #[cfg(windows)]
    fn name(self) -> &'static str {
        match self {
            Self::Images => "images",
            Self::Videos => "videos",
            Self::Audio => "audio",
            Self::Documents => "documents",
            Self::Archives => "archives",
            Self::Installers => "installers",
            Self::Apk => "apk",
        }
    }

    #[cfg(any(windows, target_os = "android"))]
    fn extensions(self) -> &'static [&'static str] {
        match self {
            Self::Images => &["jpg", "jpeg", "png", "gif", "webp", "svg", "bmp"],
            Self::Videos => &["mp4", "mkv", "mov", "avi", "webm"],
            Self::Audio => &["mp3", "wav", "flac", "m4a", "ogg"],
            Self::Documents => &[
                "pdf", "doc", "docx", "xls", "xlsx", "ppt", "pptx", "txt", "md",
            ],
            Self::Archives => &["zip", "7z", "rar", "tar", "gz"],
            Self::Installers => &["msi", "exe", "dmg", "pkg"],
            Self::Apk => &["apk", "aab"],
        }
    }
}

#[cfg(windows)]
pub(crate) fn category(extension: Option<&str>) -> &'static str {
    let Some(extension) = extension else {
        return "unknown";
    };
    if let Some(kind) = FileKind::ALL
        .iter()
        .find(|kind| kind.extensions().contains(&extension))
    {
        return kind.name();
    }
    match extension {
        "rs" | "ts" | "tsx" | "js" | "jsx" | "py" | "java" | "kt" | "go" | "c" | "cpp" | "h" => {
            "source"
        }
        "tmp" | "temp" | "bak" => "temporary",
        "log" => "logs",
        _ => "other",
    }
}

#[derive(Clone, Copy, Debug, Default, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) enum Sort {
    #[default]
    Largest,
    Recent,
    Name,
}

#[derive(Clone, Debug, Default, Deserialize, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct Query {
    name_contains: Option<String>,
    extension: Option<String>,
    kind: Option<FileKind>,
    min_bytes: Option<u64>,
    max_bytes: Option<u64>,
    modified_after_ms: Option<u64>,
    modified_before_ms: Option<u64>,
    #[serde(default)]
    sort: Sort,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct Report {
    pub(crate) entries: Vec<ScanEntry>,
    pub(crate) matched: u64,
    pub(crate) unknown_metadata: u64,
}

impl Query {
    pub(crate) fn validate(mut self) -> Result<Self, String> {
        if let Some(name) = self.name_contains.take() {
            let name = name.trim();
            if name.len() > 256
                || name
                    .chars()
                    .any(|ch| ch.is_control() || matches!(ch, '/' | '\\'))
            {
                return Err("invalid_search_name".into());
            }
            self.name_contains = (!name.is_empty()).then(|| name.to_lowercase());
        }
        if let Some(extension) = self.extension.take() {
            let extension = extension.trim().trim_start_matches('.');
            if extension.len() > 24
                || !extension
                    .bytes()
                    .all(|unit| unit.is_ascii_alphanumeric() || matches!(unit, b'-' | b'_'))
            {
                return Err("invalid_search_extension".into());
            }
            self.extension = (!extension.is_empty()).then(|| extension.to_ascii_lowercase());
        }
        for (min, max) in [
            (self.min_bytes, self.max_bytes),
            (self.modified_after_ms, self.modified_before_ms),
        ] {
            if min.into_iter().chain(max).any(|value| value > PARAM_LIMIT)
                || min.zip(max).is_some_and(|(min, max)| min > max)
            {
                return Err("invalid_search_range".into());
            }
        }
        Ok(self)
    }

    #[cfg(target_os = "android")]
    pub(crate) fn android_payload(query: Option<&Self>) -> Result<String, String> {
        #[derive(Serialize)]
        #[serde(rename_all = "camelCase")]
        struct Wire<'a> {
            #[serde(flatten)]
            search: &'a Query,
            category_extensions: Option<&'static [&'static str]>,
        }
        let wire = query.map(|search| Wire {
            search,
            category_extensions: search.kind.map(FileKind::extensions),
        });
        serde_json::to_string(&wire).map_err(|_| "invalid_search".into())
    }
}

#[cfg(windows)]
pub(crate) struct Collector {
    query: Query,
    report: Report,
}

#[cfg(windows)]
impl Collector {
    pub(crate) fn new(query: Query) -> Self {
        Self {
            query,
            report: Report::default(),
        }
    }

    pub(crate) fn observe(&mut self, entry: &ScanEntry, filename: &str, extension: Option<&str>) {
        use std::cmp::Ordering;
        let query = &self.query;
        if query
            .name_contains
            .as_ref()
            .is_some_and(|name| !filename.to_lowercase().contains(name))
            || query
                .extension
                .as_deref()
                .is_some_and(|ext| Some(ext) != extension)
            || query
                .kind
                .is_some_and(|kind| extension.is_none_or(|ext| !kind.extensions().contains(&ext)))
        {
            return;
        }
        let size = entry.size_bytes.map(u128::from);
        for (value, min, max) in [
            (size, query.min_bytes, query.max_bytes),
            (
                entry.modified_at_ms,
                query.modified_after_ms,
                query.modified_before_ms,
            ),
        ] {
            if value.is_some_and(|value| {
                min.is_some_and(|min| value < min.into())
                    || max.is_some_and(|max| value > max.into())
            }) {
                return;
            }
        }
        if (size.is_none() && (query.min_bytes.is_some() || query.max_bytes.is_some()))
            || (entry.modified_at_ms.is_none()
                && (query.modified_after_ms.is_some() || query.modified_before_ms.is_some()))
        {
            self.report.unknown_metadata += 1;
            return;
        }
        self.report.matched += 1;
        let index = self.report.entries.partition_point(|other| {
            let order = match query.sort {
                Sort::Largest => entry.size_bytes.cmp(&other.size_bytes),
                Sort::Recent => entry.modified_at_ms.cmp(&other.modified_at_ms),
                Sort::Name => Ordering::Equal,
            };
            order
                .then_with(|| other.relative_path.cmp(&entry.relative_path))
                .is_lt()
        });
        if index < RESULT_LIMIT {
            self.report.entries.insert(index, entry.clone());
            self.report.entries.truncate(RESULT_LIMIT);
        }
    }

    pub(crate) fn finish(self) -> Report {
        self.report
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn search_validation_rejects_paths_invalid_order_and_unknown_fields() {
        for params in [
            r#"{"nameContains":"../folder"}"#,
            r#"{"extension":"zip*"}"#,
            r#"{"minBytes":256,"maxBytes":255}"#,
            r#"{"modifiedAfterMs":99,"modifiedBeforeMs":90}"#,
            r#"{"minBytes":9007199254740992}"#,
        ] {
            assert!(
                serde_json::from_str::<Query>(params)
                    .unwrap()
                    .validate()
                    .is_err()
            );
        }
        assert!(serde_json::from_str::<Query>(r#"{"scopePath":"D:/"}"#).is_err());
    }

    #[test]
    #[cfg(windows)]
    fn result_limit_keeps_best_matches_and_distinguishes_missing_metadata() {
        let query = serde_json::from_str::<Query>(
            r#"{"nameContains":" BÁO CÁO ","extension":".PDF","kind":"documents","minBytes":20,"modifiedAfterMs":1}"#,
        ).unwrap().validate().unwrap();
        let mut search = Collector::new(query);
        let entry = |relative_path: String, size_bytes, modified_at_ms| ScanEntry {
            relative_path,
            is_directory: false,
            size_bytes,
            category: None,
            modified_at_ms,
        };
        for size in 20..150 {
            search.observe(
                &entry(format!("reports/report-{size}.pdf"), Some(size), Some(5)),
                "Báo cáo.PDF",
                Some("pdf"),
            );
        }
        search.observe(
            &entry("unknown.pdf".into(), Some(35), None),
            "Báo cáo.PDF",
            Some("pdf"),
        );
        search.observe(
            &entry("too-small.pdf".into(), Some(19), None),
            "Báo cáo.PDF",
            Some("pdf"),
        );
        search.observe(
            &entry("not-a-doc.bin".into(), Some(400), Some(5)),
            "Báo cáo.bin",
            Some("bin"),
        );
        let report = search.finish();
        assert_eq!(report.matched, 130);
        assert_eq!(report.unknown_metadata, 1);
        assert_eq!(report.entries.len(), RESULT_LIMIT);
        assert_eq!(report.entries.first().unwrap().size_bytes, Some(149));
        assert_eq!(report.entries.last().unwrap().size_bytes, Some(50));
    }
}
