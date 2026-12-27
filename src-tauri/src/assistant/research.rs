use super::knowledge::Passage;
use serde::{Deserialize, Serialize};

#[cfg(any(windows, test))]
pub(super) mod public_task;

#[derive(Serialize)]
pub(crate) struct RfcDraft {
    urls: [String; 2],
    question: String,
}

#[cfg(any(windows, test))]
pub(super) fn rfc_draft(query: &str) -> Option<RfcDraft> {
    if query.len() > super::MAX_QUERY_BYTES
        || query.contains(['"', '“', '”', '`', '\'', '|', '<', '>', '\n', '\r'])
    {
        return None;
    }
    let (targets, question) = [":", " về ", " ve ", " about ", " regarding "]
        .iter()
        .find_map(|separator| query.split_once(separator))
        .unwrap_or((query, ""));
    let normalized = super::normalize(targets);
    let clause = super::conversational_clause(&normalized);
    let target_list = ["compare ", "so sanh ", "doi chieu "]
        .iter()
        .find_map(|intent| clause.strip_prefix(intent))?;
    let mut urls = Vec::with_capacity(2);
    let mut has_rfc = false;
    for word in target_list.split_whitespace() {
        if matches!(
            word,
            "and" | "with" | "va" | "voi" | "hai" | "tai" | "lieu" | "two" | "documents"
        ) {
            continue;
        }
        let number = if let Some(suffix) = word.strip_prefix("rfc") {
            has_rfc = true;
            if suffix.is_empty() {
                continue;
            }
            suffix
        } else {
            word
        };
        let url = format!("https://www.rfc-editor.org/rfc/rfc{number}.txt");
        if urls.len() == 2 || rfc_number(&url).is_err() || urls.contains(&url) {
            return None;
        }
        urls.push(url);
    }
    if !has_rfc {
        return None;
    }
    let question = question.trim();
    if !question.is_empty() && super::knowledge::query_terms(question).is_err() {
        return None;
    }
    Some(RfcDraft {
        urls: urls.try_into().ok()?,
        question: question.to_owned(),
    })
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct DocumentComparison {
    pub report_id: Option<String>,
    pub sources: Vec<DocumentReading>,
    pub shared_terms: Vec<String>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct DocumentReading {
    url: String,
    title: Option<String>,
    published: Option<String>,
    retrieved_at_ms: Option<u128>,
    error: Option<&'static str>,
    passages: Vec<Passage>,
}

#[cfg(windows)]
impl DocumentComparison {
    pub fn has_evidence(&self) -> bool {
        self.sources
            .iter()
            .any(|source| !source.passages.is_empty())
    }

    pub fn markdown(&self, question: &str) -> String {
        use std::fmt::Write;
        let mut out = String::from("# Milan — RFC comparison\n\n## Research question\n\n");
        literal(&mut out, question);
        if !self.shared_terms.is_empty() {
            out.push_str("\n## Terms found in excerpts from both documents\n\n");
            literal(&mut out, &self.shared_terms.join(", "));
        }
        for (index, source) in self.sources.iter().enumerate() {
            let id = index + 1;
            let _ = writeln!(out, "\n## Source [{id}]\n");
            literal(&mut out, &source.url);
            if let Some(title) = &source.title {
                literal(&mut out, title);
            }
            if let Some(published) = &source.published {
                let _ = writeln!(out, "\nPublished {published}.\n");
            }
            if let Some(timestamp) = source.retrieved_at_ms {
                let _ = writeln!(out, "\nRetrieved at Unix time {timestamp} ms.\n");
            }
            if source.error.is_some() {
                out.push_str("\nThis source could not be read.\n");
            } else if source.passages.is_empty() {
                out.push_str("\nNo matching passage was found in the document body.\n");
            }
            for passage in &source.passages {
                let _ = writeln!(
                    out,
                    "\n[{id}] Lines {}–{}\n",
                    passage.first_line, passage.last_line
                );
                literal(&mut out, &passage.text);
            }
        }
        out.push_str("\nExcerpts are selected by word overlap. Check the surrounding sections before generalizing.\n");
        out
    }
}

#[cfg(windows)]
pub(super) fn literal(out: &mut String, text: &str) {
    for line in text.lines() {
        out.push_str("    ");
        out.extend(line.chars().filter(|ch| {
            !ch.is_control() && !matches!(ch, '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}')
        }));
        out.push('\n');
    }
}

#[cfg(windows)]
pub(crate) fn compare_documents(
    urls: [&str; 2],
    question: &str,
    cancelled: impl Fn() -> bool,
) -> Result<DocumentComparison, &'static str> {
    use std::{
        collections::BTreeSet,
        time::{SystemTime, UNIX_EPOCH},
    };
    let query = super::knowledge::query_terms(question)?;
    // Validate both targets before sending either request.
    let numbers = [rfc_number(urls[0])?, rfc_number(urls[1])?];
    if numbers[0] == numbers[1] {
        return Err("search_duplicate_document");
    }
    let mut sources = Vec::with_capacity(2);
    for number in numbers {
        let path = format!("/rfc/rfc{number}.txt");
        let url = format!("https://www.rfc-editor.org{path}");
        let read = || -> Result<DocumentReading, &'static str> {
            let bytes = fetch(
                "www.rfc-editor.org",
                &path,
                ResponseBody::RfcDocument,
                None,
                &cancelled,
            )?;
            let at = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map_err(|_| "search_unavailable")?
                .as_millis();
            let abstract_result = decode_rfc(&bytes, number, at)?;
            let text = std::str::from_utf8(&bytes).map_err(|_| "search_invalid_content")?;
            // Start with the numbered body to avoid duplicate headings in the contents listing.
            let start = text
                .lines()
                .position(|line| line.starts_with("1. "))
                .unwrap_or(0);
            Ok(DocumentReading {
                url: url.clone(),
                title: abstract_result
                    .sources
                    .into_iter()
                    .next()
                    .map(|source| source.title),
                published: rfc_publication(text),
                retrieved_at_ms: Some(at),
                error: None,
                passages: super::knowledge::passages(text, &query, start, &cancelled)?,
            })
        };
        let document = read();
        if cancelled() {
            return Err("search_stopped");
        }
        sources.push(document.unwrap_or_else(|error| DocumentReading {
            url,
            title: None,
            published: None,
            retrieved_at_ms: None,
            error: Some(error),
            passages: Vec::new(),
        }));
    }
    let collected_terms = |reading: &DocumentReading| {
        reading
            .passages
            .iter()
            .flat_map(|passage| passage.terms.iter().cloned())
            .collect::<BTreeSet<String>>()
    };
    let shared_terms = collected_terms(&sources[0])
        .intersection(&collected_terms(&sources[1]))
        .cloned()
        .collect();
    Ok(DocumentComparison {
        report_id: None,
        sources,
        shared_terms,
    })
}

#[cfg(any(windows, test))]
fn rfc_publication(text: &str) -> Option<String> {
    const MONTHS: [&str; 12] = [
        "January",
        "February",
        "March",
        "April",
        "May",
        "June",
        "July",
        "August",
        "September",
        "October",
        "November",
        "December",
    ];
    text.lines()
        .take(16)
        .take_while(|line| line.trim() != "Abstract")
        .find_map(|line| {
            let mut words = line.split_whitespace().rev();
            let year = words.next()?;
            let month = words.next()?;
            let month = MONTHS.iter().position(|name| *name == month)? + 1;
            let year = year
                .parse::<u16>()
                .ok()
                .filter(|year| (1969..=9999).contains(year))?;
            Some(format!("{year:04}-{month:02}"))
        })
}

#[cfg(not(windows))]
pub(crate) fn compare_documents(
    _: [&str; 2],
    _: &str,
    _: impl Fn() -> bool,
) -> Result<DocumentComparison, &'static str> {
    Err("search_unsupported")
}

#[derive(Clone, Copy, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) enum Provider {
    #[default]
    Wikipedia,
    Crossref,
    RfcEditor,
    Compare,
    Brave,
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
fn valid_doi(doi: &str) -> bool {
    let Some((prefix, suffix)) = doi.split_once('/') else {
        return false;
    };
    let Some(registrant) = prefix.strip_prefix("10.") else {
        return false;
    };
    (4..=9).contains(&registrant.len())
        && registrant.bytes().all(|byte| byte.is_ascii_digit())
        && doi.len() <= 180
        && !suffix.is_empty()
        && suffix
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || b"-._/()".contains(&byte))
        && !suffix
            .split('/')
            .any(|segment| matches!(segment, "" | "." | ".."))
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
fn brave_path(query: &str, language: &str) -> Result<String, &'static str> {
    host(language)?;
    append_query(
        format!(
            "/res/v1/web/search?count=5&result_filter=web&text_decorations=false&search_lang={language}&q="
        ),
        query,
    )
}

#[cfg(any(windows, test))]
fn decode_brave(bytes: &[u8], retrieved_at_ms: u128) -> Result<SearchResults, &'static str> {
    #[derive(Deserialize)]
    struct Envelope {
        web: Option<Results>,
        error: Option<serde_json::Value>,
    }
    #[derive(Deserialize)]
    struct Results {
        results: Vec<Entry>,
    }
    #[derive(Deserialize)]
    struct Entry {
        url: String,
        title: String,
        description: Option<String>,
    }
    let payload: Envelope = serde_json::from_slice(bytes).map_err(|_| "search_unavailable")?;
    if payload.error.is_some() {
        return Err("search_unavailable");
    }
    let mut seen = std::collections::HashSet::new();
    let sources = payload
        .web
        .into_iter()
        .flat_map(|web| web.results)
        .filter_map(|entry| {
            // These are citations only. The collector never follows a result URL.
            let mut url = tauri::Url::parse(&entry.url).ok()?;
            let domain = url.domain()?;
            if url.scheme() != "https"
                || url.port().is_some()
                || !url.username().is_empty()
                || url.password().is_some()
                || !domain.contains('.')
                || url.as_str().len() > 512
                || domain.ends_with(".local")
            {
                return None;
            }
            url.set_fragment(None);
            let url: String = url.into();
            if !seen.insert(url.clone()) {
                return None;
            }
            Some(Source {
                title: bounded_text(entry.title, 180)?,
                url,
                excerpt: entry.description.and_then(|text| bounded_text(text, 280)),
                provider: "Brave Search",
                published: None,
            })
        })
        .take(5)
        .collect();
    Ok(SearchResults {
        retrieved_at_ms,
        sources,
        failed_providers: Vec::new(),
    })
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
            if !valid_doi(&doi) {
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
                    published: rfc_publication(&text),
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
    let mut token = None;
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
        Provider::Brave => {
            let path = brave_path(query, language)?;
            token = Some(
                std::env::var("MILAN_BRAVE_SEARCH_TOKEN")
                    .ok()
                    .filter(|token| {
                        (16..=256).contains(&token.len())
                            && token
                                .bytes()
                                .all(|byte| byte.is_ascii_alphanumeric() || b"-_.".contains(&byte))
                    })
                    .ok_or("search_provider_not_configured")?,
            );
            ("api.search.brave.com", path, None)
        }
        Provider::Compare => unreachable!("comparison is handled by search"),
    };
    let bytes = fetch(
        host,
        &path,
        if number.is_some() {
            ResponseBody::RfcPrefix
        } else {
            ResponseBody::Json
        },
        token.as_deref(),
        cancelled,
    )?;
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(|_| "search_unavailable")?
        .as_millis();
    match provider {
        Provider::Wikipedia => decode(&bytes, host, now),
        Provider::Crossref => decode_crossref(&bytes, now),
        Provider::RfcEditor => decode_rfc(&bytes, number.ok_or("search_invalid_url")?, now),
        Provider::Brave => decode_brave(&bytes, now),
        Provider::Compare => unreachable!("comparison is handled by search"),
    }
}

#[cfg(windows)]
#[derive(Clone, Copy)]
enum ResponseBody {
    Json,
    RfcPrefix,
    RfcDocument,
}

#[cfg(windows)]
fn fetch(
    host: &'static str,
    path: &str,
    body: ResponseBody,
    token: Option<&str>,
    cancelled: impl Fn() -> bool,
) -> Result<Vec<u8>, &'static str> {
    use std::{
        ffi::c_void,
        ptr,
        time::{Duration, Instant},
    };
    use windows::{
        Win32::Networking::WinHttp::*,
        core::{HRESULT, PCWSTR, w},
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
    let headers = token.map(|token| {
        format!("Accept: application/json\r\nX-Subscription-Token: {token}\r\n")
            .encode_utf16()
            .collect::<Vec<u16>>()
    });
    let deadline = Instant::now() + Duration::from_secs(10);
    let remaining = |limit| {
        if cancelled() {
            return Err("search_stopped");
        }
        let left = deadline
            .saturating_duration_since(Instant::now())
            .as_millis();
        if left == 0 {
            return Err("search_timeout");
        }
        Ok(left.min(limit) as i32)
    };
    let fail = |error: windows::core::Error| {
        if cancelled() {
            "search_stopped"
        } else if error.code() == HRESULT::from_win32(ERROR_WINHTTP_TIMEOUT) {
            "search_timeout"
        } else {
            "search_unavailable"
        }
    };
    let mut bytes = Vec::new();
    let capacity = match body {
        ResponseBody::Json | ResponseBody::RfcPrefix => 32 * 1024,
        ResponseBody::RfcDocument => 768 * 1024,
    };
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
        WinHttpSetTimeouts(session.raw(), 2000, 2000, 2000, remaining(3000)?).map_err(fail)?;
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
        remaining(3000)?;
        WinHttpSendRequest(request.raw(), headers.as_deref(), None, 0, 0, 0).map_err(fail)?;
        // Crossref can have a slower first byte. Header wait remains bounded
        // by the original request deadline; body reads keep the shorter cap.
        let header_limit = if host == "api.crossref.org" {
            6500
        } else {
            3000
        };
        WinHttpSetTimeouts(request.raw(), 2000, 2000, 2000, remaining(header_limit)?)
            .map_err(fail)?;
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
        if token.is_some() && matches!(status, 401 | 403) {
            return Err("search_provider_rejected");
        }
        if status != 200 {
            return Err("search_unavailable");
        }
        if matches!(body, ResponseBody::RfcDocument) {
            let mut content_type = [0u16; 128];
            let mut size = std::mem::size_of_val(&content_type) as u32;
            WinHttpQueryHeaders(
                request.raw(),
                WINHTTP_QUERY_CONTENT_TYPE,
                PCWSTR::null(),
                Some(content_type.as_mut_ptr().cast()),
                &mut size,
                ptr::null_mut(),
            )
            .map_err(|_| "search_invalid_content")?;
            let header = String::from_utf16_lossy(
                &content_type[..content_type
                    .iter()
                    .position(|&value| value == 0)
                    .unwrap_or(content_type.len())],
            );
            if !header
                .split(';')
                .next()
                .is_some_and(|mime| mime.trim().eq_ignore_ascii_case("text/plain"))
            {
                return Err("search_invalid_content");
            }
        }
        let mut chunk = [0; 4096];
        loop {
            WinHttpSetTimeouts(request.raw(), 2000, 2000, 2000, remaining(3000)?).map_err(fail)?;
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
            let remaining_capacity = capacity - bytes.len();
            if read as usize >= remaining_capacity && matches!(body, ResponseBody::RfcPrefix) {
                bytes.extend_from_slice(&chunk[..remaining_capacity]);
                break;
            }
            if read as usize > remaining_capacity {
                return Err("search_response_too_large");
            }
            bytes.extend_from_slice(&chunk[..read as usize]);
        }
    }
    remaining(3000)?;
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
    fn drafts_unique_canonical_rfc_sources_with_the_original_topic() {
        let first = "https://www.rfc-editor.org/rfc/rfc7234.txt";
        let second = "https://www.rfc-editor.org/rfc/rfc9111.txt";
        for query in [
            "Đối chiếu RFC 7234 và RFC9111 về Cache-Control max-age",
            "Compare two RFC documents RFC7234 and RFC 9111: Cache-Control max-age",
        ] {
            let draft = rfc_draft(query).expect("local RFC draft");
            assert_eq!(draft.urls, [first, second]);
            assert_eq!(draft.question, "Cache-Control max-age");
        }
        for query in [
            "Compare RFC 7234 and RFC 7234",
            "Compare RFC 7234 and https://example.invalid/rfc/rfc9111.txt",
            "Compare RFC 7234 and RFC 09111",
            "Compare RFC 7234 and RFC 9111 and RFC 7231",
            r#"Explain "compare RFC 7234 and RFC 9111""#,
            "Do not compare RFC 7234 and RFC 9111",
            "Compare RFC 7234 and RFC 9111 and open Settings",
        ] {
            assert!(rfc_draft(query).is_none(), "{query}");
        }
    }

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
    fn general_provider_returns_limited_citations_without_following_result_targets() {
        let request = brave_path("Bộ nhớ & caching", "vi").unwrap();
        assert!(request.starts_with("/res/v1/web/search?count=5&result_filter=web"));
        assert!(request.ends_with("B%E1%BB%99%20nh%E1%BB%9B%20%26%20caching"));
        assert!(brave_path("data", "untrusted").is_err());
        let results = decode_brave(br#"{"web":{"results":[
          {"url":"https://www.rfc-editor.org/rfc/rfc9111#s","title":"HTTP caching","description":"Public technical description"},
          {"url":"https://www.rfc-editor.org/rfc/rfc9111","title":"Duplicate"},
          {"url":"https://127.0.0.1/private","title":"Private"},
          {"url":"http://example.net/plain","title":"Cleartext"},
          {"url":"https://user@example.net/page","title":"Credentials"}
        ]}}"#, 5).unwrap();
        assert_eq!(results.sources.len(), 1);
        assert_eq!(
            results.sources[0].url,
            "https://www.rfc-editor.org/rfc/rfc9111"
        );
        assert_eq!(results.sources[0].provider, "Brave Search");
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
