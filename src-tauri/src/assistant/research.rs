use serde::Serialize;

#[cfg(any(windows, test))]
const MAX_QUERY_BYTES: usize = 192;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct SearchResults {
    retrieved_at_ms: u128,
    sources: Vec<Source>,
}

#[derive(Serialize)]
struct Source {
    title: String,
    url: String,
    excerpt: Option<String>,
}

#[cfg(any(windows, test))]
fn host(language: &str) -> Result<&'static str, &'static str> {
    match language {
        "vi" => Ok("vi.wikipedia.org"),
        "en" => Ok("en.wikipedia.org"),
        _ => Err("search_invalid_query"),
    }
}

#[cfg(any(windows, test))]
fn endpoint(query: &str) -> Result<String, &'static str> {
    let query = query.trim();
    if query.is_empty()
        || query.len() > MAX_QUERY_BYTES
        || query.chars().any(char::is_control)
        || query.contains(['@', '/', '\\', ':'])
    {
        return Err("search_invalid_query");
    }
    let mut path = String::from(
        "/w/api.php?action=query&format=json&formatversion=2&generator=search&gsrlimit=3&gsrnamespace=0&prop=extracts&exintro=1&explaintext=1&exchars=240&exlimit=3&gsrsearch=",
    );
    use std::fmt::Write;
    for byte in query.bytes() {
        if byte.is_ascii_alphanumeric() || b"-._~".contains(&byte) {
            path.push(char::from(byte));
        } else {
            write!(&mut path, "%{byte:02X}").expect("formatting a string cannot fail");
        }
    }
    Ok(path)
}

#[cfg(any(windows, test))]
fn decode(bytes: &[u8], host: &str, retrieved_at_ms: u128) -> Result<SearchResults, &'static str> {
    use serde::Deserialize;
    #[derive(Deserialize)]
    struct Envelope {
        query: Option<Pages>,
        error: Option<serde_json::Value>,
    }
    #[derive(Deserialize)]
    struct Pages {
        pages: Vec<Page>,
    }
    #[derive(Deserialize)]
    struct Page {
        pageid: u64,
        index: u32,
        title: String,
        extract: Option<String>,
    }

    let data: Envelope = serde_json::from_slice(bytes).map_err(|_| "search_unavailable")?;
    if data.error.is_some() {
        return Err("search_unavailable");
    }
    let mut pages = data.query.map_or_else(Vec::new, |data| data.pages);
    pages.sort_by_key(|page| page.index);
    let mut seen = std::collections::HashSet::new();
    let bounded_text = |text: String, limit| -> Option<String> {
        let text: String = text
            .trim()
            .chars()
            .filter(|ch| !ch.is_control())
            .take(limit)
            .collect();
        (!text.is_empty()).then_some(text)
    };
    let sources = pages
        .into_iter()
        .filter(|page| page.pageid != 0 && seen.insert(page.pageid))
        .filter_map(|page| {
            Some(Source {
                title: bounded_text(page.title, 180)?,
                url: format!("https://{host}/?curid={}", page.pageid),
                excerpt: page.extract.and_then(|text| bounded_text(text, 260)),
            })
        })
        .take(3)
        .collect();
    Ok(SearchResults {
        retrieved_at_ms,
        sources,
    })
}

#[cfg(windows)]
pub(crate) fn search(
    query: &str,
    language: &str,
    cancelled: impl Fn() -> bool,
) -> Result<SearchResults, &'static str> {
    use std::{
        ffi::c_void,
        ptr,
        time::{Duration, Instant, SystemTime, UNIX_EPOCH},
    };
    use windows::{
        Win32::Networking::WinHttp::*,
        core::{PCWSTR, w},
    };

    struct Handle(std::ptr::NonNull<c_void>);
    impl Handle {
        fn new(raw: *mut c_void) -> Result<Self, &'static str> {
            std::ptr::NonNull::new(raw)
                .map(Self)
                .ok_or("search_unavailable")
        }
        fn raw(&self) -> *mut c_void {
            self.0.as_ptr()
        }
    }
    impl Drop for Handle {
        fn drop(&mut self) {
            // SAFETY: this handle is exclusively owned and closed once.
            let _ = unsafe { WinHttpCloseHandle(self.raw()) };
        }
    }

    let host = host(language)?;
    let path = endpoint(query)?;
    let host_utf16: Vec<u16> = host.encode_utf16().chain([0]).collect();
    let path_utf16: Vec<u16> = path.encode_utf16().chain([0]).collect();
    let deadline = Instant::now() + Duration::from_secs(10);
    let remaining = || {
        if cancelled() {
            return Err("search_stopped");
        }
        let left = deadline
            .saturating_duration_since(Instant::now())
            .as_millis();
        if left == 0 {
            return Err("search_unavailable");
        }
        Ok(left.min(3000) as i32)
    };
    let fail = |_| {
        if cancelled() {
            "search_stopped"
        } else {
            "search_unavailable"
        }
    };
    let mut bytes = Vec::new();
    // SAFETY: strings are fixed or locally constructed and NUL-terminated; all
    // buffers outlive these synchronous calls, and handles close in reverse order.
    unsafe {
        let session = Handle::new(WinHttpOpen(
            w!("Milan/0.2 (https://github.com/VuHoHaiTrieu/Milan)"),
            WINHTTP_ACCESS_TYPE_NO_PROXY,
            PCWSTR::null(),
            PCWSTR::null(),
            0,
        ))?;
        WinHttpSetTimeouts(session.raw(), 2000, 2000, 2000, remaining()?).map_err(fail)?;
        let connection = Handle::new(WinHttpConnect(
            session.raw(),
            PCWSTR(host_utf16.as_ptr()),
            443,
            0,
        ))?;
        let request = Handle::new(WinHttpOpenRequest(
            connection.raw(),
            w!("GET"),
            PCWSTR(path_utf16.as_ptr()),
            PCWSTR::null(),
            PCWSTR::null(),
            ptr::null(),
            WINHTTP_FLAG_SECURE,
        ))?;
        let disabled =
            WINHTTP_DISABLE_REDIRECTS | WINHTTP_DISABLE_COOKIES | WINHTTP_DISABLE_AUTHENTICATION;
        WinHttpSetOption(
            Some(request.raw()),
            WINHTTP_OPTION_DISABLE_FEATURE,
            Some(&disabled.to_ne_bytes()),
        )
        .map_err(fail)?;
        WinHttpSetOption(
            Some(request.raw()),
            WINHTTP_OPTION_MAX_RESPONSE_HEADER_SIZE,
            Some(&8192u32.to_ne_bytes()),
        )
        .map_err(fail)?;
        WinHttpSendRequest(request.raw(), None, None, 0, 0, 0).map_err(fail)?;
        WinHttpSetTimeouts(request.raw(), 2000, 2000, 2000, remaining()?).map_err(fail)?;
        WinHttpReceiveResponse(request.raw(), ptr::null_mut()).map_err(fail)?;
        let mut status = 0u32;
        let mut size = 4;
        WinHttpQueryHeaders(
            request.raw(),
            WINHTTP_QUERY_STATUS_CODE | WINHTTP_QUERY_FLAG_NUMBER,
            PCWSTR::null(),
            Some((&mut status as *mut u32).cast()),
            &mut size,
            ptr::null_mut(),
        )
        .map_err(fail)?;
        if status != 200 {
            return Err("search_unavailable");
        }
        let mut chunk = [0; 4096];
        loop {
            WinHttpSetTimeouts(request.raw(), 2000, 2000, 2000, remaining()?).map_err(fail)?;
            let mut read = 0;
            WinHttpReadData(
                request.raw(),
                chunk.as_mut_ptr().cast(),
                chunk.len() as u32,
                &mut read,
            )
            .map_err(fail)?;
            if read == 0 {
                break;
            }
            if bytes.len() + read as usize > 32 * 1024 {
                return Err("search_unavailable");
            }
            bytes.extend_from_slice(&chunk[..read as usize]);
        }
    }
    remaining()?;
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(|_| "search_unavailable")?;
    decode(&bytes, host, now.as_millis())
}

#[cfg(not(windows))]
pub(crate) fn search(
    _: &str,
    _: &str,
    _: impl Fn() -> bool,
) -> Result<SearchResults, &'static str> {
    Err("search_unsupported")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn query_uses_a_fixed_endpoint_and_encodes_delimiters() {
        assert!(
            endpoint("bộ nhớ & action=edit")
                .unwrap()
                .ends_with("b%E1%BB%99%20nh%E1%BB%9B%20%26%20action%3Dedit")
        );
        for query in [
            "",
            "http://example.com",
            "me@example.com",
            r"C:\personal",
            "hello\nworld",
        ] {
            assert!(endpoint(query).is_err());
        }
        assert!(host("other").is_err());
    }

    #[test]
    fn ranking_citations_and_missing_extract_follow_source_metadata() {
        let json = br#"{"query":{"pages":[
            {"pageid":7,"index":2,"title":"Fixture B","extract":"Plain text"},
            {"pageid":4,"index":1,"title":"Fixture A","fullurl":"https://invalid.example"},
            {"pageid":7,"index":3,"title":"Duplicate"}
        ]}}"#;
        let result = decode(json, host("en").unwrap(), 123).unwrap();
        assert_eq!(result.retrieved_at_ms, 123);
        assert_eq!(result.sources.len(), 2);
        assert_eq!(result.sources[0].title, "Fixture A");
        assert_eq!(result.sources[0].url, "https://en.wikipedia.org/?curid=4");
        assert!(result.sources[0].excerpt.is_none());
        assert!(decode(br#"{"error":{"code":"maxlag"}}"#, host("vi").unwrap(), 0).is_err());
    }
}
