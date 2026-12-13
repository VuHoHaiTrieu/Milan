//! Read-only Phase 3 policy boundary.
//!
//! This module deliberately has no filesystem mutation API. It converts already
//! observed scan metadata into conservative candidates, validates immutable
//! previews and records bounded, redacted audit events for the current process.

use crate::{path_policy::is_safe_relative_path, storage};
use serde::{Deserialize, Serialize};
use std::{
    collections::HashSet,
    sync::{Mutex, OnceLock},
    time::{SystemTime, UNIX_EPOCH},
};

pub const POLICY_VERSION: &str = "p3-policy-1";
pub const APP_HISTORY_CLEAR_ACTION: &str = "history.clear_app_owned";
pub const APP_HISTORY_CLEAR_CONFIRMATION: &str = "milan-app-owned-history-v1";
const PREVIEW_TTL_SECS: u64 = 300;
const MAX_CANDIDATES: usize = 100;
const MAX_ACTIVE_PREVIEWS: usize = 32;
const MAX_AUDIT_EVENTS: usize = 256;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RuleDefinition {
    pub stable_id: String,
    pub platform: String,
    pub description: String,
    pub provenance: String,
    pub risk: String,
    pub enabled: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct CleanupCandidate {
    pub candidate_id: String,
    pub rule_id: String,
    pub scope_id: String,
    pub relative_path: String,
    pub logical_size_bytes: Option<u64>,
    pub classification: String,
    pub risk: String,
    pub reason: String,
    pub target_identity: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CandidateDiscovery {
    pub scope_id: String,
    pub candidates: Vec<CleanupCandidate>,
    pub exclusions: Vec<Exclusion>,
    pub excluded_count: usize,
    pub unknown_count: usize,
    pub policy_version: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Exclusion {
    pub relative_path: String,
    pub classification: String,
    pub reason: String,
    pub logical_size_bytes: Option<u64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct PreviewRequest {
    pub job_id: String,
    pub candidate_ids: Vec<String>,
    pub session_id: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CleanupPreview {
    pub preview_id: String,
    pub scope_id: String,
    pub candidate_ids: Vec<String>,
    pub target_identities: Vec<String>,
    pub rule_version: String,
    pub policy_version: String,
    pub session_id: String,
    pub created_at_ms: u128,
    pub expires_at_ms: u128,
    pub immutable: bool,
    pub mutation_enabled: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ApprovalRequest {
    pub preview_id: String,
    pub scope_id: String,
    pub session_id: String,
    pub candidate_ids: Vec<String>,
    pub target_identities: Vec<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ApprovalResult {
    pub approved: bool,
    pub reason: String,
    pub mutation_enabled: bool,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AuditEvent {
    pub event_id: String,
    pub kind: String,
    pub outcome: String,
    pub reason: String,
    pub scope_id: Option<String>,
    pub preview_id: Option<String>,
    pub candidate_count: usize,
    pub at_ms: u128,
}

#[derive(Clone)]
struct StoredPreview {
    preview: CleanupPreview,
    used: bool,
}

struct PolicyState {
    next_id: u64,
    previews: Vec<StoredPreview>,
    audit: Vec<AuditEvent>,
}

impl PolicyState {
    fn new() -> Self {
        Self {
            next_id: 1,
            previews: Vec::new(),
            audit: Vec::new(),
        }
    }
}

fn state() -> &'static Mutex<PolicyState> {
    static STATE: OnceLock<Mutex<PolicyState>> = OnceLock::new();
    STATE.get_or_init(|| Mutex::new(PolicyState::new()))
}

fn now_ms() -> u128 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis()
}

fn audit(
    kind: &str,
    outcome: &str,
    reason: &str,
    scope_id: Option<String>,
    preview_id: Option<String>,
    candidate_count: usize,
) {
    if let Ok(mut s) = state().lock() {
        let id = format!("audit-{}", s.next_id);
        s.next_id += 1;
        if s.audit.len() >= MAX_AUDIT_EVENTS {
            s.audit.remove(0);
        }
        s.audit.push(AuditEvent {
            event_id: id,
            kind: kind.into(),
            outcome: outcome.into(),
            reason: reason.into(),
            scope_id,
            preview_id,
            candidate_count,
            at_ms: now_ms(),
        });
    }
}

pub fn catalog() -> Vec<RuleDefinition> {
    [
        (
            "known-app-cache.v1",
            "Known application-owned cache with explicit provenance",
            "high",
        ),
        (
            "known-app-temp.v1",
            "Known application-owned temporary files",
            "medium",
        ),
        (
            "known-app-logs.v1",
            "Known application-owned logs",
            "medium",
        ),
        (
            "temporary-review.v1",
            "Temporary file review candidate",
            "medium",
        ),
        ("old-log-review.v1", "Old log review candidate", "medium"),
        (
            "installer-leftover-review.v1",
            "Installer leftover review candidate",
            "high",
        ),
        (
            "old-download-review.v1",
            "Old download review candidate",
            "high",
        ),
        (
            "large-file-review.v1",
            "Large file review candidate",
            "high",
        ),
        ("archive-review.v1", "Archive review candidate", "medium"),
    ]
    .into_iter()
    .map(|(stable_id, description, risk)| RuleDefinition {
        stable_id: stable_id.into(),
        platform: "windows,android".into(),
        description: description.into(),
        provenance:
            "Milan catalog; disabled until explicit provenance and scope contract are verified"
                .into(),
        risk: risk.into(),
        enabled: false,
    })
    .collect()
}

pub fn validate_app_history_clear(action_id: &str, confirmation: &str) -> bool {
    action_id == APP_HISTORY_CLEAR_ACTION && confirmation == APP_HISTORY_CLEAR_CONFIRMATION
}

pub fn discover(job_id: &str) -> Result<CandidateDiscovery, String> {
    let job = storage::get_job(job_id, None)?;
    let result = job.result.ok_or("no_scan_result")?;
    let candidates = Vec::new();
    let mut exclusions = Vec::new();
    let mut excluded_count = 0;
    let mut unknown_count = 0;
    // No currently enabled rule can classify arbitrary user files. This is intentional:
    // extension, age, size and common personal folders are insufficient provenance.
    for entry in result.largest_files.iter().take(MAX_CANDIDATES) {
        if entry.size_bytes.is_none() {
            unknown_count += 1;
        }
        excluded_count += 1;
        exclusions.push(Exclusion {
            relative_path: entry.relative_path.clone(),
            classification: "excluded".into(),
            reason: "no_enabled_rule_with_verified_provenance".into(),
            logical_size_bytes: entry.size_bytes,
        });
    }
    audit(
        "candidate_discovery",
        "completed",
        "no_enabled_rule",
        Some(result.scope.scope_id.clone()),
        None,
        candidates.len(),
    );
    Ok(CandidateDiscovery {
        scope_id: result.scope.scope_id,
        candidates,
        exclusions,
        excluded_count,
        unknown_count,
        policy_version: POLICY_VERSION.into(),
    })
}

pub fn create_preview(request: PreviewRequest) -> Result<CleanupPreview, String> {
    if request.session_id.is_empty()
        || request.session_id.len() > 128
        || request.job_id.is_empty()
        || request.job_id.len() > 128
        || !unique_nonempty(&request.candidate_ids)
    {
        return Err("invalid_preview_request".into());
    }
    let discovery = discover(&request.job_id)?;
    preview_discovery(request, &discovery, &catalog())
}

fn preview_discovery(
    request: PreviewRequest,
    discovery: &CandidateDiscovery,
    rules: &[RuleDefinition],
) -> Result<CleanupPreview, String> {
    let ordered = resolve_candidates(discovery, &request.candidate_ids, rules)?;
    let mut s = state().lock().map_err(|_| "state_unavailable")?;
    let created = now_ms();
    s.previews
        .retain(|item| item.preview.expires_at_ms > created);
    if s.previews.len() >= MAX_ACTIVE_PREVIEWS {
        return Err("preview_limit_reached".into());
    }
    let id = format!("preview-{}", s.next_id);
    s.next_id += 1;
    let preview = CleanupPreview {
        preview_id: id.clone(),
        scope_id: discovery.scope_id.clone(),
        candidate_ids: request.candidate_ids,
        target_identities: ordered.iter().map(|c| c.target_identity.clone()).collect(),
        rule_version: POLICY_VERSION.into(),
        policy_version: POLICY_VERSION.into(),
        session_id: request.session_id,
        created_at_ms: created,
        expires_at_ms: created + u128::from(PREVIEW_TTL_SECS) * 1000,
        immutable: true,
        mutation_enabled: false,
    };
    s.previews.push(StoredPreview {
        preview: preview.clone(),
        used: false,
    });
    drop(s);
    audit(
        "preview",
        "created",
        "read_only_preview",
        Some(preview.scope_id.clone()),
        Some(id),
        preview.candidate_ids.len(),
    );
    Ok(preview)
}

fn resolve_candidates<'a>(
    discovery: &'a CandidateDiscovery,
    ids: &[String],
    rules: &[RuleDefinition],
) -> Result<Vec<&'a CleanupCandidate>, String> {
    let ordered: Vec<_> = ids
        .iter()
        .filter_map(|id| {
            discovery
                .candidates
                .iter()
                .find(|candidate| &candidate.candidate_id == id)
                .filter(|candidate| {
                    candidate_is_safe(candidate, &discovery.scope_id)
                        && rules
                            .iter()
                            .any(|rule| rule.enabled && rule.stable_id == candidate.rule_id)
                })
        })
        .collect();
    let identities: HashSet<_> = ordered
        .iter()
        .map(|candidate| &candidate.target_identity)
        .collect();
    if ordered.len() != ids.len() || identities.len() != ordered.len() {
        audit(
            "preview",
            "denied",
            "candidate_not_authorized",
            None,
            None,
            ids.len(),
        );
        return Err("candidate_not_authorized".into());
    }
    Ok(ordered)
}

fn candidate_is_safe(candidate: &CleanupCandidate, scope_id: &str) -> bool {
    candidate.scope_id == scope_id
        && candidate.classification == "candidate"
        && is_safe_relative_path(&candidate.relative_path)
        && !candidate.target_identity.is_empty()
        && candidate.target_identity.len() <= 256
}

pub fn validate_approval(request: ApprovalRequest) -> ApprovalResult {
    let mut result = ApprovalResult {
        approved: false,
        reason: "invalid_preview".into(),
        mutation_enabled: false,
    };
    if !unique_nonempty(&request.candidate_ids) || !unique_nonempty(&request.target_identities) {
        result.reason = "duplicate_or_empty_request".into();
        audit(
            "approval_validation",
            "denied",
            &result.reason,
            None,
            None,
            request.candidate_ids.len(),
        );
        return result;
    }
    if let Ok(mut s) = state().lock()
        && let Some(stored) = s
            .previews
            .iter_mut()
            .find(|p| p.preview.preview_id == request.preview_id)
    {
        result.reason = if stored.used {
            "replay".into()
        } else if now_ms() >= stored.preview.expires_at_ms {
            "expired_preview".into()
        } else if stored.preview.scope_id != request.scope_id {
            "wrong_scope".into()
        } else if stored.preview.session_id != request.session_id {
            "wrong_session".into()
        } else if stored.preview.target_identities.is_empty() {
            "invalid_candidate".into()
        } else if request.candidate_ids != stored.preview.candidate_ids
            || request.target_identities != stored.preview.target_identities
        {
            "changed_targets".into()
        } else {
            stored.used = true;
            result.approved = true;
            "validated_read_only".into()
        };
        let outcome = if result.approved {
            "validated"
        } else {
            "denied"
        };
        let scope = Some(stored.preview.scope_id.clone());
        let preview = Some(stored.preview.preview_id.clone());
        let count = stored.preview.candidate_ids.len();
        drop(s);
        audit(
            "approval_validation",
            outcome,
            &result.reason,
            scope,
            preview,
            count,
        );
        return result;
    }
    audit(
        "approval_validation",
        "denied",
        &result.reason,
        None,
        None,
        request.candidate_ids.len(),
    );
    result
}

fn unique_nonempty(values: &[String]) -> bool {
    !values.is_empty()
        && values.len() <= MAX_CANDIDATES
        && values
            .iter()
            .all(|value| !value.is_empty() && value.len() <= 256)
        && values.iter().collect::<HashSet<_>>().len() == values.len()
}

pub fn audit_events() -> Vec<AuditEvent> {
    state().lock().map(|s| s.audit.clone()).unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;
    fn candidate() -> CleanupCandidate {
        CleanupCandidate {
            candidate_id: "c1".into(),
            rule_id: "known-app-cache.v1".into(),
            scope_id: "scope-1".into(),
            relative_path: "safe/item.tmp".into(),
            logical_size_bytes: Some(4),
            classification: "candidate".into(),
            risk: "high".into(),
            reason: "fixture provenance".into(),
            target_identity: "target-1".into(),
        }
    }
    #[test]
    fn catalog_defaults_to_deny() {
        assert!(!catalog()[0].enabled);
    }

    #[test]
    fn disabled_rules_and_forged_parameters_are_denied() {
        let discovery = CandidateDiscovery {
            scope_id: "scope-1".into(),
            candidates: vec![candidate()],
            exclusions: vec![],
            excluded_count: 0,
            unknown_count: 0,
            policy_version: POLICY_VERSION.into(),
        };
        assert_eq!(
            resolve_candidates(&discovery, &["c1".into()], &catalog()).unwrap_err(),
            "candidate_not_authorized"
        );
        assert!(serde_json::from_str::<PreviewRequest>(
            r#"{"jobId":"job-1","candidateIds":["c1"],"sessionId":"s","targetIdentity":"forged"}"#
        ).is_err());
    }

    #[test]
    #[cfg(windows)]
    fn fixture_provenance_passes_read_only_preview_without_enabling_a_production_rule() {
        use crate::fixture_verification::Fixture;
        let fixture = Fixture::new();
        let path = fixture.file("fixture-cache.bin", b"milan-owned fixture");
        let identity =
            crate::scan_windows::identity(&crate::scan_windows::open_metadata(&path).unwrap())
                .unwrap();
        let pinned = crate::scan_windows::pin(fixture.root()).unwrap();
        let scope_id = format!("fixture-{}-{}", pinned.identity.0, pinned.identity.1);
        let target_identity = format!("{}-{}", identity.0, identity.1);
        let item = CleanupCandidate {
            rule_id: "test.fixture.cache".into(),
            scope_id: scope_id.clone(),
            relative_path: "fixture-cache.bin".into(),
            logical_size_bytes: Some(19),
            reason: "Created by this test in its exclusive temporary directory".into(),
            target_identity: target_identity.clone(),
            ..candidate()
        };
        let discovery = CandidateDiscovery {
            scope_id: scope_id.clone(),
            candidates: vec![item],
            exclusions: vec![],
            excluded_count: 0,
            unknown_count: 0,
            policy_version: POLICY_VERSION.into(),
        };
        let rule = RuleDefinition {
            stable_id: "test.fixture.cache".into(),
            platform: "windows".into(),
            description: "Test-generated cache".into(),
            provenance: "Exclusive test fixture".into(),
            risk: "high".into(),
            enabled: true,
        };
        let make_request = || PreviewRequest {
            job_id: "fixture-job".into(),
            candidate_ids: vec!["c1".into()],
            session_id: "fixture-session".into(),
        };
        assert!(preview_discovery(make_request(), &discovery, &catalog()).is_err());
        let preview = preview_discovery(make_request(), &discovery, &[rule]).unwrap();
        let outcome = validate_approval(ApprovalRequest {
            preview_id: preview.preview_id,
            scope_id,
            session_id: "fixture-session".into(),
            candidate_ids: vec!["c1".into()],
            target_identities: vec![target_identity],
        });
        assert!(outcome.approved);
        assert!(!outcome.mutation_enabled);
        assert_eq!(std::fs::metadata(path).unwrap().len(), 19);
    }
    #[test]
    fn app_history_clear_requires_exact_typed_authorization() {
        assert!(validate_app_history_clear(
            APP_HISTORY_CLEAR_ACTION,
            APP_HISTORY_CLEAR_CONFIRMATION
        ));
        assert!(!validate_app_history_clear(APP_HISTORY_CLEAR_ACTION, ""));
        assert!(!validate_app_history_clear(
            "history.clear_all",
            APP_HISTORY_CLEAR_CONFIRMATION
        ));
    }
    #[test]
    fn unsafe_candidate_classification_is_denied() {
        let mut item = candidate();
        item.classification = "excluded".into();
        assert!(!candidate_is_safe(&item, "scope-1"));
    }
    fn insert_test_preview() -> CleanupPreview {
        let c = candidate();
        let mut s = state().lock().unwrap();
        let preview_id = format!("test-preview-{}", s.next_id);
        s.next_id += 1;
        let p = CleanupPreview {
            preview_id,
            scope_id: c.scope_id.clone(),
            candidate_ids: vec![c.candidate_id],
            target_identities: vec![c.target_identity],
            rule_version: POLICY_VERSION.into(),
            policy_version: POLICY_VERSION.into(),
            session_id: "s".into(),
            created_at_ms: now_ms(),
            expires_at_ms: now_ms() + 300_000,
            immutable: true,
            mutation_enabled: false,
        };
        s.previews.push(StoredPreview {
            preview: p.clone(),
            used: false,
        });
        p
    }
    #[test]
    fn approval_does_not_accept_repaired_candidate_identity_pairs() {
        let preview = insert_test_preview();
        {
            let mut state = state().lock().unwrap();
            let stored = state
                .previews
                .iter_mut()
                .find(|item| item.preview.preview_id == preview.preview_id)
                .unwrap();
            stored.preview.candidate_ids.push("c2".into());
            stored.preview.target_identities.push("target-2".into());
        }
        let outcome = validate_approval(ApprovalRequest {
            preview_id: preview.preview_id,
            scope_id: preview.scope_id,
            session_id: preview.session_id,
            candidate_ids: vec!["c1".into(), "c2".into()],
            target_identities: vec!["target-2".into(), "target-1".into()],
        });
        assert_eq!(outcome.reason, "changed_targets");
        assert!(!outcome.mutation_enabled);
    }
    #[test]
    fn approval_is_one_time_and_session_bound() {
        let p = insert_test_preview();
        let request = |session_id: &str| ApprovalRequest {
            preview_id: p.preview_id.clone(),
            scope_id: "scope-1".into(),
            session_id: session_id.into(),
            candidate_ids: p.candidate_ids.clone(),
            target_identities: p.target_identities.clone(),
        };
        let bad = validate_approval(request("other"));
        assert_eq!(bad.reason, "wrong_session");
        let ok = validate_approval(request("s"));
        assert!(ok.approved);
        let replay = validate_approval(request("s"));
        assert_eq!(replay.reason, "replay");
    }

    #[test]
    fn changed_target_and_expired_preview_are_denied() {
        let p = insert_test_preview();
        let changed = validate_approval(ApprovalRequest {
            preview_id: p.preview_id.clone(),
            scope_id: "scope-1".into(),
            session_id: "s".into(),
            candidate_ids: p.candidate_ids.clone(),
            target_identities: vec!["different".into()],
        });
        assert_eq!(changed.reason, "changed_targets");
        let mut s = state().lock().unwrap();
        s.previews
            .iter_mut()
            .find(|x| x.preview.preview_id == p.preview_id)
            .unwrap()
            .preview
            .expires_at_ms = 0;
        drop(s);
        let expired = validate_approval(ApprovalRequest {
            preview_id: p.preview_id,
            scope_id: "scope-1".into(),
            session_id: "s".into(),
            candidate_ids: vec!["c1".into()],
            target_identities: vec!["target-1".into()],
        });
        assert_eq!(expired.reason, "expired_preview");
    }

    #[test]
    fn path_escape_is_denied() {
        for path in [
            "../outside.txt",
            "C:\\outside",
            ".\\item.tmp",
            "safe/./item.tmp",
            "safe\0item.tmp",
        ] {
            let mut item = candidate();
            item.relative_path = path.into();
            assert!(!candidate_is_safe(&item, "scope-1"));
        }
    }

    #[test]
    fn preview_and_approval_reject_empty_or_duplicate_ids() {
        for candidate_ids in [vec![], vec!["c1".into(), "c1".into()]] {
            assert_eq!(
                create_preview(PreviewRequest {
                    job_id: "job-1".into(),
                    candidate_ids,
                    session_id: "s".into()
                })
                .unwrap_err(),
                "invalid_preview_request"
            );
        }
        let p = insert_test_preview();
        let duplicate = validate_approval(ApprovalRequest {
            preview_id: p.preview_id,
            scope_id: "scope-1".into(),
            session_id: "s".into(),
            candidate_ids: vec!["c1".into(), "c1".into()],
            target_identities: vec!["target-1".into()],
        });
        assert_eq!(duplicate.reason, "duplicate_or_empty_request");
    }
}
