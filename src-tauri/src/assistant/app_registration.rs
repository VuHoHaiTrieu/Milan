use super::{Language, Observation, StepStatus, normalize};
use crate::desktop_com::WinRtApartment;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};
use windows::{
    ApplicationModel::AppInfo,
    Win32::{
        System::Com::CoTaskMemFree,
        UI::Shell::{
            BHID_EnumItems, FOLDERID_AppsFolder, IEnumShellItems, IShellItem, KF_FLAG_DEFAULT,
            SHCreateItemInKnownFolder, SIGDN, SIGDN_NORMALDISPLAY, SIGDN_PARENTRELATIVEPARSING,
        },
    },
    core::{HSTRING, PCWSTR},
};

const MAX_ENTRIES: usize = 512;
const MAX_OPTIONS: usize = 3;

struct Entry {
    label: String,
    parsing_name: String,
}

fn display_name(item: &IShellItem, kind: SIGDN) -> Option<String> {
    // SAFETY: COM is initialized on the worker. The Shell allocates this
    // NUL-terminated string with the COM task allocator.
    let value = unsafe { item.GetDisplayName(kind) }.ok()?;
    if value.is_null() {
        return None;
    }
    let name = unsafe { value.to_string() }.ok();
    unsafe { CoTaskMemFree(Some(value.0.cast())) };
    name.filter(|name| !name.is_empty() && name.len() <= 512)
}

fn visible(value: &str) -> String {
    value
        .chars()
        .filter(|ch| {
            !ch.is_control() && !matches!(ch, '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}')
        })
        .take(180)
        .collect()
}

fn package_registration(id: &str) -> Option<(String, String)> {
    let (family, application) = id.split_once('!')?;
    if family.is_empty()
        || application.is_empty()
        || !id
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || b".!_-".contains(&byte))
    {
        return None;
    }
    let app = AppInfo::GetFromAppUserModelId(&HSTRING::from(id)).ok()?;
    if app.AppUserModelId().ok()? != id || app.PackageFamilyName().ok()? != family {
        return None;
    }
    let package = app.Package().ok()?.Id().ok()?;
    if package.FamilyName().ok()? != family {
        return None;
    }
    Some((
        package.FullName().ok()?.to_string_lossy(),
        package.Publisher().ok()?.to_string_lossy(),
    ))
}

fn close_spelling(left: &str, right: &str) -> bool {
    let (short, long) = if left.len() <= right.len() {
        (left.as_bytes(), right.as_bytes())
    } else {
        (right.as_bytes(), left.as_bytes())
    };
    if short.len() < 5 || long.len() - short.len() > 1 {
        return false;
    }
    let first = short.iter().zip(long).take_while(|(a, b)| a == b).count();
    if short.len() < long.len() {
        return short[first..] == long[first + 1..];
    }
    short.get(first).is_some() && short[first + 1..] == long[first + 1..]
}

fn rank(query: &str, label: &str) -> Option<u8> {
    let folded = normalize(label);
    if folded == query {
        Some(0)
    } else if query.len() >= 3
        && folded
            .strip_prefix(query)
            .is_some_and(|tail| tail.starts_with(' '))
    {
        Some(1)
    } else if close_spelling(query, &folded) {
        Some(2)
    } else {
        None
    }
}

pub(super) fn observe(
    query: &str,
    l: Language,
    cancelled: impl Fn() -> bool,
) -> Result<Observation, ()> {
    let _apartment = WinRtApartment::enter().map_err(|_| ())?;
    let started = Instant::now();
    // SAFETY: the CLSID and handler are fixed Windows registration interfaces.
    // Only display and parsing names are requested; link resolution is unused.
    let folder: IShellItem =
        unsafe { SHCreateItemInKnownFolder(&FOLDERID_AppsFolder, KF_FLAG_DEFAULT, PCWSTR::null()) }
            .map_err(|_| ())?;
    let items: IEnumShellItems =
        unsafe { folder.BindToHandler(None, &BHID_EnumItems) }.map_err(|_| ())?;
    let mut matches = Vec::new();
    let mut complete = false;
    for _ in 0..MAX_ENTRIES {
        if cancelled() {
            return Err(());
        }
        if started.elapsed() >= Duration::from_secs(4) {
            break;
        }
        let mut slot = [None];
        let mut fetched = 0;
        if unsafe { items.Next(&mut slot, Some(&mut fetched)) }.is_err() {
            break;
        }
        if fetched == 0 {
            complete = true;
            break;
        }
        if let Some(item) = slot[0].as_ref()
            && let Some(label) = display_name(item, SIGDN_NORMALDISPLAY)
            && let Some(score) = rank(query, &label)
        {
            let parsing_name = display_name(item, SIGDN_PARENTRELATIVEPARSING).unwrap_or_default();
            matches.push((
                score,
                Entry {
                    label,
                    parsing_name,
                },
            ));
        }
    }
    matches.sort_by(|(left, a), (right, b)| left.cmp(right).then(a.label.cmp(&b.label)));
    let mut evidence = Vec::new();
    let status = match matches.as_slice() {
        [] => {
            evidence.push(
                l.text(
                    "Danh sách menu Bắt đầu đã đọc chưa có mục phù hợp.",
                    "No matching entry was found in the observed Start menu registrations.",
                )
                .into(),
            );
            StepStatus::Unavailable
        }
        [(0, entry), rest @ ..] if complete && rest.first().is_none_or(|(score, _)| *score > 0) => {
            evidence.push(visible(&entry.label));
            if let Some((package, publisher)) = package_registration(&entry.parsing_name) {
                evidence.push(format!(
                    "{} · {}",
                    l.text("Định danh đăng ký Windows", "Windows registration ID"),
                    visible(&entry.parsing_name)
                ));
                evidence.push(format!(
                    "{} · {}",
                    l.text("Gói đã đăng ký", "Registered package"),
                    visible(&package)
                ));
                evidence.push(format!(
                    "{} · {}",
                    l.text(
                        "Nhà phát hành trong đăng ký gói",
                        "Publisher in package registration"
                    ),
                    visible(&publisher)
                ));
                StepStatus::Completed
            } else {
                evidence.push(l.text("Đã tìm thấy mục đăng ký của Windows. Tệp thực thi cần phép kiểm riêng.", "A Windows registration was found. Executable verification is a separate check.").into());
                StepStatus::Partial
            }
        }
        _ => {
            evidence.push(
                l.text(
                    "Hãy chọn đúng tên ứng dụng từ các mục quan sát được.",
                    "Choose the exact app name from the observed registrations.",
                )
                .into(),
            );
            evidence.extend(
                matches
                    .iter()
                    .take(MAX_OPTIONS)
                    .map(|(_, entry)| visible(&entry.label)),
            );
            StepStatus::RequiresInput
        }
    };
    if !complete {
        evidence.push(
            l.text(
                "Mới kiểm tra được một phần danh sách đăng ký.",
                "Only part of the registration list could be checked.",
            )
            .into(),
        );
    }
    let collected_at_ms = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(|_| ())?
        .as_millis();
    Ok(Observation {
        status,
        collected_at_ms,
        evidence,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ranks_exact_names_before_prefixes_and_one_letter_edits() {
        assert_eq!(rank("windows security", "Windows Security"), Some(0));
        assert_eq!(rank("windows", "Windows Security"), Some(1));
        assert_eq!(rank("window security", "Windows Security"), Some(2));
        assert_eq!(rank("wind", "Window Security"), None);
        assert_eq!(rank("security", "Windows Security"), None);
        assert!(package_registration("C:\\Apps\\editor.exe").is_none());
    }
}
