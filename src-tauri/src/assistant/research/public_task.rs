//! Network adapter for public research grants. A result is reached through an
//! API using a validated record ID. Search snippets and outbound links cannot
//! become network destinations or verified evidence by themselves.
use serde::{Deserialize, Serialize};

use super::{bounded_text, endpoint, host, valid_doi};

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) enum Origin {
    Wikipedia,
    Crossref,
}

#[derive(Clone, Debug, Eq, PartialEq)]
enum Record {
    Page(u64),
    Doi(String),
}

#[derive(Clone, Debug)]
pub(in crate::assistant) struct Candidate {
    pub title: String,
    record: Record,
}

impl Candidate {
    #[cfg(all(windows, test))]
    pub(crate) fn fixture_publication(id: u32) -> Self {
        Self {
            title: format!("Publication {id} · untrusted example text"),
            record: Record::Doi(format!("10.1234/example.{id}")),
        }
    }

    pub fn origin(&self) -> Origin {
        match self.record {
            Record::Page(_) => Origin::Wikipedia,
            Record::Doi(_) => Origin::Crossref,
        }
    }

    pub fn same_record(&self, other: &Self) -> bool {
        match (&self.record, &other.record) {
            (Record::Doi(left), Record::Doi(right)) => left.eq_ignore_ascii_case(right),
            (left, right) => left == right,
        }
    }
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Evidence {
    pub origin: Origin,
    pub title: String,
    pub url: String,
    pub text: String,
    pub retrieved_at_ms: u128,
}

pub(in crate::assistant) fn validate(query: &str, language: &str) -> Result<(), &'static str> {
    host(language)?;
    endpoint(query)?;
    Ok(())
}

#[cfg(windows)]
pub(in crate::assistant) fn find(
    origin: Origin,
    query: &str,
    language: &str,
    cancelled: impl Fn() -> bool,
) -> Result<Vec<Candidate>, &'static str> {
    let results = super::search_one(
        query,
        language,
        match origin {
            Origin::Wikipedia => super::Provider::Wikipedia,
            Origin::Crossref => super::Provider::Crossref,
        },
        &cancelled,
    )?;
    let wiki = host(language)?;
    Ok(results
        .sources
        .into_iter()
        .filter_map(|source| {
            let record = match origin {
                Origin::Wikipedia => {
                    let id = source
                        .url
                        .strip_prefix(&format!("https://{wiki}/?curid="))?;
                    let id: u64 = id.parse().ok()?;
                    if id == 0 {
                        return None;
                    }
                    Record::Page(id)
                }
                Origin::Crossref => {
                    let doi = source.url.strip_prefix("https://doi.org/")?;
                    if !valid_doi(doi) {
                        return None;
                    }
                    Record::Doi(doi.to_owned())
                }
            };
            Some(Candidate {
                title: source.title,
                record,
            })
        })
        .collect())
}

fn endpoint_for(record: &Record, language: &str) -> Result<(&'static str, String), &'static str> {
    match record {
        Record::Page(id) if *id != 0 => Ok((
            host(language)?,
            format!(
                "/w/api.php?action=query&format=json&formatversion=2&prop=info%7Cextracts&exintro=1&explaintext=1&exchars=900&pageids={id}"
            ),
        )),
        Record::Doi(doi) if valid_doi(doi) => Ok(("api.crossref.org", format!("/works/{doi}"))),
        _ => Err("search_invalid_url"),
    }
}

#[cfg(windows)]
pub(in crate::assistant) fn read(
    candidate: &Candidate,
    language: &str,
    cancelled: impl Fn() -> bool,
) -> Result<Evidence, &'static str> {
    let (host, path) = endpoint_for(&candidate.record, language)?;
    let bytes = super::fetch(host, &path, super::ResponseBody::Json, None, cancelled)?;
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_err(|_| "search_unavailable")?
        .as_millis();
    verify(&candidate.record, host, &bytes, now).ok_or("research_source_unverified")
}

fn verify(record: &Record, host: &str, bytes: &[u8], now: u128) -> Option<Evidence> {
    #[derive(Deserialize)]
    struct Wiki {
        query: Pages,
    }
    #[derive(Deserialize)]
    struct Pages {
        pages: Vec<Page>,
    }
    #[derive(Deserialize)]
    struct Page {
        pageid: u64,
        lastrevid: u64,
        title: String,
        extract: String,
    }
    #[derive(Deserialize)]
    struct Crossref {
        message: Work,
    }
    #[derive(Deserialize)]
    struct Work {
        #[serde(rename = "DOI")]
        doi: String,
        title: Vec<String>,
        publisher: Option<String>,
        #[serde(rename = "container-title", default)]
        journals: Vec<String>,
    }
    let (origin, title, url, text) = match record {
        Record::Page(id) => {
            let mut doc: Wiki = serde_json::from_slice(bytes).ok()?;
            if doc.query.pages.len() != 1 {
                return None;
            }
            let page = doc.query.pages.pop()?;
            if page.pageid != *id || page.lastrevid == 0 {
                return None;
            }
            (
                Origin::Wikipedia,
                bounded_text(page.title, 180)?,
                format!("https://{host}/?oldid={}", page.lastrevid),
                bounded_text(page.extract, 950)?,
            )
        }
        Record::Doi(doi) => {
            let doc: Crossref = serde_json::from_slice(bytes).ok()?;
            let work = doc.message;
            if !work.doi.eq_ignore_ascii_case(doi) {
                return None;
            }
            let title = work
                .title
                .into_iter()
                .find_map(|value| bounded_text(value, 180))?;
            let description = work
                .journals
                .into_iter()
                .chain(work.publisher)
                .find_map(|value| bounded_text(value, 180))?;
            (
                Origin::Crossref,
                title,
                format!("https://doi.org/{doi}"),
                description,
            )
        }
    };
    Some(Evidence {
        origin,
        title,
        url,
        text,
        retrieved_at_ms: now,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn opened_article_binds_verified_record_to_a_stable_revision() {
        let bytes = br#"{"query":{"pages":[{"pageid":42,"lastrevid":200,"title":"Example","extract":"Untrusted content"}]}}"#;
        assert!(verify(&Record::Page(41), "en.wikipedia.org", bytes, 1).is_none());
        let paper = verify(&Record::Page(42), "en.wikipedia.org", bytes, 1).unwrap();
        assert_eq!(paper.url, "https://en.wikipedia.org/?oldid=200");
        assert_eq!(paper.text, "Untrusted content");
        assert!(endpoint_for(&Record::Page(42), "example.net").is_err());
    }

    #[test]
    fn doi_resolution_keeps_the_requested_identity_and_origin() {
        let record = Record::Doi("10.1234/Some.Work".to_owned());
        assert_eq!(
            endpoint_for(&record, "en").unwrap(),
            ("api.crossref.org", "/works/10.1234/Some.Work".to_owned())
        );
        assert!(endpoint_for(&Record::Doi("10.1234/../private".into()), "en").is_err());
        let bytes = br#"{"message":{"DOI":"10.1234/some.work","title":["Example work"],"publisher":"Example publisher"}}"#;
        assert!(
            verify(
                &Record::Doi("10.1234/other".into()),
                "api.crossref.org",
                bytes,
                1
            )
            .is_none()
        );
        assert_eq!(
            verify(&record, "api.crossref.org", bytes, 1).unwrap().title,
            "Example work"
        );
    }
}
