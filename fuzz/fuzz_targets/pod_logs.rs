// Copyright 2026 Zyvor AI Labs · https://zyvor.dev
// SPDX-License-Identifier: LicenseRef-Zyvor-Production-2.0
#![no_main]

use libfuzzer_sys::fuzz_target;

// Log output of the backup and VM import Job pods.
fuzz_target!(|data: &str| {
    let backup = zorvia::backup::offcluster::parse_agent_logs(data);
    if let Some((percent, _)) = backup.progress {
        assert!(percent <= 100);
    }
    let _ = zorvia::migration_import::parse_h2kvm_logs(data);
});
