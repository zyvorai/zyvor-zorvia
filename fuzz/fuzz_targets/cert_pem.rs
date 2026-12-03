// Copyright 2026 Zyvor AI Labs · https://zyvor.dev
// SPDX-License-Identifier: LicenseRef-Zyvor-Production-2.0
#![no_main]

use libfuzzer_sys::fuzz_target;

// PEM certificates uploaded by users or read from cluster Secrets.
fuzz_target!(|data: &[u8]| {
    if let Ok(certs) = zorvia::certs::inspect::parse_pem(data, chrono::DateTime::UNIX_EPOCH) {
        assert!(!certs.is_empty());
    }
});
