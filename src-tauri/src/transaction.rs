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
    RecoveryRequired,
    Recovering,
    Restored,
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

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SimulationFault {
    None,
    Interrupted,
    JournalWriteFailure,
    DiskFull,
    PermissionRevoked,
    DestinationConflict,
    DuplicateOperation,
    StaleTarget,
    PartialFailure,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RecoverySimulation {
    pub state: TransactionState,
    pub committed_items: usize,
    pub pending_items: usize,
    pub reason: String,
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
            | (
                TransactionState::Executing,
                TransactionState::RecoveryRequired
            )
            | (TransactionState::Failed, TransactionState::RecoveryRequired)
            | (TransactionState::Completed, TransactionState::Restorable)
            | (
                TransactionState::Completed,
                TransactionState::RecoveryRequired
            )
            | (
                TransactionState::RecoveryRequired,
                TransactionState::Recovering
            )
            | (TransactionState::Recovering, TransactionState::Restored)
    )
}

pub fn simulate_recovery(item_count: usize, fault: SimulationFault) -> RecoverySimulation {
    let committed = match fault {
        SimulationFault::None => item_count,
        SimulationFault::PartialFailure => item_count.saturating_sub(1).min(item_count),
        SimulationFault::Interrupted => item_count / 2,
        SimulationFault::JournalWriteFailure
        | SimulationFault::DiskFull
        | SimulationFault::PermissionRevoked
        | SimulationFault::DestinationConflict
        | SimulationFault::DuplicateOperation
        | SimulationFault::StaleTarget => 0,
    };
    let state = if matches!(fault, SimulationFault::None) {
        TransactionState::Completed
    } else {
        TransactionState::RecoveryRequired
    };
    RecoverySimulation {
        state,
        committed_items: committed,
        pending_items: item_count.saturating_sub(committed),
        reason: match fault {
            SimulationFault::None => "completed_without_fault".into(),
            SimulationFault::Interrupted => "interrupted_transaction".into(),
            SimulationFault::JournalWriteFailure => "journal_write_failure".into(),
            SimulationFault::DiskFull => "disk_full".into(),
            SimulationFault::PermissionRevoked => "permission_revoked".into(),
            SimulationFault::DestinationConflict => "destination_conflict".into(),
            SimulationFault::DuplicateOperation => "duplicate_operation".into(),
            SimulationFault::StaleTarget => "stale_target".into(),
            SimulationFault::PartialFailure => "partial_failure".into(),
        },
    }
}

pub fn validate_restore(plan: &RestorePlan, manifest: &QuarantineManifest) -> RestoreOutcome {
    if plan.transaction_id.is_empty() || manifest.transaction_id.is_empty() {
        return RestoreOutcome::Rejected {
            reason: "missing_transaction_id".into(),
        };
    }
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
    if plan.item_ids.is_empty() {
        return RestoreOutcome::Rejected {
            reason: "empty_restore_selection".into(),
        };
    }
    let mut unique_ids = std::collections::HashSet::new();
    if plan
        .item_ids
        .iter()
        .any(|id| id.is_empty() || !unique_ids.insert(id))
    {
        return RestoreOutcome::Rejected {
            reason: "duplicate_or_empty_item".into(),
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

    #[test]
    fn restore_rejects_empty_or_duplicate_selection() {
        let m = manifest();
        let empty = RestorePlan {
            transaction_id: "tx".into(),
            item_ids: vec![],
            manifest_digest: "d".into(),
        };
        assert!(matches!(
            validate_restore(&empty, &m),
            RestoreOutcome::Rejected { reason } if reason == "empty_restore_selection"
        ));

        let duplicate = RestorePlan {
            transaction_id: "tx".into(),
            item_ids: vec!["a".into(), "a".into()],
            manifest_digest: "d".into(),
        };
        assert!(matches!(
            validate_restore(&duplicate, &m),
            RestoreOutcome::Rejected { reason } if reason == "duplicate_or_empty_item"
        ));
    }

    #[test]
    fn interrupted_execution_can_enter_recovery_without_filesystem_access() {
        assert!(transition(
            TransactionState::Executing,
            TransactionState::RecoveryRequired
        ));
        assert!(transition(
            TransactionState::Failed,
            TransactionState::RecoveryRequired
        ));
    }

    #[test]
    fn recovery_simulation_covers_faults_without_filesystem_access() {
        for fault in [
            SimulationFault::Interrupted,
            SimulationFault::JournalWriteFailure,
            SimulationFault::DiskFull,
            SimulationFault::PermissionRevoked,
            SimulationFault::DestinationConflict,
            SimulationFault::DuplicateOperation,
            SimulationFault::StaleTarget,
            SimulationFault::PartialFailure,
        ] {
            let result = simulate_recovery(4, fault);
            assert_eq!(result.state, TransactionState::RecoveryRequired);
            assert_eq!(result.committed_items + result.pending_items, 4);
        }
    }
}
