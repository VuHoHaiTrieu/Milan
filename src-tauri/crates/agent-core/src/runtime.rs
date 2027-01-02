//! Executes data-only goals against caller-supplied content. Each search step
//! is committed only after the skill returns an observation or verified output.
use std::{
    fmt::Write as _,
    io::{Cursor, Read},
    time::{Duration, Instant},
};

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::{
    Language,
    knowledge::{self, LocalDocument, LocalReading},
    literal, office,
    plan::{self, Decision},
    workbook::{self, Outcome, Preview, Source},
};

const BUDGET: Duration = Duration::from_secs(8);
const DOCUMENTS: u8 = 1;
const WORKBOOKS: u8 = 2;
const WORD: u8 = 4;

#[derive(Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct Request {
    pub version: u8,
    pub language: Language,
    pub goal: Goal,
    pub scope: Scope,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct Goal {
    #[serde(default)]
    pub query: Option<String>,
    #[serde(default)]
    pub comparison: Option<Comparison>,
    pub deliverables: Vec<Deliverable>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Comparison {
    pub key: String,
    pub field: String,
}

#[derive(Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Scope {
    #[serde(default)]
    pub documents: Vec<LocalDocument>,
    #[serde(default)]
    pub workbooks: Vec<Source>,
}

#[derive(Clone, Copy, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Deliverable {
    Findings,
    Reconciliation,
    WordReport,
}

impl Deliverable {
    fn bit(self) -> u8 {
        match self {
            Self::Findings => DOCUMENTS,
            Self::Reconciliation => WORKBOOKS,
            Self::WordReport => WORD,
        }
    }
}

#[derive(Clone, Copy, Serialize)]
#[serde(rename_all = "camelCase")]
enum Skill {
    DocumentEvidence,
    ReconcileWorkbooks,
    PrepareWord,
}

impl Skill {
    fn bit(self) -> u8 {
        match self {
            Self::DocumentEvidence => DOCUMENTS,
            Self::ReconcileWorkbooks => WORKBOOKS,
            Self::PrepareWord => WORD,
        }
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Capability {
    id: Skill,
    requires: &'static [&'static str],
    produces: &'static [&'static str],
    permission: &'static str,
    postcondition: &'static str,
}

pub const CAPABILITIES: [Capability; 3] = [
    Capability {
        id: Skill::DocumentEvidence,
        requires: &["query", "documentContent"],
        produces: &["sourcePassages"],
        permission: "suppliedContent",
        postcondition: "all sources read, at least one matching passage",
    },
    Capability {
        id: Skill::ReconcileWorkbooks,
        requires: &["comparisonFields", "workbookContent"],
        produces: &["rowCounts", "xlsx"],
        permission: "suppliedContent",
        postcondition: "validated tables compared and result worksheet readable",
    },
    Capability {
        id: Skill::PrepareWord,
        requires: &["verifiedRequestedEvidence"],
        produces: &["docx"],
        permission: "inMemoryOutput",
        postcondition: "Word body readable from generated package",
    },
];

#[derive(Clone, Copy, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Status {
    Complete,
    Partial,
    Blocked,
    Stopped,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Receipt {
    skill: Skill,
    verified: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    error: Option<&'static str>,
}

#[derive(Clone, Copy, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Format {
    Docx,
    Xlsx,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Artifact {
    pub format: Format,
    pub sha256: String,
    pub bytes: Vec<u8>,
}

impl Artifact {
    fn verify(format: Format, bytes: Vec<u8>) -> Result<Self, &'static str> {
        let (part, opening, closing) = match format {
            Format::Docx => ("word/document.xml", "<w:body>", "</w:body></w:document>"),
            Format::Xlsx => ("xl/worksheets/sheet1.xml", "<sheetData>", "</worksheet>"),
        };
        let mut archive =
            zip::ZipArchive::new(Cursor::new(&bytes)).map_err(|_| "agent_output_unreadable")?;
        let mut body = String::new();
        archive
            .by_name(part)
            .and_then(|file| {
                file.take(8 * 1024 * 1024)
                    .read_to_string(&mut body)
                    .map_err(Into::into)
            })
            .map_err(|_| "agent_output_unreadable")?;
        if !body.contains(opening) || !body.trim_end().ends_with(closing) {
            return Err("agent_output_unreadable");
        }
        let digest = Sha256::digest(&bytes);
        let mut sha256 = String::with_capacity(digest.len() * 2);
        for byte in digest {
            write!(sha256, "{byte:02x}").expect("writing to a String succeeds");
        }
        Ok(Self {
            format,
            sha256,
            bytes,
        })
    }
}

#[derive(Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Observations {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub findings: Option<Vec<LocalReading>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reconciliation: Option<Preview>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Run {
    pub version: u8,
    pub status: Status,
    pub observations: Observations,
    pub receipts: Vec<Receipt>,
    pub artifacts: Vec<Artifact>,
}

fn compose_word(
    observations: &Observations,
    goal: &Goal,
    language: Language,
) -> Result<Artifact, &'static str> {
    let mut text = String::new();
    if let (Some(readings), Some(query)) = (&observations.findings, &goal.query) {
        text = knowledge::prepare_report(readings, query, language)
            .ok_or("agent_no_document_evidence")?;
    }
    if let Some(preview) = &observations.reconciliation {
        let title = language.text("Đối soát bảng tính", "Workbook reconciliation");
        let counts = language.text(
            "Số khóa / khớp / khác / thiếu dòng / thiếu giá trị",
            "Keys / matches / differences / missing rows / missing values",
        );
        let _ = writeln!(
            text,
            "\n## {title}\n\n{counts}: {} / {} / {} / {} / {}\n",
            preview.keys,
            preview.matched,
            preview.different,
            preview.missing_rows,
            preview.missing_values
        );
        let sources = language.text("Nguồn bảng tính", "Workbook sources");
        let _ = writeln!(text, "{sources}");
        for source in &preview.sources {
            literal(&mut text, source);
        }
        let sample = language.text("Mẫu khóa cần kiểm tra", "Sample keys to review");
        let _ = writeln!(text, "{sample}");
        for row in preview
            .sample
            .iter()
            .filter(|row| row.outcome != Outcome::Match)
        {
            literal(&mut text, &row.key);
        }
    }
    let bytes = office::word_document(&text).map_err(|_| "agent_word_encode_failed")?;
    Artifact::verify(Format::Docx, bytes)
}

pub fn run(request: Request, cancelled: impl Fn() -> bool) -> Result<Run, &'static str> {
    let Request {
        version,
        language,
        goal,
        mut scope,
    } = request;
    let mut wanted = 0;
    for deliverable in &goal.deliverables {
        let bit = deliverable.bit();
        if wanted & bit != 0 {
            return Err("agent_invalid_goal");
        }
        wanted |= bit;
    }
    let evidence = if goal.query.is_some() { DOCUMENTS } else { 0 }
        | if goal.comparison.is_some() {
            WORKBOOKS
        } else {
            0
        };
    if version != 1
        || wanted == 0
        || wanted & (DOCUMENTS | WORKBOOKS) & !evidence != 0
        || wanted & WORD != 0 && evidence == 0
        || goal.query.is_none() && !scope.documents.is_empty()
        || goal.comparison.is_none() && !scope.workbooks.is_empty()
    {
        return Err("agent_invalid_goal");
    }

    let required = wanted | if wanted & WORD != 0 { evidence } else { 0 };
    let start = Instant::now();
    let stopped = || cancelled() || start.elapsed() >= BUDGET;
    let mut output = Run {
        version,
        status: Status::Blocked,
        observations: Observations::default(),
        receipts: Vec::new(),
        artifacts: Vec::new(),
    };
    let mut attempted = 0;
    let mut verified = 0;
    loop {
        if stopped() {
            output.status = Status::Stopped;
            break;
        }
        let transitions = |state, offers: &mut Vec<_>| {
            for capability in &CAPABILITIES {
                let skill = capability.id;
                let bit = skill.bit();
                if required & bit == 0 || (state | attempted) & bit != 0 {
                    continue;
                }
                if bit == WORD && state & evidence != evidence {
                    continue;
                }
                offers.push((skill, state | bit));
            }
        };
        let skill = match plan::next(verified, |state| state & wanted == wanted, transitions) {
            Decision::Complete => {
                output.status = Status::Complete;
                break;
            }
            Decision::Next(skill) => skill,
            Decision::Unreachable | Decision::BudgetExhausted => {
                // Preserve independent observations when a failed prerequisite
                // makes the full goal impossible. A Word report remains strict.
                match plan::next(verified, |state| state != verified, transitions) {
                    Decision::Next(skill) => skill,
                    _ => {
                        if verified != 0 || output.observations.findings.is_some() {
                            output.status = Status::Partial;
                        }
                        break;
                    }
                }
            }
        };
        let bit = skill.bit();
        attempted |= bit;
        let result = match skill {
            Skill::DocumentEvidence => inspect_documents(&mut scope, &goal, &mut output, stopped),
            Skill::ReconcileWorkbooks => reconcile(&scope, &goal, language, &mut output, stopped),
            Skill::PrepareWord => compose_word(&output.observations, &goal, language)
                .map(|artifact| output.artifacts.push(artifact)),
        };
        if result.is_ok() {
            verified |= bit;
        }
        output.receipts.push(Receipt {
            skill,
            verified: result.is_ok(),
            error: result.err(),
        });
    }
    Ok(output)
}

fn inspect_documents(
    scope: &mut Scope,
    goal: &Goal,
    output: &mut Run,
    stopped: impl Fn() -> bool,
) -> Result<(), &'static str> {
    let query = goal.query.as_deref().ok_or("agent_invalid_goal")?;
    let findings =
        knowledge::inspect_document_goal(std::mem::take(&mut scope.documents), query, &stopped)?;
    let all_read = findings.iter().all(|item| item.error.is_none());
    let has_evidence = findings.iter().any(|item| !item.passages.is_empty());
    output.observations.findings = Some(findings);
    if stopped() {
        Err("agent_stopped")
    } else if !all_read {
        Err("agent_document_source_failed")
    } else if !has_evidence {
        Err("agent_no_document_evidence")
    } else {
        Ok(())
    }
}

fn reconcile(
    scope: &Scope,
    goal: &Goal,
    language: Language,
    output: &mut Run,
    stopped: impl Fn() -> bool,
) -> Result<(), &'static str> {
    let comparison = goal.comparison.as_ref().ok_or("agent_invalid_goal")?;
    let (preview, bytes) = workbook::reconcile(
        &scope.workbooks,
        &comparison.key,
        &comparison.field,
        language,
        &stopped,
    )?;
    let artifact = Artifact::verify(Format::Xlsx, bytes)?;
    output.observations.reconciliation = Some(preview);
    if goal.deliverables.iter().any(|item| item.bit() == WORKBOOKS) {
        output.artifacts.push(artifact);
    }
    Ok(())
}
