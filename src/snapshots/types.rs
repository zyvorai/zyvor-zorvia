// Copyright 2026 Zyvor AI Labs · https://zyvor.dev
// SPDX-License-Identifier: LicenseRef-Zyvor-Production-2.0

// KubeVirt Snapshot CRD Types
// Defines VirtualMachineSnapshot and related types

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Snapshot status
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum SnapshotStatus {
    InProgress,
    Succeeded,
    Failed,
    Unknown,
}

impl std::fmt::Display for SnapshotStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            SnapshotStatus::InProgress => write!(f, "InProgress"),
            SnapshotStatus::Succeeded => write!(f, "Succeeded"),
            SnapshotStatus::Failed => write!(f, "Failed"),
            SnapshotStatus::Unknown => write!(f, "Unknown"),
        }
    }
}

/// Snapshot information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SnapshotInfo {
    pub name: String,
    pub vm_name: String,
    pub namespace: String,
    pub status: SnapshotStatus,
    pub created_at: Option<DateTime<Utc>>,
    pub completed_at: Option<DateTime<Utc>>,
    pub description: Option<String>,
    pub size: Option<String>,
    pub labels: HashMap<String, String>,
    pub ready_to_use: bool,
    pub error: Option<String>,
    /// Volumes KubeVirt excluded from this snapshot because they aren't
    /// backed by a PVC/DataVolume (containerDisk, emptyDisk, cloud-init...).
    /// Empty when every volume was captured.
    pub excluded_volumes: Vec<String>,
    /// Total number of volumes on the source VM at snapshot time, so
    /// callers can tell "some volumes excluded" apart from "every volume
    /// excluded, nothing was actually backed up" without re-fetching the VM.
    pub total_volumes: usize,
}

impl SnapshotInfo {
    /// True when every one of the source VM's volumes was excluded -- the
    /// snapshot succeeded in KubeVirt's eyes but captured zero disk data,
    /// only the VM's spec/metadata.
    pub fn captured_no_volumes(&self) -> bool {
        self.total_volumes > 0 && self.excluded_volumes.len() >= self.total_volumes
    }

    /// True when this snapshot holds disk data worth keeping after its VM is
    /// gone. A snapshot that is still in progress is treated as holding data
    /// (its volume counts are not known yet); a finished one holds data when at
    /// least one volume was captured. A config-only snapshot has nothing to
    /// restore without its VM.
    pub fn holds_disk_data(&self) -> bool {
        if !self.ready_to_use {
            return true;
        }
        self.total_volumes > self.excluded_volumes.len()
    }

    pub fn new(
        name: impl Into<String>,
        vm_name: impl Into<String>,
        namespace: impl Into<String>,
    ) -> Self {
        Self {
            name: name.into(),
            vm_name: vm_name.into(),
            namespace: namespace.into(),
            status: SnapshotStatus::Unknown,
            created_at: None,
            completed_at: None,
            description: None,
            size: None,
            labels: HashMap::new(),
            ready_to_use: false,
            error: None,
            excluded_volumes: Vec::new(),
            total_volumes: 0,
        }
    }

    /// Get snapshot age in a human-readable format
    pub fn age(&self) -> String {
        if let Some(created) = self.created_at {
            let duration = Utc::now().signed_duration_since(created);
            let days = duration.num_days();
            let hours = duration.num_hours() % 24;
            let minutes = duration.num_minutes() % 60;

            if days > 0 {
                format!("{}d{}h", days, hours)
            } else if hours > 0 {
                format!("{}h{}m", hours, minutes)
            } else {
                format!("{}m", minutes)
            }
        } else {
            "unknown".to_string()
        }
    }

    /// Get duration to completion
    pub fn duration(&self) -> Option<String> {
        if let (Some(created), Some(completed)) = (self.created_at, self.completed_at) {
            let duration = completed.signed_duration_since(created);
            let seconds = duration.num_seconds();

            if seconds < 60 {
                Some(format!("{}s", seconds))
            } else if seconds < 3600 {
                Some(format!("{}m{}s", seconds / 60, seconds % 60))
            } else {
                Some(format!("{}h{}m", seconds / 3600, (seconds % 3600) / 60))
            }
        } else {
            None
        }
    }
}

/// Restore information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RestoreInfo {
    pub name: String,
    pub snapshot_name: String,
    pub target_vm_name: String,
    pub namespace: String,
    pub status: RestoreStatus,
    pub created_at: Option<DateTime<Utc>>,
    pub completed_at: Option<DateTime<Utc>>,
    pub error: Option<String>,
}

/// Restore status
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum RestoreStatus {
    InProgress,
    Succeeded,
    Failed,
    Unknown,
}

impl std::fmt::Display for RestoreStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            RestoreStatus::InProgress => write!(f, "InProgress"),
            RestoreStatus::Succeeded => write!(f, "Succeeded"),
            RestoreStatus::Failed => write!(f, "Failed"),
            RestoreStatus::Unknown => write!(f, "Unknown"),
        }
    }
}

impl RestoreInfo {
    pub fn new(
        name: impl Into<String>,
        snapshot_name: impl Into<String>,
        target_vm_name: impl Into<String>,
        namespace: impl Into<String>,
    ) -> Self {
        Self {
            name: name.into(),
            snapshot_name: snapshot_name.into(),
            target_vm_name: target_vm_name.into(),
            namespace: namespace.into(),
            status: RestoreStatus::Unknown,
            created_at: None,
            completed_at: None,
            error: None,
        }
    }

    /// Get restore duration
    pub fn duration(&self) -> Option<String> {
        if let (Some(created), Some(completed)) = (self.created_at, self.completed_at) {
            let duration = completed.signed_duration_since(created);
            let seconds = duration.num_seconds();

            if seconds < 60 {
                Some(format!("{}s", seconds))
            } else {
                Some(format!("{}m{}s", seconds / 60, seconds % 60))
            }
        } else {
            None
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_snapshot_info_creation() {
        let info = SnapshotInfo::new("snap-1", "my-vm", "default");
        assert_eq!(info.name, "snap-1");
        assert_eq!(info.vm_name, "my-vm");
        assert_eq!(info.namespace, "default");
        assert_eq!(info.status, SnapshotStatus::Unknown);
        assert!(!info.ready_to_use);
    }

    #[test]
    fn test_restore_info_creation() {
        let info = RestoreInfo::new("restore-1", "snap-1", "restored-vm", "default");
        assert_eq!(info.name, "restore-1");
        assert_eq!(info.snapshot_name, "snap-1");
        assert_eq!(info.target_vm_name, "restored-vm");
        assert_eq!(info.status, RestoreStatus::Unknown);
    }

    #[test]
    fn test_snapshot_status_display() {
        assert_eq!(format!("{}", SnapshotStatus::InProgress), "InProgress");
        assert_eq!(format!("{}", SnapshotStatus::Succeeded), "Succeeded");
        assert_eq!(format!("{}", SnapshotStatus::Failed), "Failed");
    }

    #[test]
    fn test_captured_no_volumes_when_every_volume_excluded() {
        // Regression: a containerDisk+cloud-init VM's snapshot excludes
        // every volume (neither is PVC/DataVolume-backed), so it captured
        // no disk data at all despite KubeVirt reporting it as succeeded.
        let mut info = SnapshotInfo::new("backup-1", "ubuntu-demo", "default");
        info.excluded_volumes = vec!["rootdisk".into(), "cloudinitdisk".into()];
        info.total_volumes = 2;
        assert!(info.captured_no_volumes());
    }

    #[test]
    fn test_captured_no_volumes_false_when_some_volumes_included() {
        let mut info = SnapshotInfo::new("backup-2", "pvc-vm", "default");
        info.excluded_volumes = vec!["cloudinitdisk".into()];
        info.total_volumes = 2; // rootdisk (PVC) + cloudinitdisk (excluded)
        assert!(!info.captured_no_volumes());
    }

    #[test]
    fn test_captured_no_volumes_false_when_status_not_yet_known() {
        // Before KubeVirt populates snapshotVolumes, both fields are their
        // zero values -- must not be misread as "captured nothing".
        let info = SnapshotInfo::new("backup-3", "some-vm", "default");
        assert!(!info.captured_no_volumes());
    }
}
