// Copyright 2026 Zyvor AI Labs · https://zyvor.dev
// SPDX-License-Identifier: LicenseRef-Zyvor-Production-2.0
#![no_main]

use libfuzzer_sys::fuzz_target;
use zorvia::autoscaler::telemetry::{parse_bytes, parse_cpu_cores};

// Prometheus text and Kubernetes quantities that guests can influence.
fuzz_target!(|data: &str| {
    let _ = zorvia::kube::prom::parse_prom_text(data);
    for value in [parse_bytes(data), parse_cpu_cores(data)].into_iter().flatten() {
        assert!(value.is_finite() && value >= 0.0);
    }
});
