#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct SavedReport {
    name: String,
    bytes: usize,
    sha256: String,
}

#[cfg(windows)]
pub(crate) fn write_new_markdown(
    path: &std::path::Path,
    markdown: &str,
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
    if !ext.eq_ignore_ascii_case("md")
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
        || markdown.is_empty()
        || markdown.len() > 16 * 1024
    {
        return Err("report_invalid_path");
    }
    let parent = path.parent().ok_or("report_invalid_path")?;
    let pinned = crate::scan_windows::pin(parent).map_err(|_| "report_invalid_path")?;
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
    file.write_all(markdown.as_bytes())
        .and_then(|_| file.sync_all())
        .map_err(|_| "report_incomplete_file")?;
    let mut readback = vec![0; markdown.len()];
    file.seek(SeekFrom::Start(0))
        .and_then(|_| file.read_exact(&mut readback))
        .map_err(|_| "report_incomplete_file")?;
    if readback != markdown.as_bytes()
        || file.metadata().map_err(|_| "report_incomplete_file")?.len() != markdown.len() as u64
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
        let receipt = write_new_markdown(&path, markdown).unwrap();
        assert_eq!(receipt.bytes, markdown.len());
        assert_eq!(receipt.sha256.len(), 64);
        assert_eq!(std::fs::read_to_string(&path).unwrap(), markdown);
        assert!(matches!(
            write_new_markdown(&path, "other"),
            Err("report_already_exists")
        ));
        assert_eq!(std::fs::read_to_string(&path).unwrap(), markdown);
        assert!(matches!(
            write_new_markdown(&folder.join("CON.md"), markdown),
            Err("report_invalid_path")
        ));
        assert!(matches!(
            write_new_markdown(&folder.join("report.txt"), markdown),
            Err("report_invalid_path")
        ));
    }
}
