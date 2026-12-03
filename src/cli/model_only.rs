// Copyright 2026 Zyvor AI Labs · https://zyvor.dev
// SPDX-License-Identifier: LicenseRef-Zyvor-Production-2.0

//! Commands that exercise internal models only. They print sample or locally
//! stored data and report success without reading or changing a cluster or a
//! Zorvia server, so each run says so on stderr (stdout stays parseable).

use super::{ApiCommands, AutomationCommands, BackupCommands, Commands, CostCommands};
use super::{
    HaCommands, NetworkCommands, ObservabilityCommands, SecurityCommands, TenancyCommands,
};

pub const NOTICE: &str = "warning: this command is model only: it did not read or change your \
cluster or a Zorvia server, and what it shows is sample or local data (docs/FEATURE_MATURITY.md)";

pub fn is_model_only(command: &Commands) -> bool {
    match command {
        Commands::Automation(c) => !matches!(
            c,
            // Listed so that a new subcommand needs a decision here.
            AutomationCommands::AutomationList { .. }
        ),
        Commands::Tenancy(c) => !matches!(c, TenancyCommands::QuotasCreate { .. }),
        Commands::Security(c) => matches!(
            c,
            SecurityCommands::SecurityScan { .. }
                | SecurityCommands::SecurityAssess { .. }
                | SecurityCommands::SecurityHarden { .. }
                | SecurityCommands::AuditGet { .. }
        ),
        Commands::Cost(c) => !matches!(
            c,
            CostCommands::CostAnalyze { .. } | CostCommands::CostSummary { .. }
        ),
        Commands::Observability(c) => !matches!(
            c,
            ObservabilityCommands::MetricsCollect { .. }
                | ObservabilityCommands::HealthCheck { .. }
                | ObservabilityCommands::AlertsList { .. }
                | ObservabilityCommands::AlertsCreate { .. }
        ),
        Commands::Backup(c) => matches!(
            c,
            BackupCommands::BackupGet { .. }
                | BackupCommands::BackupScheduleCreate { .. }
                | BackupCommands::RecoveryPlan { .. }
        ),
        Commands::Api(c) => matches!(
            c,
            ApiCommands::ApiKeyList { .. }
                | ApiCommands::ApiKeyCreate { .. }
                | ApiCommands::ApiKeyDelete { .. }
        ),
        Commands::Network(c) => matches!(c, NetworkCommands::NetworkPolicy { .. }),
        Commands::Ha(c) => matches!(c, HaCommands::HAStatus { .. }),
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cli::Cli;
    use clap::Parser;

    fn model_only(line: &str) -> bool {
        let cli = Cli::try_parse_from(line.split_whitespace()).expect(line);
        is_model_only(&cli.command)
    }

    #[test]
    fn commands_that_fabricate_results_are_marked() {
        for line in [
            "zorvia security security-scan web",
            "zorvia security security-harden web",
            "zorvia cost cost-optimize",
            "zorvia automation automation-run demo",
            "zorvia tenancy tenants-delete demo --yes",
            "zorvia observability event-recent",
            "zorvia api api-key-delete k --yes",
        ] {
            assert!(model_only(line), "{line}");
        }
    }

    #[test]
    fn commands_that_reach_the_cluster_are_not_marked() {
        for line in [
            "zorvia vm list",
            "zorvia security compliance-check web",
            "zorvia cost cost-summary",
            "zorvia tenancy quotas-create q --namespace default",
            "zorvia observability metrics-collect web",
            "zorvia backup backup-create web",
        ] {
            assert!(!model_only(line), "{line}");
        }
    }
}
