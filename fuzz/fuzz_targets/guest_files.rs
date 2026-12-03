// Copyright 2026 Zyvor AI Labs · https://zyvor.dev
// SPDX-License-Identifier: LicenseRef-Zyvor-Production-2.0
#![no_main]

use libfuzzer_sys::fuzz_target;
use zorvia::kube::rescue::logic::{redact_text, set_shadow_hash};

// Rescue mode: a guest's /etc/shadow and whatever its tools print.
fuzz_target!(|input: (&str, &str, &str, u8)| {
    let (shadow, user, hash, max) = input;
    if let Ok(updated) = set_shadow_hash(shadow, user, hash) {
        assert_eq!(updated.matches('\n').count(), shadow.matches('\n').count());
    }
    let max = usize::from(max);
    assert!(redact_text(shadow, max).chars().count() <= max + 1);
    let _ = zorvia::commercial::redact::redact_text(shadow);
});
