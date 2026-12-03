// Copyright 2026 Zyvor AI Labs · https://zyvor.dev
// SPDX-License-Identifier: LicenseRef-Zyvor-Production-2.0
#![no_main]

use libfuzzer_sys::fuzz_target;

// A user-supplied VM manifest, as accepted by `change lint` and `/v1/vm-lint`.
fuzz_target!(|data: &str| {
    if let Ok(manifest) = serde_yaml::from_str::<serde_json::Value>(data) {
        let _ = zorvia::gitops::lint::lint_vm(&manifest);
    }
    let _ = zorvia::gitops::drift::DriftEngine::parse_manifest(data);
});
