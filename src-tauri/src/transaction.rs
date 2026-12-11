#![allow(dead_code)]

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum TransactionState {
    Draft,
    Previewed,
    Approved,
    Executing,
    Completed,
    Failed,
    Cancelled,
    Restorable,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TransactionItem {
    pub target_id: String,
    pub relative_path: String,
    pub logical_size_bytes: Option<u64>,
    pub immutable_identity: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CleanupPlan {
    pub schema_version: u16,
    pub plan_id: String,
    pub scope_id: String,
    pub items: Vec<TransactionItem>,
    pub expires_at_ms: u128,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct QuarantineManifest {
    pub schema_version: u16,
    pub transaction_id: String,
    pub items: Vec<TransactionItem>,
    pub integrity_digest: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RestorePlan {
    pub transaction_id: String,
    pub item_ids: Vec<String>,
    pub manifest_digest: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum RestoreOutcome {
    Valid,
    Rejected { reason: String },
}

pub fn transition(from: TransactionState, to: TransactionState) -> bool {
    matches!(
        (from, to),
        (TransactionState::Draft, TransactionState::Previewed)
            | (TransactionState::Previewed, TransactionState::Approved)
            | (TransactionState::Approved, TransactionState::Executing)
            | (TransactionState::Executing, TransactionState::Completed)
            | (TransactionState::Executing, TransactionState::Failed)
            | (TransactionState::Approved, TransactionState::Cancelled)
            | (TransactionState::Completed, TransactionState::Restorable)
    )
}

pub fn validate_restore(plan: &RestorePlan, manifest: &QuarantineManifest) -> RestoreOutcome {
    if plan.transaction_id != manifest.transaction_id {
        return RestoreOutcome::Rejected {
            reason: "transaction_id_mismatch".into(),
        };
    }
    if plan.manifest_digest != manifest.integrity_digest {
        return RestoreOutcome::Rejected {
            reason: "manifest_integrity_mismatch".into(),
        };
    }
    if plan
        .item_ids
        .iter()
        .any(|id| !manifest.items.iter().any(|item| &item.target_id == id))
    {
        return RestoreOutcome::Rejected {
            reason: "unknown_item".into(),
        };
    }
    RestoreOutcome::Valid
}

#[cfg(test)]
mod tests {
    use super::*;
    fn manifest() -> QuarantineManifest {
        QuarantineManifest {
            schema_version: 1,
            transaction_id: "tx".into(),
            items: vec![TransactionItem {
                target_id: "a".into(),
                relative_path: "x".into(),
                logical_size_bytes: Some(1),
                immutable_identity: "i".into(),
            }],
            integrity_digest: "d".into(),
        }
    }
    #[test]
    fn state_machine_rejects_skip() {
        assert!(!transition(
            TransactionState::Draft,
            TransactionState::Completed
        ));
    }
    #[test]
    fn restore_rejects_changed_manifest() {
        let m = manifest();
        let p = RestorePlan {
            transaction_id: "tx".into(),
            item_ids: vec!["a".into()],
            manifest_digest: "changed".into(),
        };
        assert!(matches!(
            validate_restore(&p, &m),
            RestoreOutcome::Rejected { .. }
        ));
    }
}
