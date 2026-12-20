// Copyright 2026 Zyvor AI Labs · https://zyvor.dev
// SPDX-License-Identifier: LicenseRef-Zyvor-Production-2.0

// Command handlers - extracted from lib.rs for maintainability
// Each submodule handles a group of related CLI commands.

pub mod adopt;
pub mod api;
pub mod automation;
pub mod backup;
pub mod cloud;
pub mod cost;
pub mod devexp;
pub mod gitops;
pub mod guest;
pub mod images;
pub mod infra;
pub mod mcp;
pub mod multitenancy;
pub mod observability;
pub mod profiles;
pub mod remote;
pub mod security;
pub mod vcenter;
pub mod vm;
