#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct SavedReport {
    name: String,
    bytes: usize,
    sha256: String,
}

#[derive(Clone, Copy, Default, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) enum ReportFormat {
    #[default]
    Markdown,
    Docx,
    Text,
    Xlsx,
}

#[cfg(windows)]
impl ReportFormat {
    pub(crate) fn extension(self) -> &'static str {
        match self {
            Self::Markdown => "md",
            Self::Docx => "docx",
            Self::Text => "txt",
            Self::Xlsx => "xlsx",
        }
    }

    pub(crate) fn filter_name(self) -> &'static str {
        match self {
            Self::Markdown => "Markdown",
            Self::Docx => "Word",
            Self::Text => "TXT",
            Self::Xlsx => "Excel",
        }
    }
}

#[cfg(windows)]
pub(crate) fn write_new_report(
    path: &std::path::Path,
    markdown: &str,
    format: ReportFormat,
    before_write: impl FnOnce() -> Result<(), &'static str>,
) -> Result<SavedReport, &'static str> {
    if markdown.is_empty() || markdown.len() > 16 * 1024 {
        return Err("report_invalid_path");
    }
    match format {
        ReportFormat::Markdown | ReportFormat::Text => {
            write_checked_file(path, format.extension(), markdown.as_bytes(), before_write)
        }
        ReportFormat::Docx => {
            let contents = milan_agent_core::office::word_document(markdown)
                .map_err(|_| "report_encode_failed")?;
            write_checked_file(path, format.extension(), &contents, before_write)
        }
        ReportFormat::Xlsx => Err("report_invalid_path"),
    }
}

#[cfg(windows)]
pub(crate) fn write_new_file(
    path: &std::path::Path,
    extension: &str,
    contents: &[u8],
) -> Result<SavedReport, &'static str> {
    write_checked_file(path, extension, contents, || Ok(()))
}

#[cfg(windows)]
pub(crate) fn write_checked_file(
    path: &std::path::Path,
    extension: &str,
    contents: &[u8],
    before_write: impl FnOnce() -> Result<(), &'static str>,
) -> Result<SavedReport, &'static str> {
    use sha2::{Digest, Sha256};
    use std::{
        fs::OpenOptions,
        io::{ErrorKind, Read, Seek, SeekFrom, Write},
        os::windows::fs::OpenOptionsExt,
    };
    let name = path
        .file_name()
        .and_then(|name| name.to_str())
        .ok_or("report_invalid_path")?;
    let (stem, ext) = name.rsplit_once('.').ok_or("report_invalid_path")?;
    let device = stem
        .split('.')
        .next()
        .unwrap_or_default()
        .trim_end()
        .to_ascii_uppercase();
    if !ext.eq_ignore_ascii_case(extension)
        || stem.trim().is_empty()
        || name.len() > 180
        || name.contains([':', '/', '\\'])
        || name.chars().any(char::is_control)
        || matches!(
            device.as_str(),
            "CON" | "PRN" | "AUX" | "NUL" | "CONIN$" | "CONOUT$"
        )
        || device
            .strip_prefix("COM")
            .or_else(|| device.strip_prefix("LPT"))
            .is_some_and(|suffix| {
                matches!(
                    suffix,
                    "0" | "1" | "2" | "3" | "4" | "5" | "6" | "7" | "8" | "9" | "¹" | "²" | "³"
                )
            })
        || contents.is_empty()
        || contents.len() > 8 * 1024 * 1024
    {
        return Err("report_invalid_path");
    }
    let parent = path.parent().ok_or("report_invalid_path")?;
    let pinned = crate::scan_windows::pin(parent).map_err(|_| "report_invalid_path")?;
    before_write()?;
    let mut file = OpenOptions::new()
        .read(true)
        .write(true)
        .create_new(true)
        .share_mode(0)
        .custom_flags(0x00200000) // FILE_FLAG_OPEN_REPARSE_POINT
        .open(pinned.path.join(name))
        .map_err(|error| {
            if error.kind() == ErrorKind::AlreadyExists {
                "report_already_exists"
            } else {
                "report_write_failed"
            }
        })?;
    file.write_all(contents)
        .and_then(|_| file.sync_all())
        .map_err(|_| "report_incomplete_file")?;
    let mut readback = vec![0; contents.len()];
    file.seek(SeekFrom::Start(0))
        .and_then(|_| file.read_exact(&mut readback))
        .map_err(|_| "report_incomplete_file")?;
    if readback != contents
        || file.metadata().map_err(|_| "report_incomplete_file")?.len() != contents.len() as u64
    {
        return Err("report_incomplete_file");
    }
    use std::fmt::Write as _;
    let mut sha256 = String::with_capacity(64);
    for byte in Sha256::digest(&readback) {
        write!(&mut sha256, "{byte:02x}").expect("formatting a string cannot fail");
    }
    Ok(SavedReport {
        name: name.to_owned(),
        bytes: readback.len(),
        sha256,
    })
}

#[cfg(all(windows, test))]
mod tests {
    use super::*;

    fn write_new_report(
        path: &std::path::Path,
        markdown: &str,
        format: ReportFormat,
    ) -> Result<SavedReport, &'static str> {
        super::write_new_report(path, markdown, format, || Ok(()))
    }

    #[test]
    fn research_report_is_created_and_verified_and_cannot_overwrite() {
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let folder =
            std::env::temp_dir().join(format!("milan-rfc-report-{}-{now}", std::process::id()));
        std::fs::create_dir(&folder).unwrap();
        let path = folder.join("Đối chiếu.md");
        let markdown = "# Sources\n\n[1] RFC 9110.";
        let receipt = write_new_report(&path, markdown, ReportFormat::Markdown).unwrap();
        assert_eq!(receipt.bytes, markdown.len());
        assert_eq!(receipt.sha256.len(), 64);
        assert_eq!(std::fs::read_to_string(&path).unwrap(), markdown);
        assert!(matches!(
            write_new_report(&path, "other", ReportFormat::Markdown),
            Err("report_already_exists")
        ));
        assert_eq!(std::fs::read_to_string(&path).unwrap(), markdown);
        assert!(matches!(
            write_new_report(&folder.join("CON.md"), markdown, ReportFormat::Markdown),
            Err("report_invalid_path")
        ));
        assert!(matches!(
            write_new_report(&folder.join("report.txt"), markdown, ReportFormat::Markdown),
            Err("report_invalid_path")
        ));
        let draft = "Nhãn nút đã xác minh";
        let draft_path = folder.join("Bản nháp.txt");
        let receipt = write_new_report(&draft_path, draft, ReportFormat::Text).unwrap();
        assert_eq!(receipt.bytes, draft.len());
        assert_eq!(std::fs::read(&draft_path).unwrap(), draft.as_bytes());
        assert!(matches!(
            write_new_report(&draft_path, "other", ReportFormat::Text),
            Err("report_already_exists")
        ));
        let word_path = folder.join("Đối chiếu.docx");
        assert!(matches!(
            write_new_report(&word_path, markdown, ReportFormat::Markdown),
            Err("report_invalid_path")
        ));
        let word = "# Sources\n\n    [1] Nội dung <mẫu> & trích dẫn.";
        let receipt = write_new_report(&word_path, word, ReportFormat::Docx).unwrap();
        assert_eq!(
            receipt.bytes,
            std::fs::metadata(&word_path).unwrap().len() as usize
        );
        assert!(matches!(
            write_new_report(&word_path, "other", ReportFormat::Docx),
            Err("report_already_exists")
        ));
        let mut archive = zip::ZipArchive::new(std::fs::File::open(word_path).unwrap()).unwrap();
        assert_eq!(archive.len(), 3);
        let mut body = String::new();
        std::io::Read::read_to_string(
            &mut archive.by_name("word/document.xml").unwrap(),
            &mut body,
        )
        .unwrap();
        assert!(body.contains("<w:b/>"));
        assert!(body.contains("Nội dung &lt;mẫu&gt; &amp; trích dẫn."));
        assert!(!body.contains("<mẫu>"));
    }
}
