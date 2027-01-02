use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

const MAX_DOCUMENT_BYTES: usize = 96 * 1024;
const MAX_DOCUMENTS: usize = 3;
const MAX_QUESTION_BYTES: usize = 512;
pub const MAX_PASSAGE_BYTES: usize = 480;
const PASSAGE_OVERLAP_BYTES: usize = 96;
const PASSAGES_PER_SOURCE: usize = 2;
const MAX_CSV_COLUMNS: usize = 128;
const MAX_CSV_ROWS: usize = 2048;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LocalDocument {
    pub name: String,
    pub text: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Passage {
    pub first_line: usize,
    pub last_line: usize,
    pub text: String,
    pub terms: BTreeSet<String>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LocalReading {
    pub name: String,
    pub passages: Vec<Passage>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub report_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<&'static str>,
}

#[derive(Serialize)]
pub struct DocumentDraft {
    pub question: String,
}

pub fn document_draft(goal: &str) -> Option<DocumentDraft> {
    if goal.len() > MAX_QUESTION_BYTES || goal.chars().any(char::is_control) {
        return None;
    }
    let prefixes = [
        "tim thong tin ve",
        "tim",
        "trich xuat",
        "doi chieu",
        "find",
        "extract",
        "compare",
    ];
    let scopes = [
        "trong cac tai lieu toi chon ",
        "trong tai lieu toi chon ",
        "trong cac tai lieu da chon ",
        "trong ba tai lieu toi chon ",
        "in the selected documents ",
        "in the documents i select ",
    ];
    let reports = [
        "roi tao bao cao word",
        "va tao bao cao word",
        "roi xuat word",
        "va tao mot bao cao word",
        "and prepare a word report",
        "then create a word report",
    ];
    let (_, start) = goal
        .match_indices(char::is_whitespace)
        .map(|(offset, separator)| (crate::normalize(&goal[..offset]), offset + separator.len()))
        .take(4)
        .filter(|(prefix, _)| prefixes.contains(&prefix.as_str()))
        .last()?;
    let body = goal[start..].trim();
    for (offset, _) in body.match_indices(char::is_whitespace) {
        let tail = crate::normalize(body[offset..].trim());
        if scopes.iter().any(|scope| {
            tail.strip_prefix(scope)
                .is_some_and(|rest| reports.contains(&rest))
        }) {
            let question = body[..offset].trim();
            query_terms(question).ok()?;
            return Some(DocumentDraft {
                question: question.to_owned(),
            });
        }
    }
    None
}

fn terms(value: &str) -> BTreeSet<String> {
    let folded = crate::normalize(value);
    folded
        .split(|ch: char| ch.is_whitespace() || ch == '|')
        .filter(|word| {
            word.len() >= 2
                && !matches!(
                    *word,
                    "what"
                        | "where"
                        | "when"
                        | "how"
                        | "which"
                        | "does"
                        | "is"
                        | "be"
                        | "of"
                        | "to"
                        | "at"
                        | "in"
                        | "on"
                        | "by"
                        | "it"
                        | "who"
                        | "this"
                        | "that"
                        | "many"
                        | "much"
                        | "used"
                        | "can"
                        | "could"
                        | "the"
                        | "and"
                        | "from"
                        | "with"
                        | "have"
                        | "tell"
                        | "find"
                        | "please"
                        | "compare"
                        | "about"
                        | "for"
                        | "are"
                        | "was"
                        | "bao"
                        | "nhieu"
                        | "nao"
                        | "gi"
                        | "trong"
                        | "cua"
                        | "cho"
                        | "voi"
                        | "hay"
                        | "tim"
                        | "thuoc"
                        | "cac"
                        | "mot"
                        | "nhung"
                        | "sanh"
                        | "nhu"
                        | "la"
                )
        })
        .map(str::to_owned)
        .collect()
}

pub fn query_terms(question: &str) -> Result<BTreeSet<String>, &'static str> {
    if question.len() > MAX_QUESTION_BYTES || question.chars().any(char::is_control) {
        return Err("knowledge_invalid_question");
    }
    let tokens = terms(question);
    if tokens.is_empty() {
        return Err("knowledge_invalid_question");
    }
    Ok(tokens)
}

pub fn passages(
    text: &str,
    query: &BTreeSet<String>,
    skip_lines: usize,
    cancelled: &impl Fn() -> bool,
) -> Result<Vec<Passage>, &'static str> {
    let mut candidates = Vec::new();
    let mut frequency = BTreeMap::<String, usize>::new();
    let mut passage_count = 0;
    let mut block = String::new();
    let mut first = 0;
    let mut last = 0;
    let mut collect = |block: &mut String, first_line, last_line| {
        if block.is_empty() {
            return;
        }
        let content = terms(block);
        let matched: BTreeSet<_> = query.intersection(&content).cloned().collect();
        passage_count += 1;
        for term in &matched {
            *frequency.entry(term.clone()).or_default() += 1;
        }
        // A lone common word in a multi-term question is too weak to cite.
        if matched.len() >= query.len().min(2) {
            candidates.push(Passage {
                first_line,
                last_line,
                text: std::mem::take(block),
                terms: matched,
            });
        }
        block.clear();
    };
    for (index, line) in text.lines().enumerate().skip(skip_lines) {
        if cancelled() {
            return Err("knowledge_stopped");
        }
        let line_number = index + 1;
        let line = line.trim();
        if line.is_empty() {
            collect(&mut block, first, last);
            continue;
        }
        if block.len() + line.len() + 1 > MAX_PASSAGE_BYTES {
            collect(&mut block, first, last);
        }
        for chunk in line_chunks(line) {
            if cancelled() {
                return Err("knowledge_stopped");
            }
            if block.len() + chunk.len() + 1 > MAX_PASSAGE_BYTES {
                collect(&mut block, first, last);
            }
            if block.is_empty() {
                first = line_number;
            } else {
                block.push('\n');
            }
            block.push_str(chunk);
            last = line_number;
        }
    }
    collect(&mut block, first, last);
    let weights: BTreeMap<_, _> = frequency
        .iter()
        .map(|(term, count)| {
            // Weight exact matches by inverse passage frequency within this source.
            let weight = 1.0 + 0.5 * ((passage_count as f64 + 1.0) / (*count as f64 + 1.0)).ln();
            (term, weight)
        })
        .collect();
    let mut ranked: Vec<_> = candidates
        .into_iter()
        .map(|passage| {
            let score: f64 = passage.terms.iter().map(|term| weights[term]).sum();
            (score, passage)
        })
        .collect();
    ranked.sort_by(|(left, a), (right, b)| {
        right.total_cmp(left).then(a.first_line.cmp(&b.first_line))
    });
    let mut best: Vec<Passage> = Vec::new();
    let mut repeat = None;
    for (_, passage) in ranked {
        if best.iter().any(|kept| kept.text == passage.text) {
            continue;
        }
        if best.iter().any(|kept| {
            kept.first_line == passage.first_line
                && kept.last_line == passage.last_line
                && passage.terms.is_subset(&kept.terms)
        }) {
            // Overlapping chunks may repeat evidence from one source line.
            // Keep the strongest repeat as a fallback if no other passage qualifies.
            repeat.get_or_insert(passage);
            continue;
        }
        best.push(passage);
        if best.len() == PASSAGES_PER_SOURCE {
            break;
        }
    }
    if best.len() < PASSAGES_PER_SOURCE
        && let Some(passage) = repeat
    {
        best.push(passage);
    }
    Ok(best)
}

fn line_chunks(mut line: &str) -> impl Iterator<Item = &str> {
    std::iter::from_fn(move || {
        if line.is_empty() {
            return None;
        }
        let mut end = line.len().min(MAX_PASSAGE_BYTES);
        while !line.is_char_boundary(end) {
            end -= 1;
        }
        if end < line.len()
            && let Some(space) = line[..end].rfind(char::is_whitespace)
            && space > 0
        {
            end = space;
        }
        let head = &line[..end];
        // Keep complete words near a split. Unbroken text still advances by a full chunk.
        let next = if end < line.len() {
            head.char_indices()
                .find(|(offset, ch)| {
                    *offset >= end.saturating_sub(PASSAGE_OVERLAP_BYTES)
                        && *offset > 0
                        && ch.is_whitespace()
                })
                .map_or(end, |(offset, _)| offset)
        } else {
            end
        };
        line = line[next..].trim_start();
        Some(head)
    })
}

fn csv_passages(
    text: &str,
    query: &BTreeSet<String>,
    cancelled: &impl Fn() -> bool,
) -> Result<Vec<Passage>, &'static str> {
    let text = text.replace("\r\n", "\n").replace('\r', "\n");
    let mut reader = csv::Reader::from_reader(text.as_bytes());
    let headers = reader.headers().map_err(|_| "knowledge_invalid_csv")?;
    if headers.is_empty()
        || headers.len() > MAX_CSV_COLUMNS
        || headers.iter().any(|header| header.trim().is_empty())
    {
        return Err("knowledge_invalid_csv");
    }
    let header_terms: BTreeSet<_> = headers.iter().flat_map(terms).collect();
    let row_query: BTreeSet<_> = query.difference(&header_terms).cloned().collect();
    let mut record = csv::StringRecord::new();
    let mut passages_by_row = Vec::new();
    let mut rows = 0;
    loop {
        if cancelled() {
            return Err("knowledge_stopped");
        }
        if !reader
            .read_record(&mut record)
            .map_err(|_| "knowledge_invalid_csv")?
        {
            break;
        }
        rows += 1;
        if rows > MAX_CSV_ROWS {
            return Err("knowledge_invalid_csv");
        }
        if row_query.is_empty() {
            continue;
        }
        let position = record.position().ok_or("knowledge_invalid_csv")?;
        let origin = position.line() as usize - 1;
        let first = position.byte() as usize;
        let last = reader.position().byte() as usize;
        let raw = text.get(first..last).ok_or("knowledge_invalid_csv")?;
        for mut passage in passages(raw.trim_end_matches('\n'), &row_query, 0, cancelled)? {
            passage.first_line += origin;
            passage.last_line += origin;
            passages_by_row.push(passage);
        }
    }
    passages_by_row.sort_by(|left, right| {
        right
            .terms
            .intersection(&row_query)
            .count()
            .cmp(&left.terms.intersection(&row_query).count())
            .then(left.first_line.cmp(&right.first_line))
    });
    passages_by_row.truncate(PASSAGES_PER_SOURCE);
    Ok(passages_by_row)
}

fn valid_name(name: &str) -> bool {
    !name.trim().is_empty()
        && name.len() <= 255
        && !name.contains(['/', '\\', ':'])
        && !name.chars().any(unsafe_text)
        && matches!(
            name.to_ascii_lowercase().rsplit_once('.'),
            Some((_, "txt" | "md" | "csv"))
        )
}

fn valid_text(text: &str) -> bool {
    !text.trim().is_empty()
        && text.len() <= MAX_DOCUMENT_BYTES
        && !text
            .chars()
            .any(|ch| unsafe_text(ch) && !matches!(ch, '\n' | '\r' | '\t'))
}

fn inspect_source(
    doc: &LocalDocument,
    query: &BTreeSet<String>,
    cancelled: &impl Fn() -> bool,
) -> Result<LocalReading, &'static str> {
    let text = doc.text.trim_start_matches('\u{feff}');
    let passages = if doc.name.to_ascii_lowercase().ends_with(".csv") {
        csv_passages(text, query, cancelled)?
    } else {
        passages(text, query, 0, cancelled)?
    };
    Ok(LocalReading {
        name: doc.name.clone(),
        passages,
        report_id: None,
        error: None,
    })
}

pub fn inspect_local(
    documents: Vec<LocalDocument>,
    question: &str,
    cancelled: impl Fn() -> bool,
) -> Result<Vec<LocalReading>, &'static str> {
    let query = query_terms(question)?;
    if documents.is_empty()
        || documents.len() > MAX_DOCUMENTS
        || documents
            .iter()
            .any(|doc| !valid_name(&doc.name) || !valid_text(&doc.text))
    {
        return Err("knowledge_invalid_document");
    }
    documents
        .iter()
        .map(|doc| inspect_source(doc, &query, &cancelled))
        .collect()
}

pub fn inspect_document_goal(
    documents: Vec<LocalDocument>,
    question: &str,
    cancelled: impl Fn() -> bool,
) -> Result<Vec<LocalReading>, &'static str> {
    use crate::plan::{self, Decision};

    let query = query_terms(question)?;
    if documents.is_empty()
        || documents.len() > MAX_DOCUMENTS
        || documents
            .iter()
            .any(|doc| !valid_name(&doc.name) || doc.text.len() > MAX_DOCUMENT_BYTES)
    {
        return Err("knowledge_invalid_document");
    }
    let required = (1u8 << documents.len()) - 1;
    let mut attempted = 0;
    let mut receipts = Vec::with_capacity(documents.len());
    loop {
        if cancelled() {
            return Err("knowledge_stopped");
        }
        let step = plan::next(
            attempted,
            |state| state == required,
            |state, offers| {
                for index in 0..documents.len() {
                    let bit = 1u8 << index;
                    if state & bit == 0 {
                        offers.push((index, state | bit));
                    }
                }
            },
        );
        let index = match step {
            Decision::Complete => return Ok(receipts),
            Decision::Next(index) => index,
            _ => return Err("knowledge_invalid_document"),
        };
        let doc = &documents[index];
        let reading = if valid_text(&doc.text) {
            inspect_source(doc, &query, &cancelled)
        } else {
            Err("knowledge_unreadable_source")
        };
        receipts.push(match reading {
            Ok(reading) => reading,
            Err("knowledge_stopped") => return Err("knowledge_stopped"),
            Err(reason) => LocalReading {
                name: doc.name.clone(),
                passages: Vec::new(),
                report_id: None,
                error: Some(reason),
            },
        });
        attempted |= 1u8 << index;
    }
}

fn unsafe_text(ch: char) -> bool {
    ch.is_control() || matches!(ch, '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}')
}

pub fn prepare_report(
    reading: &[LocalReading],
    question: &str,
    language: crate::Language,
) -> Option<String> {
    use std::fmt::Write;
    if !reading.iter().any(|source| !source.passages.is_empty()) {
        return None;
    }
    let title = language.text("Kết quả đọc tài liệu", "Document findings");
    let mut report = format!("# {title}\n\n");
    crate::literal(&mut report, question);
    for (index, source) in reading.iter().enumerate() {
        let heading = language.text("Nguồn", "Source");
        writeln!(report, "\n## {heading} {}\n", index + 1).ok()?;
        crate::literal(&mut report, &source.name);
        if source.error.is_some() {
            let status = language.text(
                "Không đọc được nguồn này.",
                "This source could not be read.",
            );
            writeln!(report, "\n{status}").ok()?;
            continue;
        }
        if source.passages.is_empty() {
            let status = language.text("Không có đoạn khớp.", "No matching passages.");
            writeln!(report, "\n{status}").ok()?;
        }
        for passage in &source.passages {
            let lines = language.text("Dòng", "Lines");
            writeln!(
                report,
                "\n{lines} {}–{}",
                passage.first_line, passage.last_line
            )
            .ok()?;
            crate::literal(&mut report, &passage.text);
        }
    }
    Some(report)
}
