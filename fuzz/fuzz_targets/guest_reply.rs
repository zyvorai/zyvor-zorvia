// Copyright 2026 Zyvor AI Labs · https://zyvor.dev
// SPDX-License-Identifier: LicenseRef-Zyvor-Production-2.0
#![no_main]

use libfuzzer_sys::fuzz_target;

// What a guest agent sends back, as relayed by `virsh qemu-agent-command`.
fuzz_target!(|data: &str| {
    let _ = zorvia::guest_rpc::parse_reply(data);
});
