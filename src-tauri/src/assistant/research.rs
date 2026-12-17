use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) enum Provider {
    #[default]
    Wikipedia,
    Crossref,
    RfcEditor,
    Compare,
}

#[cfg(any(windows, test))]
const MAX_QUERY_BYTES: usize = 192;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct SearchResults {
    retrieved_at_ms: u128,
    sources: Vec<Source>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    failed_providers: Vec<&'static str>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Source {
    title: String,
    url: String,
    excerpt: Option<String>,
    provider: &'static str,
    published: Option<String>,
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
fn append_query(mut path: String, query: &str) -> Result<String, &'static str> {
    let query = query.trim();
    if query.is_empty()
        || query.len() > MAX_QUERY_BYTES
        || query.chars().any(char::is_control)
        || query.contains(['@', '/', '\\', ':'])
    {
        return Err("search_invalid_query");
    }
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
fn endpoint(query: &str) -> Result<String, &'static str> {
    append_query("/w/api.php?action=query&format=json&formatversion=2&generator=search&gsrlimit=3&gsrnamespace=0&prop=extracts&exintro=1&explaintext=1&exchars=240&exlimit=3&gsrsearch=".into(), query)
}

#[cfg(any(windows, test))]
fn bounded_text(text: String, limit: usize) -> Option<String> {
    let text: String = text
        .trim()
        .chars()
        .filter(|ch| {
            !ch.is_control() && !matches!(ch, '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}')
        })
        .take(limit)
        .collect();
    (!text.is_empty()).then_some(text)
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
    let sources = pages
        .into_iter()
        .filter(|page| page.pageid != 0 && seen.insert(page.pageid))
        .filter_map(|page| {
            Some(Source {
                title: bounded_text(page.title, 180)?,
                url: format!("https://{host}/?curid={}", page.pageid),
                excerpt: page.extract.and_then(|text| bounded_text(text, 260)),
                provider: "Wikipedia",
                published: None,
            })
        })
        .take(3)
        .collect();
    Ok(SearchResults {
        retrieved_at_ms,
        sources,
        failed_providers: Vec::new(),
    })
}

#[cfg(any(windows, test))]
fn crossref_path(query: &str) -> Result<String, &'static str> {
    append_query(
        "/works?rows=3&select=DOI,title,published,container-title&query.bibliographic=".into(),
        query,
    )
}

#[cfg(any(windows, test))]
fn decode_crossref(bytes: &[u8], retrieved_at_ms: u128) -> Result<SearchResults, &'static str> {
    #[derive(Deserialize)]
    struct Response {
        message: Page,
    }
    #[derive(Deserialize)]
    struct Page {
        items: Vec<Item>,
    }
    #[derive(Deserialize)]
    struct Item {
        #[serde(rename = "DOI")]
        doi: Option<String>,
        #[serde(default)]
        title: Vec<String>,
        #[serde(rename = "container-title", default)]
        journals: Vec<String>,
        published: Option<Date>,
    }
    #[derive(Deserialize)]
    struct Date {
        #[serde(rename = "date-parts")]
        parts: Vec<Vec<Option<u16>>>,
    }

    let payload: Response = serde_json::from_slice(bytes).map_err(|_| "search_unavailable")?;
    let mut seen = std::collections::HashSet::new();
    let sources = payload
        .message
        .items
        .into_iter()
        .filter_map(|item| {
            let doi = item.doi?;
            let (prefix, suffix) = doi.split_once('/')?;
            let registrant = prefix.strip_prefix("10.")?;
            if !(4..=9).contains(&registrant.len())
                || !registrant.bytes().all(|byte| byte.is_ascii_digit())
                || doi.len() > 180
                || suffix.is_empty()
                || !suffix
                    .bytes()
                    .all(|byte| byte.is_ascii_alphanumeric() || b"-._/()".contains(&byte))
                || suffix
                    .split('/')
                    .any(|segment| matches!(segment, "" | "." | ".."))
            {
                return None;
            }
            let title = item
                .title
                .into_iter()
                .find_map(|text| bounded_text(text, 180))?;
            if !seen.insert(doi.to_ascii_lowercase()) {
                return None;
            }
            let published = item.published.and_then(|date| {
                let [Some(year), tail @ ..] = date.parts.first()?.as_slice() else {
                    return None;
                };
                if !(1000..=9999).contains(year) {
                    return None;
                }
                Some(match tail {
                    [Some(month), Some(day)]
                        if (1..=12).contains(month) && (1..=31).contains(day) =>
                    {
                        format!("{year:04}-{month:02}-{day:02}")
                    }
                    [Some(month), ..] if (1..=12).contains(month) => {
                        format!("{year:04}-{month:02}")
                    }
                    _ => format!("{year:04}"),
                })
            });
            Some(Source {
                title,
                url: format!("https://doi.org/{doi}"),
                excerpt: item
                    .journals
                    .into_iter()
                    .find_map(|name| bounded_text(name, 200)),
                provider: "Crossref",
                published,
            })
        })
        .take(3)
        .collect();
    Ok(SearchResults {
        retrieved_at_ms,
        sources,
        failed_providers: Vec::new(),
    })
}

#[cfg(any(windows, test))]
fn rfc_number(input: &str) -> Result<&str, &'static str> {
    let number = input
        .trim()
        .strip_prefix("https://www.rfc-editor.org/rfc/rfc")
        .and_then(|path| path.strip_suffix(".txt"))
        .ok_or("search_invalid_url")?;
    if !(1..=5).contains(&number.len())
        || number.starts_with('0')
        || !number.bytes().all(|byte| byte.is_ascii_digit())
    {
        return Err("search_invalid_url");
    }
    Ok(number)
}

#[cfg(any(windows, test))]
fn decode_rfc(
    bytes: &[u8],
    number: &str,
    retrieved_at_ms: u128,
) -> Result<SearchResults, &'static str> {
    let text = String::from_utf8_lossy(bytes);
    let mut lines = text
        .trim_start_matches('\u{feff}')
        .lines()
        .take(96)
        .map(str::trim)
        .peekable();
    if !lines.by_ref().any(|line| {
        line.strip_prefix("Request for Comments:")
            .and_then(|tail| tail.split_whitespace().next())
            == Some(number)
    }) {
        return Err("search_unavailable");
    }
    let mut heading = None;
    while let Some(line) = lines.next() {
        if line == "Abstract" {
            let paragraph = lines
                .by_ref()
                .skip_while(|text| text.is_empty())
                .take_while(|text| !text.is_empty())
                .collect::<Vec<_>>()
                .join(" ");
            let excerpt = bounded_text(paragraph, 700).ok_or("search_unavailable")?;
            return Ok(SearchResults {
                retrieved_at_ms,
                sources: vec![Source {
                    title: heading.unwrap_or_else(|| format!("RFC {number}")),
                    excerpt: Some(excerpt),
                    url: format!("https://www.rfc-editor.org/rfc/rfc{number}.txt"),
                    provider: "RFC Editor",
                    published: None,
                }],
                failed_providers: Vec::new(),
            });
        }
        if !line.is_empty() {
            heading = bounded_text(line.to_string(), 180);
        }
    }
    Err("search_unavailable")
}

#[cfg(windows)]
pub(crate) fn search(
    query: &str,
    language: &str,
    provider: Provider,
    cancelled: impl Fn() -> bool,
) -> Result<SearchResults, &'static str> {
    if !matches!(provider, Provider::Compare) {
        return search_one(query, language, provider, &cancelled);
    }
    // The submit control discloses both destinations. A stopped request is never retried.
    let encyclopedia = search_one(query, language, Provider::Wikipedia, &cancelled);
    if cancelled() {
        return Err("search_stopped");
    }
    let publications = search_one(query, language, Provider::Crossref, &cancelled);
    if cancelled() {
        return Err("search_stopped");
    }
    merge_sources(encyclopedia, publications)
}

#[cfg(any(windows, test))]
fn merge_sources(
    encyclopedia: Result<SearchResults, &'static str>,
    publications: Result<SearchResults, &'static str>,
) -> Result<SearchResults, &'static str> {
    match (encyclopedia, publications) {
        (Ok(mut wiki), Ok(papers)) => {
            wiki.sources.extend(papers.sources);
            wiki.retrieved_at_ms = wiki.retrieved_at_ms.max(papers.retrieved_at_ms);
            Ok(wiki)
        }
        (Ok(mut wiki), Err(_)) => {
            wiki.failed_providers.push("Crossref");
            Ok(wiki)
        }
        (Err(_), Ok(mut papers)) => {
            papers.failed_providers.push("Wikipedia");
            Ok(papers)
        }
        (Err(first), Err(second)) => Err(if second == "search_rate_limited" {
            second
        } else {
            first
        }),
    }
}

#[cfg(windows)]
fn search_one(
    query: &str,
    language: &str,
    provider: Provider,
    cancelled: &impl Fn() -> bool,
) -> Result<SearchResults, &'static str> {
    use std::time::{SystemTime, UNIX_EPOCH};
    let (host, path, number) = match provider {
        Provider::Wikipedia => (host(language)?, endpoint(query)?, None),
        Provider::Crossref => ("api.crossref.org", crossref_path(query)?, None),
        Provider::RfcEditor => {
            let number = rfc_number(query)?;
            (
                "www.rfc-editor.org",
                format!("/rfc/rfc{number}.txt"),
                Some(number),
            )
        }
        Provider::Compare => unreachable!("comparison is handled by search"),
    };
    let bytes = fetch(host, &path, number.is_some(), cancelled)?;
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(|_| "search_unavailable")?
        .as_millis();
    match provider {
        Provider::Wikipedia => decode(&bytes, host, now),
        Provider::Crossref => decode_crossref(&bytes, now),
        Provider::RfcEditor => decode_rfc(&bytes, number.ok_or("search_invalid_url")?, now),
        Provider::Compare => unreachable!("comparison is handled by search"),
    }
}

#[cfg(windows)]
fn fetch(
    host: &'static str,
    path: &str,
    prefix_only: bool,
    cancelled: impl Fn() -> bool,
) -> Result<Vec<u8>, &'static str> {
    use std::{
        ffi::c_void,
        ptr,
        time::{Duration, Instant},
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
        if status == 429 {
            return Err("search_rate_limited");
        }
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
            let remaining_capacity = 32 * 1024 - bytes.len();
            if read as usize >= remaining_capacity && prefix_only {
                bytes.extend_from_slice(&chunk[..remaining_capacity]);
                break;
            }
            if read as usize > remaining_capacity {
                return Err("search_unavailable");
            }
            bytes.extend_from_slice(&chunk[..read as usize]);
        }
    }
    remaining()?;
    Ok(bytes)
}

#[cfg(not(windows))]
pub(crate) fn search(
    _: &str,
    _: &str,
    _: Provider,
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

    #[test]
    fn only_canonical_rfc_documents_are_accepted_and_the_body_must_match_the_id() {
        assert_eq!(
            rfc_number("https://www.rfc-editor.org/rfc/rfc9110.txt"),
            Ok("9110")
        );
        for input in [
            "http://www.rfc-editor.org/rfc/rfc9110.txt",
            "https://www.rfc-editor.org.evil.test/rfc/rfc9110.txt",
            "https://www.rfc-editor.org:443/rfc/rfc9110.txt",
            "https://www.rfc-editor.org/rfc/rfc9110.txt?x=1",
            "https://127.0.0.1/rfc/rfc9110.txt",
            "https://www.rfc-editor.org/rfc/rfc9110%2etxt",
        ] {
            assert!(rfc_number(input).is_err(), "{input}");
        }
        let rfc = b"\nRequest for Comments: 9110\n\n   HTTP Semantics\n\nAbstract\n\n This document defines HTTP semantics.\n\nStatus of This Memo\n";
        let data = decode_rfc(rfc, "9110", 51).unwrap();
        assert_eq!(data.sources[0].title, "HTTP Semantics");
        assert_eq!(
            data.sources[0].excerpt.as_deref(),
            Some("This document defines HTTP semantics.")
        );
        assert!(decode_rfc(rfc, "9111", 51).is_err());
    }

    #[test]
    fn crossref_citations_are_canonical_and_partial_sources_are_disclosed() {
        let response = br#"{"message":{"items":[
          {"DOI":"10.12345/Alpha","title":["Alpha"],"published":{"date-parts":[[2026,5,6]]},"container-title":["Fixture Journal"]},
          {"DOI":"10.12345/alpha","title":["Duplicate"]},
          {"DOI":"10.12345/../../bad","title":["Unsafe"]},
          {"DOI":"10.12345/beta","title":["Beta"],"published":{"date-parts":[[2025,null]]}}
        ]}}"#;
        let papers = decode_crossref(response, 91).unwrap();
        assert_eq!(papers.sources.len(), 2);
        assert_eq!(papers.sources[0].url, "https://doi.org/10.12345/Alpha");
        assert_eq!(papers.sources[0].published.as_deref(), Some("2026-05-06"));
        assert_eq!(papers.sources[1].published.as_deref(), Some("2025"));
        let partial = merge_sources(Err("search_unavailable"), Ok(papers)).unwrap();
        assert_eq!(partial.failed_providers, vec!["Wikipedia"]);
        assert_eq!(partial.sources.len(), 2);
    }
}
