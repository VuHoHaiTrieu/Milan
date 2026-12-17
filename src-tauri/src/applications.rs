use std::{
    fmt,
    time::{SystemTime, UNIX_EPOCH},
};

#[cfg(windows)]
use crate::domain::{ApplicationInfo, Metric};
use crate::domain::{ApplicationReport, MetricStatus};

#[cfg(windows)]
const MAX_APPLICATIONS: usize = 1000;

#[derive(Debug)]
pub enum ApplicationError {
    ClockUnavailable,
    #[allow(dead_code)]
    Platform(String),
}

impl fmt::Display for ApplicationError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ClockUnavailable => write!(f, "system clock is unavailable"),
            Self::Platform(reason) => write!(f, "application platform adapter failed: {reason}"),
        }
    }
}

#[allow(unreachable_code, unused_variables)]
pub fn collect_application_report(
    app: Option<tauri::AppHandle>,
) -> Result<ApplicationReport, ApplicationError> {
    let collected_at_ms = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(|_| ApplicationError::ClockUnavailable)?
        .as_millis();
    #[cfg(windows)]
    {
        return collect_windows(collected_at_ms);
    }
    #[cfg(target_os = "android")]
    {
        return crate::platform::collect_android_application_report(app.as_ref())
            .map_err(ApplicationError::Platform);
    }
    #[cfg(not(any(windows, target_os = "android")))]
    let _ = app;
    Ok(ApplicationReport {
        collected_at_ms,
        status: MetricStatus::Unsupported,
        applications: Vec::new(),
        observed_count: 0,
        returned_count: 0,
        inaccessible_count: 0,
        truncated: false,
        reason: Some("Installed application enumeration is unsupported on this platform".into()),
    })
}

#[cfg(windows)]
fn collect_windows(collected_at_ms: u128) -> Result<ApplicationReport, ApplicationError> {
    use std::collections::BTreeMap;
    use windows::Win32::System::Registry::{
        HKEY, HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE, KEY_READ, KEY_WOW64_32KEY, KEY_WOW64_64KEY,
        RegCloseKey, RegEnumKeyExW, RegOpenKeyExW,
    };
    use windows::core::PCWSTR;

    let paths = [
        (HKEY_LOCAL_MACHINE, KEY_WOW64_64KEY, "HKLM64"),
        (HKEY_LOCAL_MACHINE, KEY_WOW64_32KEY, "HKLM32"),
        (HKEY_CURRENT_USER, KEY_WOW64_64KEY, "HKCU"),
    ];
    let mut by_identity = BTreeMap::<String, ApplicationInfo>::new();
    let mut observed_count = 0u32;
    let mut inaccessible_count = 0u32;
    for (root, view, source) in paths {
        let subkey: Vec<u16> = "SOFTWARE\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\"
            .encode_utf16()
            .chain(std::iter::once(0))
            .collect();
        let mut key = HKEY::default();
        if unsafe {
            RegOpenKeyExW(
                root,
                PCWSTR(subkey.as_ptr()),
                Some(0),
                KEY_READ | view,
                &mut key,
            )
        }
        .is_err()
        {
            inaccessible_count += 1;
            continue;
        }
        let mut index = 0;
        loop {
            let mut name = [0u16; 512];
            let mut name_len = name.len() as u32;
            let result = unsafe {
                RegEnumKeyExW(
                    key,
                    index,
                    Some(windows::core::PWSTR(name.as_mut_ptr())),
                    &mut name_len,
                    None,
                    None,
                    None,
                    None,
                )
            };
            if result.is_err() {
                break;
            }
            index += 1;
            let identity = String::from_utf16_lossy(&name[..name_len as usize]);
            if identity.is_empty() {
                continue;
            }
            let child_name: Vec<u16> = identity.encode_utf16().chain(std::iter::once(0)).collect();
            let mut child = HKEY::default();
            if unsafe {
                RegOpenKeyExW(
                    key,
                    PCWSTR(child_name.as_ptr()),
                    Some(0),
                    KEY_READ,
                    &mut child,
                )
            }
            .is_err()
            {
                inaccessible_count += 1;
                continue;
            }
            let value = |label: &str| read_string(child, label);
            let display = value("DisplayName");
            if display.is_none() {
                unsafe {
                    let _ = RegCloseKey(child);
                }
                continue;
            }
            observed_count = observed_count.saturating_add(1);
            let estimated_kib = read_dword(child, "EstimatedSize");
            let item = ApplicationInfo {
                identity: identity.clone(),
                name: metric(display),
                version: metric(value("DisplayVersion")),
                publisher: metric(value("Publisher")),
                installed_size_bytes: estimated_kib
                    .map(|kb| Metric::available(kb.saturating_mul(1024)))
                    .unwrap_or_else(|| {
                        Metric::unavailable("Windows did not report installed size")
                    }),
                installed_size_estimated: estimated_kib.is_some(),
                source: source.into(),
            };
            insert_application(&mut by_identity, item);
            unsafe {
                let _ = RegCloseKey(child);
            }
            if observed_count as usize >= MAX_APPLICATIONS {
                break;
            }
        }
        unsafe {
            let _ = RegCloseKey(key);
        }
        if observed_count as usize >= MAX_APPLICATIONS {
            break;
        }
    }
    let truncated = observed_count as usize >= MAX_APPLICATIONS;
    let applications = by_identity.into_values().collect::<Vec<_>>();
    let returned_count = applications.len() as u32;
    Ok(ApplicationReport {
        collected_at_ms,
        status: if inaccessible_count > 0 {
            MetricStatus::PartiallySupported
        } else {
            MetricStatus::Available
        },
        applications,
        observed_count,
        returned_count,
        inaccessible_count,
        truncated,
        reason: (inaccessible_count > 0)
            .then(|| "Some Windows uninstall registry views or keys were inaccessible".into()),
    })
}

#[cfg(windows)]
fn read_string(key: windows::Win32::System::Registry::HKEY, label: &str) -> Option<String> {
    use windows::Win32::System::Registry::RegQueryValueExW;
    use windows::core::PCWSTR;
    let name: Vec<u16> = label.encode_utf16().chain(std::iter::once(0)).collect();
    let mut size = 0u32;
    let mut kind = windows::Win32::System::Registry::REG_VALUE_TYPE(0);
    if unsafe {
        RegQueryValueExW(
            key,
            PCWSTR(name.as_ptr()),
            None,
            Some(&mut kind as *mut _),
            None,
            Some(&mut size),
        )
    }
    .is_err()
        || size < 2
    {
        return None;
    }
    if kind != windows::Win32::System::Registry::REG_SZ
        && kind != windows::Win32::System::Registry::REG_EXPAND_SZ
    {
        return None;
    }
    let mut data = vec![0u8; size as usize];
    if unsafe {
        RegQueryValueExW(
            key,
            PCWSTR(name.as_ptr()),
            None,
            Some(&mut kind as *mut _),
            Some(data.as_mut_ptr()),
            Some(&mut size),
        )
    }
    .is_err()
    {
        return None;
    }
    let words = data[..size as usize]
        .as_chunks::<2>()
        .0
        .iter()
        .map(|b| u16::from_le_bytes([b[0], b[1]]))
        .take_while(|c| *c != 0)
        .collect::<Vec<_>>();
    Some(String::from_utf16_lossy(&words)).filter(|s| !s.trim().is_empty())
}

#[cfg(windows)]
fn read_dword(key: windows::Win32::System::Registry::HKEY, label: &str) -> Option<u64> {
    use windows::Win32::System::Registry::RegQueryValueExW;
    use windows::core::PCWSTR;
    let name: Vec<u16> = label.encode_utf16().chain(std::iter::once(0)).collect();
    let mut size = 4u32;
    let mut kind = windows::Win32::System::Registry::REG_VALUE_TYPE(0);
    let mut data = [0u8; 4];
    let result = unsafe {
        RegQueryValueExW(
            key,
            PCWSTR(name.as_ptr()),
            None,
            Some(&mut kind as *mut _),
            Some(data.as_mut_ptr()),
            Some(&mut size),
        )
    };
    if result.is_err()
        || (kind != windows::Win32::System::Registry::REG_DWORD
            && kind != windows::Win32::System::Registry::REG_DWORD_LITTLE_ENDIAN)
    {
        return None;
    }
    Some(u32::from_le_bytes(data) as u64)
}

#[cfg(windows)]
fn metric(value: Option<String>) -> Metric<String> {
    value
        .map(Metric::available)
        .unwrap_or_else(|| Metric::unavailable("metadata is unavailable"))
}

#[cfg(windows)]
fn insert_application(
    applications: &mut std::collections::BTreeMap<String, ApplicationInfo>,
    item: ApplicationInfo,
) {
    applications.entry(item.identity.clone()).or_insert(item);
}

#[cfg(test)]
mod tests {
    #[cfg(windows)]
    use super::{collect_application_report, insert_application, metric};
    #[cfg(windows)]
    use crate::domain::{ApplicationInfo, Metric};

    #[cfg(windows)]
    #[test]
    fn missing_metadata_stays_unavailable() {
        let value = metric(None);
        assert!(value.value.is_none());
        assert!(matches!(
            value.status,
            crate::domain::MetricStatus::Unavailable
        ));
        assert!(value.reason.is_some());
    }

    #[test]
    fn report_status_serializes_with_coverage_fields() {
        let report = crate::domain::ApplicationReport {
            collected_at_ms: 1,
            status: crate::domain::MetricStatus::PartiallySupported,
            applications: Vec::new(),
            observed_count: 3,
            returned_count: 2,
            inaccessible_count: 1,
            truncated: true,
            reason: Some("fixture".into()),
        };
        let json = serde_json::to_string(&report).expect("report should serialize");
        assert!(json.contains("observedCount"));
        assert!(json.contains("returnedCount"));
        assert!(json.contains("inaccessibleCount"));
        assert!(json.contains("partiallySupported"));
    }

    #[cfg(windows)]
    #[test]
    fn duplicate_registry_identity_keeps_one_entry() {
        let mut entries = std::collections::BTreeMap::new();
        let first = ApplicationInfo {
            identity: "same-id".into(),
            name: metric(Some("First".into())),
            version: metric(Some("1".into())),
            publisher: Metric::unavailable("missing"),
            installed_size_bytes: Metric::unavailable("missing"),
            installed_size_estimated: false,
            source: "first".into(),
        };
        let second = ApplicationInfo {
            identity: "same-id".into(),
            name: metric(Some("Second".into())),
            version: metric(Some("2".into())),
            publisher: Metric::unavailable("missing"),
            installed_size_bytes: Metric::unavailable("missing"),
            installed_size_estimated: false,
            source: "second".into(),
        };
        insert_application(&mut entries, first);
        insert_application(&mut entries, second);
        assert_eq!(entries.len(), 1);
        assert_eq!(entries["same-id"].name.value.as_deref(), Some("First"));
    }

    #[cfg(windows)]
    #[test]
    fn reads_real_windows_registry_without_mutation() {
        let report =
            collect_application_report(None).expect("registry read should return a report");
        assert!(report.collected_at_ms > 0);
        assert_eq!(report.returned_count as usize, report.applications.len());
        assert!(report.returned_count <= report.observed_count);
    }
}
