// Copyright 2026 Zyvor AI Labs · https://zyvor.dev
// SPDX-License-Identifier: LicenseRef-Zyvor-Production-2.0

pub mod model_only;

use clap::builder::styling::{AnsiColor, Styles};
use clap::{Args, Parser, Subcommand};

/// Colored `--help`/`--version`/error styling, matching the palette
/// `tui::colors::cli` already uses for the rest of the CLI's output
/// (magenta headers, green literals, cyan placeholders).
fn styles() -> Styles {
    Styles::styled()
        .header(AnsiColor::Magenta.on_default().bold())
        .usage(AnsiColor::Magenta.on_default().bold())
        .literal(AnsiColor::Green.on_default().bold())
        .placeholder(AnsiColor::Cyan.on_default())
        .error(AnsiColor::Red.on_default().bold())
        .valid(AnsiColor::Green.on_default())
        .invalid(AnsiColor::Yellow.on_default())
}

#[derive(Parser, Debug)]
#[command(name = "zorvia")]
#[command(about = "Craft VMs for KubeVirt with Rust power!", long_about = None)]
#[command(version)]
#[command(styles = styles())]
pub struct Cli {
    /// Kubernetes namespace
    #[arg(long, default_value = "default", env = "ZORVIA_NAMESPACE")]
    pub namespace: String,

    /// Path to kubeconfig file
    #[arg(long, env = "KUBECONFIG")]
    pub kubeconfig: Option<String>,

    /// Path to config file (default: ~/.config/zorvia/config.toml)
    #[arg(long, env = "ZORVIA_CONFIG")]
    pub config: Option<String>,

    /// Enable verbose logging
    #[arg(short, long, global = true)]
    pub verbose: bool,

    #[command(subcommand)]
    pub command: Box<Commands>,
}

#[derive(Subcommand, Debug)]
pub enum Commands {
    /// VM lifecycle: create, list, inspect, and control virtual machines
    #[command(subcommand)]
    Vm(VmCommands),

    /// OS templates and config generation
    #[command(subcommand)]
    Template(TemplateCommands),

    /// Reusable VM configuration profiles
    #[command(subcommand)]
    Profile(ProfileCommands),

    /// Multi-VM blueprints and deployment
    #[command(subcommand)]
    Blueprint(BlueprintCommands),

    /// Health checks and recommendations
    #[command(subcommand)]
    Advisor(AdvisorCommands),

    /// VM disk snapshots
    #[command(subcommand)]
    Snapshot(SnapshotCommands),

    /// Live resource monitoring
    #[command(subcommand)]
    Monitor(MonitorCommands),

    /// Disk management
    #[command(subcommand)]
    Disk(DiskCommands),

    /// Networking
    #[command(subcommand)]
    Network(NetworkCommands),

    /// VM live migration
    #[command(subcommand)]
    Migration(MigrationCommands),

    /// High availability and node evacuation
    #[command(subcommand)]
    Ha(HaCommands),

    /// Backup, restore, and disaster recovery
    #[command(subcommand)]
    Backup(BackupCommands),

    /// Security scanning, compliance, and audit
    #[command(subcommand)]
    Security(SecurityCommands),

    /// Cost analysis, budgets, and optimization
    #[command(subcommand)]
    Cost(CostCommands),

    /// Automation, workflows, and schedules
    #[command(subcommand)]
    Automation(AutomationCommands),

    /// Logs, metrics, alerts, and insights
    #[command(subcommand)]
    Observability(ObservabilityCommands),

    /// Multi-tenancy: tenants, users, roles, quotas, groups
    #[command(subcommand)]
    Tenancy(TenancyCommands),

    /// Inventory, tags, attributes, and activity
    #[command(subcommand)]
    Inventory(InventoryCommands),

    /// Maintenance mode
    #[command(subcommand)]
    Maintenance(MaintenanceCommands),

    /// Placement advice and rebalancing
    #[command(subcommand)]
    Placement(PlacementCommands),

    /// Developer tooling
    #[command(subcommand)]
    Dev(DevCommands),

    /// Drift detection and change planning
    #[command(subcommand)]
    Change(ChangeCommands),

    /// Guest agent insight and image readiness
    #[command(subcommand)]
    Guest(GuestCommands),

    /// API server, keys, webhooks, and TUI
    #[command(subcommand)]
    Api(ApiCommands),

    /// Disaster-recovery pairs, via the REST API (Experimental)
    Dr {
        #[command(flatten)]
        remote: RemoteArgs,
        #[command(subcommand)]
        cmd: DrCommands,
    },

    /// Volume encryption, via the REST API (Experimental)
    Volume {
        #[command(flatten)]
        remote: RemoteArgs,
        #[command(subcommand)]
        cmd: VolumeCommands,
    },

    /// Certificate inventory, expiry alerts and cert-manager renewal, via the REST API (Experimental)
    Certs {
        #[command(flatten)]
        remote: RemoteArgs,
        #[command(subcommand)]
        cmd: CertsCommands,
    },

    /// Offline guest-disk rescue operations, via the REST API (Experimental)
    Rescue {
        #[command(flatten)]
        remote: RemoteArgs,
        #[command(subcommand)]
        cmd: RescueCommands,
    },

    /// Autoscaler loop status and recent decisions, via the REST API (Experimental, read-only)
    Autoscaler {
        #[command(flatten)]
        remote: RemoteArgs,
        #[command(subcommand)]
        cmd: AutoscalerCommands,
    },

    /// MCP server for AI assistants: a stdio bridge to a Zorvia API (see docs/MCP.md)
    Mcp {
        /// Base URL of the Zorvia API, e.g. https://zorvia.example.com:30152
        #[arg(long, env = "ZORVIA_URL")]
        url: String,

        /// API token or key sent as `x-api-key` (prefer the environment variable)
        #[arg(long, env = "ZORVIA_TOKEN", hide_env_values = true)]
        token: String,

        /// Accept an untrusted TLS certificate (lab clusters with a self-signed cert)
        #[arg(long)]
        insecure: bool,

        /// PEM file with the CA certificate that signed the server's certificate
        #[arg(long)]
        ca_cert: Option<String>,
    },

    /// Zorvia's own CLI configuration file
    #[command(subcommand)]
    Config(ConfigCommands),

    /// Initialize a new zorvia project
    Init {
        /// Project name
        name: String,

        /// Project type (basic, dev, prod, microservices, data-pipeline)
        #[arg(short, long, default_value = "basic")]
        project_type: String,

        /// Target directory
        #[arg(short, long)]
        directory: Option<String>,

        /// Default namespace
        #[arg(long)]
        namespace: Option<String>,

        /// Skip example files
        #[arg(long)]
        no_examples: bool,

        /// Include CI/CD configuration
        #[arg(long)]
        ci: bool,

        /// Skip git initialization
        #[arg(long)]
        no_git: bool,
    },

    /// Show environment and version information
    Info {
        /// Show detailed information
        #[arg(short, long)]
        detailed: bool,

        /// Run diagnostics
        #[arg(long)]
        diagnostics: bool,

        /// Output format (text, yaml, json)
        #[arg(short, long, default_value = "text")]
        output: String,
    },

    /// Read-only report on the VMs Zorvia can see and what it manages today
    Adopt {
        /// Report on all namespaces
        #[arg(short = 'A', long)]
        all_namespaces: bool,
        /// Output format (table, yaml, json)
        #[arg(short, long, default_value = "table")]
        output: String,
    },

    /// Build a cluster on AWS, Azure or Google Cloud and run Zorvia on it
    #[command(subcommand)]
    Cloud(CloudCommands),

    /// List all commands grouped by category
    #[command(name = "commands")]
    CommandList,
}

#[derive(Subcommand, Debug)]
pub enum VmCommands {
    /// Create a new VM
    Create {
        /// VM name
        name: String,

        /// Use a template (ubuntu, centos, fedora, debian, rhel, windows)
        #[arg(short, long)]
        template: Option<String>,

        /// Load configuration from file
        #[arg(short, long)]
        from_file: Option<String>,

        /// Number of CPU cores
        #[arg(long)]
        cpus: Option<u32>,

        /// Memory size (e.g., 4Gi, 8Gi)
        #[arg(long)]
        memory: Option<String>,

        /// Disk size (e.g., 20Gi, 40Gi)
        #[arg(long)]
        disk_size: Option<String>,

        /// Storage class for disks
        #[arg(long)]
        storage_class: Option<String>,

        /// Container disk image
        #[arg(long)]
        container_disk: Option<String>,

        /// Cloud-init user data file
        #[arg(long)]
        cloud_init: Option<String>,

        /// Dry run (don't create, just show manifest)
        #[arg(long)]
        dry_run: bool,

        /// Output format (yaml, json)
        #[arg(short, long, default_value = "yaml")]
        output: String,
    },

    /// List VMs in the namespace
    List {
        /// Show all namespaces
        #[arg(short = 'A', long)]
        all_namespaces: bool,

        /// Output format (table, yaml, json)
        #[arg(short, long, default_value = "table")]
        output: String,
    },

    /// Get details of a VM
    Get {
        /// VM name
        name: String,

        /// Output format (yaml, json)
        #[arg(short, long, default_value = "yaml")]
        output: String,
    },

    /// Delete a VM
    Delete {
        /// VM name
        name: String,

        /// Skip confirmation
        #[arg(short, long)]
        yes: bool,
    },

    /// Start a VM
    Start {
        /// VM name
        name: String,
    },

    /// Stop a VM
    Stop {
        /// VM name
        name: String,
    },

    /// Restart a VM
    Restart {
        /// VM name
        name: String,
    },

    /// Pause a running VM (KubeVirt VMI pause)
    Pause {
        /// VM name
        name: String,
    },

    /// Resume a paused VM
    Resume {
        /// VM name
        name: String,
    },

    /// Attach to a VM's serial console
    Console {
        /// VM name
        name: String,
    },

    /// SSH into a running VM
    Ssh {
        /// VM name
        name: String,
        /// SSH user (default: root)
        #[arg(long, default_value = "root")]
        user: String,
    },

    /// Open VNC console for a VM
    Vnc {
        /// VM name
        name: String,
    },

    /// Stream logs from a VM's virt-launcher pod
    Logs {
        /// VM name
        name: String,
        /// Follow log output
        #[arg(short, long)]
        follow: bool,
        /// Number of lines to show
        #[arg(long, default_value = "100")]
        tail: u32,
    },

    /// Show platform status (Cilium-style) or detailed VM status
    Status {
        /// VM name (omit for cluster/platform status)
        name: Option<String>,

        /// Watch mode - continuously update status (VM mode)
        #[arg(short, long)]
        watch: bool,

        /// Update interval in seconds (for watch mode)
        #[arg(long, default_value = "3")]
        interval: u64,

        /// Output format: summary or json (platform status)
        #[arg(short = 'o', long, default_value = "summary")]
        output: String,

        /// Wait for platform status to report success
        #[arg(long)]
        wait: bool,

        /// Maximum time to wait for status
        #[arg(long, default_value = "5m", value_parser = parse_duration_arg)]
        wait_duration: std::time::Duration,

        /// Refresh status in place while waiting (platform status)
        #[arg(long, default_value_t = true, action = clap::ArgAction::Set)]
        interactive: bool,
    },

    /// Clone an existing VM
    Clone {
        /// Source VM name
        source: String,

        /// New VM name
        target: String,

        /// Start the cloned VM immediately
        #[arg(long)]
        start: bool,
    },

    /// Show resource usage summary
    Resources {
        /// Show all namespaces
        #[arg(short = 'A', long)]
        all_namespaces: bool,

        /// Sort by (name, cpu, memory)
        #[arg(long, default_value = "name")]
        sort_by: String,
    },

    /// Export VM configuration
    Export {
        /// VM name
        name: String,

        /// Output file (defaults to stdout)
        #[arg(short, long)]
        output: Option<String>,

        /// Export as KubeVirt manifest
        #[arg(long)]
        kubevirt: bool,
    },

    /// Interactive VM creation wizard
    Wizard {
        /// VM name (optional, will prompt if not provided)
        name: Option<String>,
    },

    /// Create multiple VMs from a batch configuration file
    Batch {
        /// Path to batch configuration file (YAML/JSON)
        file: String,

        /// Namespace override for all VMs
        #[arg(short, long)]
        namespace: Option<String>,

        /// Dry run - show what would be created
        #[arg(long)]
        dry_run: bool,

        /// Continue on errors instead of stopping
        #[arg(long)]
        continue_on_error: bool,
    },
}

#[derive(Subcommand, Debug)]
pub enum TemplateCommands {
    /// Generate a VM manifest without creating it
    Generate {
        /// VM name
        name: String,

        /// Use a template
        #[arg(short, long)]
        template: Option<String>,

        /// Load configuration from file
        #[arg(short, long)]
        from_file: Option<String>,

        /// Number of CPU cores
        #[arg(long)]
        cpus: Option<u32>,

        /// Memory size
        #[arg(long)]
        memory: Option<String>,

        /// Disk size
        #[arg(long)]
        disk_size: Option<String>,

        /// Output file (defaults to stdout)
        #[arg(short, long)]
        output: Option<String>,

        /// Output format (yaml, json)
        #[arg(long, default_value = "yaml")]
        format: String,

        /// Generate KubeVirt VirtualMachine CRD instead of VMConfig
        #[arg(long)]
        kubevirt: bool,
    },

    /// List available templates
    Templates,

    /// List the disk image catalog (blank disks + quay.io containerdisks)
    Images {
        /// Output format (table, json, yaml)
        #[arg(short, long, default_value = "table")]
        output: String,
    },

    /// Show template details
    #[command(name = "show")]
    Template {
        /// Template name
        name: String,

        /// Output format (yaml, json)
        #[arg(short, long, default_value = "yaml")]
        output: String,
    },

    /// Validate a VM configuration file
    Validate {
        /// Path to configuration file
        file: String,
    },
}

#[derive(Subcommand, Debug)]
pub enum ProfileCommands {
    // ========== INNOVATIVE FEATURES ==========
    /// List VM resource profiles (dev, prod, high-perf, etc.)
    Profiles {
        /// Show detailed information
        #[arg(short, long)]
        details: bool,
    },

    /// Show specific profile details
    #[command(name = "show")]
    Profile {
        /// Profile name
        name: String,

        /// Output format (yaml, json)
        #[arg(short, long, default_value = "yaml")]
        output: String,
    },

    /// Create a custom profile
    ProfileCreate {
        /// Profile name (lowercase alphanumeric with hyphens)
        name: String,

        /// CPU cores
        #[arg(long)]
        cpus: u32,

        /// CPU sockets
        #[arg(long, default_value = "1")]
        sockets: u32,

        /// CPU threads per core
        #[arg(long, default_value = "1")]
        threads: u32,

        /// Memory (e.g., 4Gi, 512Mi, 16G)
        #[arg(long)]
        memory: String,

        /// Disk size (e.g., 10Gi, 500G)
        #[arg(long)]
        disk_size: String,

        /// Profile description
        #[arg(long)]
        description: Option<String>,

        /// Use cases (comma-separated)
        #[arg(long)]
        use_cases: Option<String>,

        /// Recommended OS templates (comma-separated)
        #[arg(long)]
        recommended_os: Option<String>,

        /// Load profile from YAML file
        #[arg(long, conflicts_with_all = &["cpus", "memory", "disk_size"])]
        from_file: Option<String>,
    },

    /// Edit a custom profile
    ProfileEdit {
        /// Profile name
        name: String,

        /// CPU cores
        #[arg(long)]
        cpus: Option<u32>,

        /// CPU sockets
        #[arg(long)]
        sockets: Option<u32>,

        /// CPU threads per core
        #[arg(long)]
        threads: Option<u32>,

        /// Memory (e.g., 4Gi, 512Mi, 16G)
        #[arg(long)]
        memory: Option<String>,

        /// Disk size (e.g., 10Gi, 500G)
        #[arg(long)]
        disk_size: Option<String>,

        /// Profile description
        #[arg(long)]
        description: Option<String>,

        /// Use cases (comma-separated)
        #[arg(long)]
        use_cases: Option<String>,

        /// Recommended OS templates (comma-separated)
        #[arg(long)]
        recommended_os: Option<String>,
    },

    /// Delete a custom profile
    ProfileDelete {
        /// Profile name
        name: String,

        /// Skip confirmation prompt
        #[arg(short, long)]
        yes: bool,
    },
}

#[derive(Subcommand, Debug)]
pub enum BlueprintCommands {
    /// List multi-VM blueprints (LAMP, Kubernetes, 3-tier, etc.)
    Blueprints {
        /// Filter by tag
        #[arg(short, long)]
        tag: Option<String>,

        /// Show detailed information
        #[arg(short, long)]
        details: bool,
    },

    /// Show specific blueprint details
    #[command(name = "show")]
    Blueprint {
        /// Blueprint name
        name: String,

        /// Output format (yaml, json)
        #[arg(short, long, default_value = "yaml")]
        output: String,
    },

    /// Deploy a multi-VM blueprint
    Deploy {
        /// Blueprint name
        blueprint: String,

        /// Name prefix for VMs (default: blueprint name)
        #[arg(short, long)]
        prefix: Option<String>,

        /// Start VMs after creation
        #[arg(long)]
        start: bool,

        /// Dry run - show what would be created
        #[arg(long)]
        dry_run: bool,
    },

    /// Create a custom blueprint
    BlueprintCreate {
        /// Blueprint name (lowercase alphanumeric with hyphens)
        name: String,

        /// Load blueprint from YAML file
        #[arg(long)]
        from_file: String,

        /// Blueprint description
        #[arg(long)]
        description: Option<String>,
    },

    /// Edit a custom blueprint
    BlueprintEdit {
        /// Blueprint name
        name: String,

        /// Blueprint description
        #[arg(long)]
        description: Option<String>,
    },

    /// Delete a custom blueprint
    BlueprintDelete {
        /// Blueprint name
        name: String,

        /// Skip confirmation prompt
        #[arg(short, long)]
        yes: bool,
    },

    /// Validate a blueprint file
    BlueprintValidate {
        /// Path to blueprint YAML file
        file: String,

        /// Show detailed validation report
        #[arg(short, long)]
        detailed: bool,
    },
}

#[derive(Subcommand, Debug)]
pub enum AdvisorCommands {
    /// Run health check on a VM configuration or running VM
    Health {
        /// VM name (for running VM) or config file path
        target: String,

        /// Show detailed checks
        #[arg(short, long)]
        detailed: bool,
    },

    /// Get resource recommendations for a workload
    Recommend {
        /// Workload type (web, database, cache, ci, etc.)
        workload: String,

        /// Show alternative profiles
        #[arg(short, long)]
        alternatives: bool,
    },
}

#[derive(Subcommand, Debug)]
pub enum SnapshotCommands {
    // ========== VM SNAPSHOTS & BACKUP ==========
    /// Create a VM snapshot
    SnapshotCreate {
        /// VM name
        vm: String,

        /// Snapshot name (optional, auto-generated if not provided)
        #[arg(short, long)]
        name: Option<String>,

        /// Description of the snapshot
        #[arg(short, long)]
        description: Option<String>,
    },

    /// List snapshots
    SnapshotList {
        /// VM name (optional, shows all snapshots if not provided)
        vm: Option<String>,

        /// Show all namespaces
        #[arg(short = 'A', long)]
        all_namespaces: bool,

        /// Output format (table, yaml, json)
        #[arg(short, long, default_value = "table")]
        output: String,
    },

    /// Show snapshot details
    SnapshotGet {
        /// Snapshot name
        name: String,

        /// Output format (yaml, json)
        #[arg(short, long, default_value = "yaml")]
        output: String,
    },

    /// Delete a snapshot
    SnapshotDelete {
        /// Snapshot name
        name: String,

        /// Skip confirmation
        #[arg(short, long)]
        yes: bool,
    },

    /// Restore VM from snapshot
    SnapshotRestore {
        /// Snapshot name
        snapshot: String,

        /// Target VM name (if different from original)
        #[arg(short, long)]
        target: Option<String>,

        /// Restore in-place (overwrite existing VM)
        #[arg(long)]
        in_place: bool,

        /// Start VM after restore
        #[arg(long)]
        start: bool,
    },
}

#[derive(Subcommand, Debug)]
pub enum MonitorCommands {
    // ========== PERFORMANCE MONITORING ==========
    /// Show live performance monitoring for a VM
    MonitorLive {
        /// VM name
        vm: String,

        /// Update interval in seconds
        #[arg(short, long, default_value = "5")]
        interval: u64,
    },

    /// Get performance statistics for a VM
    MonitorStats {
        /// VM name
        vm: String,

        /// Time period (5m, 15m, 1h, 6h, 24h, 7d)
        #[arg(short, long, default_value = "1h")]
        period: String,

        /// Output format (table, json, yaml, summary)
        #[arg(short, long, default_value = "table")]
        output: String,
    },

    /// Compare performance of multiple VMs
    MonitorCompare {
        /// VM names to compare
        vms: Vec<String>,

        /// Output format (table, json, yaml)
        #[arg(short, long, default_value = "table")]
        output: String,
    },

    /// Show top VMs by resource usage
    MonitorTop {
        /// Show all namespaces
        #[arg(short = 'A', long)]
        all_namespaces: bool,

        /// Sort by (cpu, memory, disk, score)
        #[arg(long, default_value = "score")]
        sort_by: String,

        /// Number of VMs to show
        #[arg(short, long, default_value = "10")]
        limit: usize,
    },
}

#[derive(Subcommand, Debug)]
pub enum DiskCommands {
    // ========== DISK MANAGEMENT ==========
    /// Expand VM disk size
    DiskExpand {
        /// VM name
        vm: String,

        /// Disk name
        disk: String,

        /// New size (e.g., 100Gi)
        size: String,

        /// PVC name (if different from disk name)
        #[arg(long)]
        pvc: Option<String>,

        /// Show expansion plan without executing
        #[arg(long)]
        plan: bool,
    },

    /// Check disk health for a VM
    DiskHealth {
        /// VM name
        vm: String,

        /// Show detailed disk information
        #[arg(short, long)]
        detailed: bool,
    },

    /// Generate filesystem expansion script
    DiskScript {
        /// Filesystem type (ext4, xfs, lvm, lvm-xfs, btrfs)
        #[arg(short, long, default_value = "lvm")]
        filesystem: String,

        /// Device path (e.g., /dev/vda)
        #[arg(short, long, default_value = "/dev/vda")]
        device: String,

        /// Output file (defaults to stdout)
        #[arg(short, long)]
        output: Option<String>,

        /// Generate dry-run script
        #[arg(long)]
        dry_run: bool,
    },

    /// Get disk usage statistics for VMs
    DiskUsage {
        /// VM name (optional, shows all VMs if not provided)
        vm: Option<String>,

        /// Sort by (name, usage, size, available)
        #[arg(long, default_value = "usage")]
        sort_by: String,

        /// Output format (table, json, yaml)
        #[arg(short, long, default_value = "table")]
        output: String,
    },
}

#[derive(Subcommand, Debug)]
pub enum NetworkCommands {
    // ========== NETWORK MANAGEMENT ==========
    /// List network interfaces for a VM
    NetworkList {
        /// VM name
        vm: String,

        /// Output format (table, yaml, json)
        #[arg(short, long, default_value = "table")]
        output: String,
    },

    /// Show network interface details
    NetworkGet {
        /// VM name
        vm: String,

        /// Interface name
        interface: String,

        /// Output format (yaml, json)
        #[arg(short, long, default_value = "yaml")]
        output: String,
    },

    /// Monitor network bandwidth for a VM
    NetworkBandwidth {
        /// VM name
        vm: String,

        /// Interface name (optional, shows all if not provided)
        #[arg(short, long)]
        interface: Option<String>,

        /// Watch mode - continuously update
        #[arg(short, long)]
        watch: bool,

        /// Update interval in seconds (for watch mode)
        #[arg(long, default_value = "5")]
        interval: u64,
    },

    /// Show network traffic analysis
    NetworkTraffic {
        /// VM name
        vm: String,

        /// Interface name
        #[arg(short, long)]
        interface: Option<String>,

        /// Time period (5m, 15m, 1h, 6h)
        #[arg(short, long, default_value = "15m")]
        period: String,

        /// Show top N talkers
        #[arg(long, default_value = "10")]
        top: usize,

        /// Output format (table, json, yaml)
        #[arg(short, long, default_value = "table")]
        output: String,
    },

    /// List network policies
    NetworkPolicies {
        /// Show all namespaces
        #[arg(short = 'A', long)]
        all_namespaces: bool,

        /// Output format (table, yaml, json)
        #[arg(short, long, default_value = "table")]
        output: String,
    },

    /// Show network policy details
    NetworkPolicy {
        /// Policy name
        name: String,

        /// Output format (yaml, json)
        #[arg(short, long, default_value = "yaml")]
        output: String,
    },
}

#[derive(Subcommand, Debug)]
pub enum MigrationCommands {
    // ========== VM MIGRATION & HIGH AVAILABILITY ==========
    /// Migrate a VM to another node
    Migrate {
        /// VM name
        vm: String,

        /// Target node (auto-select if not specified)
        #[arg(short, long)]
        target_node: Option<String>,

        /// Migration type (live, offline, post-copy)
        #[arg(long, default_value = "live")]
        migration_type: String,

        /// Show migration plan without executing
        #[arg(long)]
        plan: bool,
    },

    /// Show migration status
    MigrationStatus {
        /// VM name
        vm: String,

        /// Watch mode - continuously update status
        #[arg(short, long)]
        watch: bool,

        /// Update interval in seconds (for watch mode)
        #[arg(long, default_value = "5")]
        interval: u64,
    },

    /// List migrations
    MigrationList {
        /// Show all namespaces
        #[arg(short = 'A', long)]
        all_namespaces: bool,

        /// Filter by state (running, succeeded, failed)
        #[arg(long)]
        state: Option<String>,

        /// Output format (table, yaml, json)
        #[arg(short, long, default_value = "table")]
        output: String,
    },
}

#[derive(Subcommand, Debug)]
pub enum HaCommands {
    /// Configure VM high availability
    HAConfig {
        /// VM name
        vm: String,

        /// Enable HA
        #[arg(long)]
        enable: bool,

        /// Disable HA
        #[arg(long)]
        disable: bool,

        /// HA priority (critical, high, normal, low)
        #[arg(long)]
        priority: Option<String>,

        /// Eviction strategy (live-migrate, shutdown, none)
        #[arg(long)]
        eviction_strategy: Option<String>,
    },

    /// Show VM HA status
    HAStatus {
        /// VM name
        vm: String,

        /// Output format (yaml, json)
        #[arg(short, long, default_value = "yaml")]
        output: String,
    },

    /// Evacuate/drain a node
    EvacuateNode {
        /// Node name
        node: String,

        /// Reason for evacuation
        #[arg(short, long)]
        reason: Option<String>,

        /// Max parallel migrations
        #[arg(long, default_value = "2")]
        max_parallel: u32,

        /// Timeout in seconds
        #[arg(long, default_value = "3600")]
        timeout: u64,

        /// Force evacuation
        #[arg(long)]
        force: bool,

        /// Show evacuation plan without executing
        #[arg(long)]
        plan: bool,
    },

    /// Show node evacuation status
    EvacuationStatus {
        /// Node name
        node: String,

        /// Watch mode - continuously update status
        #[arg(short, long)]
        watch: bool,
    },
}

#[derive(Subcommand, Debug)]
pub enum BackupCommands {
    // ========== BACKUP & DISASTER RECOVERY ==========
    /// Create a VM backup
    BackupCreate {
        /// VM name
        vm: String,

        /// Backup name (auto-generated if not specified)
        #[arg(short, long)]
        name: Option<String>,

        /// Backup type (full, incremental, differential)
        #[arg(long, default_value = "full")]
        backup_type: String,

        /// Compression type (gzip, zstd, lz4, none)
        #[arg(long, default_value = "gzip")]
        compression: String,

        /// Disable encryption
        #[arg(long)]
        no_encryption: bool,
    },

    /// List backups
    BackupList {
        /// VM name (optional, shows all if not specified)
        vm: Option<String>,

        /// Output format (table, yaml, json)
        #[arg(short, long, default_value = "table")]
        output: String,
    },

    /// Show backup details
    BackupGet {
        /// Backup name
        name: String,

        /// Output format (yaml, json)
        #[arg(short, long, default_value = "yaml")]
        output: String,
    },

    /// Delete a backup
    BackupDelete {
        /// Backup name
        name: String,

        /// Skip confirmation
        #[arg(short, long)]
        yes: bool,
    },

    /// Restore VM from backup
    BackupRestore {
        /// Backup name
        backup: String,

        /// Target VM name (defaults to original)
        #[arg(short, long)]
        target: Option<String>,

        /// Start VM after restore
        #[arg(long)]
        start: bool,
    },

    /// Verify backup integrity
    BackupVerify {
        /// Backup name
        name: String,

        /// Verification type (quick, standard, full)
        #[arg(long, default_value = "standard")]
        verification_type: String,
    },

    /// List backup schedules
    BackupSchedules {
        /// Output format (table, yaml, json)
        #[arg(short, long, default_value = "table")]
        output: String,
    },

    /// Create backup schedule
    BackupScheduleCreate {
        /// Schedule name
        name: String,

        /// Schedule type (hourly, daily, weekly, monthly)
        #[arg(long)]
        schedule: String,

        /// VM selector (all, or specific VM name)
        #[arg(long)]
        vm: Option<String>,
    },

    /// Show disaster recovery plan
    RecoveryPlan {
        /// Plan name
        name: String,

        /// Output format (yaml, json)
        #[arg(short, long, default_value = "yaml")]
        output: String,
    },

    /// Execute disaster recovery
    RecoveryExecute {
        /// Plan name
        plan: String,

        /// Dry run - show what would be done
        #[arg(long)]
        dry_run: bool,
    },
}

#[derive(Subcommand, Debug)]
pub enum SecurityCommands {
    // ========== SECURITY & COMPLIANCE ==========
    /// Scan VM for security vulnerabilities
    SecurityScan {
        /// VM name
        vm: String,

        /// Scan type (quick, standard, deep, compliance)
        #[arg(long, default_value = "standard")]
        scan_type: String,

        /// Include container scanning
        #[arg(long)]
        containers: bool,

        /// Output format (table, json, yaml)
        #[arg(short, long, default_value = "table")]
        output: String,
    },

    /// Show security assessment for a VM
    SecurityAssess {
        /// VM name
        vm: String,

        /// Output format (yaml, json)
        #[arg(short, long, default_value = "yaml")]
        output: String,
    },

    /// Apply security hardening profile
    SecurityHarden {
        /// VM name
        vm: String,

        /// Hardening profile (cis, stig, pci-dss, nist, custom)
        #[arg(short, long, default_value = "cis")]
        profile: String,

        /// Verify only, don't apply changes
        #[arg(long)]
        verify_only: bool,
    },

    /// List hardening profiles
    SecurityProfiles {
        /// Show detailed information
        #[arg(short, long)]
        details: bool,
    },

    /// Run compliance check
    ComplianceCheck {
        /// VM name
        vm: String,

        /// Compliance framework (pci-dss, hipaa, soc2, iso27001, gdpr, nist, cis)
        #[arg(short, long, default_value = "pci-dss")]
        framework: String,

        /// Output format (table, yaml, json)
        #[arg(short, long, default_value = "table")]
        output: String,
    },

    /// Show compliance report
    ComplianceReport {
        /// VM name
        vm: String,

        /// Report ID (optional, shows latest if not provided)
        #[arg(short, long)]
        report_id: Option<String>,

        /// Output format (yaml, json)
        #[arg(short, long, default_value = "yaml")]
        output: String,
    },

    /// List audit events
    AuditList {
        /// VM name (optional, shows all if not provided)
        vm: Option<String>,

        /// Event type filter
        #[arg(long)]
        event_type: Option<String>,

        /// Severity filter (critical, high, medium, low, info)
        #[arg(long)]
        severity: Option<String>,

        /// Show only security events
        #[arg(long)]
        security_only: bool,

        /// Output format (table, yaml, json)
        #[arg(short, long, default_value = "table")]
        output: String,
    },

    /// Show audit log details
    AuditGet {
        /// Log ID
        log_id: String,

        /// Output format (yaml, json)
        #[arg(short, long, default_value = "yaml")]
        output: String,
    },

    /// Show audit statistics
    AuditStats {
        /// VM name (optional, shows all if not provided)
        vm: Option<String>,

        /// Time period (24h, 7d, 30d, 90d)
        #[arg(short, long, default_value = "7d")]
        period: String,

        /// Output format (table, json, yaml)
        #[arg(short, long, default_value = "table")]
        output: String,
    },
}

#[derive(Subcommand, Debug)]
pub enum CostCommands {
    // ========== COST MANAGEMENT & OPTIMIZATION ==========
    /// Show VM cost analysis
    CostAnalyze {
        /// VM name (optional, shows all if not provided)
        vm: Option<String>,

        /// Time period (7d, 30d, 90d, 180d, 365d)
        #[arg(short, long, default_value = "30d")]
        period: String,

        /// Output format (table, yaml, json)
        #[arg(short, long, default_value = "table")]
        output: String,
    },

    /// Show cost summary
    CostSummary {
        /// Namespace filter
        #[arg(short, long)]
        namespace: Option<String>,

        /// Time period (7d, 30d, 90d, 180d, 365d)
        #[arg(short, long, default_value = "30d")]
        period: String,

        /// Group by (namespace, team, project)
        #[arg(long)]
        group_by: Option<String>,

        /// Output format (table, yaml, json)
        #[arg(short, long, default_value = "table")]
        output: String,
    },

    /// Generate cost report
    CostReport {
        /// Report type (daily, weekly, monthly, quarterly, yearly)
        #[arg(short, long, default_value = "monthly")]
        report_type: String,

        /// Export format (json, csv, yaml)
        #[arg(short, long, default_value = "json")]
        format: String,

        /// Output file (defaults to stdout)
        #[arg(short, long)]
        output: Option<String>,
    },

    /// Manage budgets
    BudgetList {
        /// Output format (table, yaml, json)
        #[arg(short, long, default_value = "table")]
        output: String,
    },

    /// Create a budget
    BudgetCreate {
        /// Budget name
        name: String,

        /// Budget amount
        #[arg(short, long)]
        amount: f64,

        /// Budget period (daily, weekly, monthly, quarterly, yearly)
        #[arg(short, long, default_value = "monthly")]
        period: String,

        /// Scope (global, namespace:NAME, team:NAME, project:NAME)
        #[arg(short, long, default_value = "global")]
        scope: String,

        /// Alert threshold (e.g., 80 for 80%)
        #[arg(long)]
        alert_threshold: Option<f64>,
    },

    /// Show budget status
    BudgetStatus {
        /// Budget name
        name: String,

        /// Output format (yaml, json)
        #[arg(short, long, default_value = "yaml")]
        output: String,
    },

    /// Get cost optimization recommendations
    CostOptimize {
        /// VM name (optional, shows all if not provided)
        vm: Option<String>,

        /// Show only high priority recommendations
        #[arg(long)]
        high_priority_only: bool,

        /// Output format (table, yaml, json)
        #[arg(short, long, default_value = "table")]
        output: String,
    },

    /// Show cost waste report
    CostWaste {
        /// Waste type filter (idle, oversized, storage, snapshots)
        #[arg(long)]
        waste_type: Option<String>,

        /// Minimum monthly waste to show
        #[arg(long, default_value = "10")]
        min_waste: f64,

        /// Output format (table, yaml, json)
        #[arg(short, long, default_value = "table")]
        output: String,
    },

    /// Forecast costs
    CostForecast {
        /// Budget to compare against
        #[arg(short, long)]
        budget: Option<f64>,

        /// Forecast period (7d, 30d, 90d)
        #[arg(short, long, default_value = "30d")]
        period: String,

        /// Output format (table, yaml, json)
        #[arg(short, long, default_value = "table")]
        output: String,
    },
}

#[derive(Subcommand, Debug)]
pub enum AutomationCommands {
    // ========== AUTOMATION & ORCHESTRATION ==========
    /// List automation rules
    AutomationList {
        /// Show only enabled rules
        #[arg(long)]
        enabled_only: bool,

        /// Output format (table, yaml, json)
        #[arg(short, long, default_value = "table")]
        output: String,
    },

    /// Create automation rule
    AutomationCreate {
        /// Rule name
        name: String,

        /// Description
        #[arg(short, long)]
        description: Option<String>,

        /// Trigger type (manual, schedule, event, metric)
        #[arg(short, long, default_value = "manual")]
        trigger: String,

        /// Enable immediately
        #[arg(long)]
        enable: bool,
    },

    /// Show automation rule details
    AutomationGet {
        /// Rule ID or name
        rule: String,

        /// Output format (yaml, json)
        #[arg(short, long, default_value = "yaml")]
        output: String,
    },

    /// Execute automation rule
    AutomationRun {
        /// Rule ID or name
        rule: String,

        /// Dry run - show what would be done
        #[arg(long)]
        dry_run: bool,
    },

    /// List workflows
    WorkflowList {
        /// Output format (table, yaml, json)
        #[arg(short, long, default_value = "table")]
        output: String,
    },

    /// Create workflow
    WorkflowCreate {
        /// Workflow name
        name: String,

        /// Description
        #[arg(short, long)]
        description: Option<String>,

        /// Template (provisioning, disaster-recovery, maintenance)
        #[arg(short, long)]
        template: Option<String>,
    },

    /// Show workflow details
    WorkflowGet {
        /// Workflow ID or name
        workflow: String,

        /// Output format (yaml, json)
        #[arg(short, long, default_value = "yaml")]
        output: String,
    },

    /// Execute workflow
    WorkflowRun {
        /// Workflow ID or name
        workflow: String,

        /// Show execution progress
        #[arg(short, long)]
        watch: bool,
    },

    /// List workflow executions
    WorkflowExecutions {
        /// Workflow ID or name (optional, shows all if not provided)
        workflow: Option<String>,

        /// Limit results
        #[arg(short, long, default_value = "10")]
        limit: usize,

        /// Output format (table, yaml, json)
        #[arg(short, long, default_value = "table")]
        output: String,
    },

    /// List scheduled tasks
    ScheduleList {
        /// Show only enabled tasks
        #[arg(long)]
        enabled_only: bool,

        /// Output format (table, yaml, json)
        #[arg(short, long, default_value = "table")]
        output: String,
    },

    /// Create scheduled task
    ScheduleCreate {
        /// Task name
        name: String,

        /// Rule ID to execute
        #[arg(short, long)]
        rule: String,

        /// Schedule (hourly, daily, weekly, interval:3600)
        #[arg(short, long)]
        schedule: String,

        /// Enable immediately
        #[arg(long)]
        enable: bool,
    },
}

#[derive(Subcommand, Debug)]
pub enum ObservabilityCommands {
    // ========== OBSERVABILITY & ANALYTICS ==========
    /// Query logs
    LogsQuery {
        /// Start time (RFC3339 format)
        #[arg(long)]
        start: Option<String>,

        /// End time (RFC3339 format)
        #[arg(long)]
        end: Option<String>,

        /// Log level filter (debug, info, warning, error, critical)
        #[arg(short, long)]
        level: Option<String>,

        /// Source filter
        #[arg(short, long)]
        source: Option<String>,

        /// Search text
        #[arg(long)]
        search: Option<String>,

        /// Limit results
        #[arg(long, default_value = "100")]
        limit: usize,
    },

    /// Show log statistics
    LogsStats {
        /// Group by (level, source)
        #[arg(long, default_value = "level")]
        group_by: String,
    },

    /// Analyze log patterns
    LogsPatterns {
        /// Minimum pattern count
        #[arg(long, default_value = "2")]
        min_count: usize,
    },

    /// Collect VM metrics
    MetricsCollect {
        /// VM name
        vm: String,
    },

    /// Query metrics
    MetricsQuery {
        /// Metric name
        name: String,

        /// Start time (RFC3339 format)
        #[arg(long)]
        start: Option<String>,

        /// End time (RFC3339 format)
        #[arg(long)]
        end: Option<String>,

        /// Aggregation (avg, sum, max, min, p50, p95, p99)
        #[arg(long, default_value = "avg")]
        aggregation: String,
    },

    /// Show metrics snapshot
    MetricsSnapshot {
        /// Filter by VM
        #[arg(long)]
        vm: Option<String>,

        /// CPU threshold for highlighting
        #[arg(long, default_value = "80")]
        cpu_threshold: f64,

        /// Memory threshold for highlighting
        #[arg(long, default_value = "80")]
        memory_threshold: f64,
    },

    /// List alert rules
    AlertsList {
        /// Show only enabled rules
        #[arg(long)]
        enabled_only: bool,

        /// Filter by severity (info, warning, critical)
        #[arg(long)]
        severity: Option<String>,

        /// Output format (table, yaml, json)
        #[arg(short, long, default_value = "table")]
        output: String,
    },

    /// Create alert rule
    AlertsCreate {
        /// Rule name
        name: String,

        /// Alert severity (info, warning, critical)
        #[arg(long)]
        severity: String,

        /// Metric name
        #[arg(long)]
        metric: String,

        /// Threshold operator (gt, lt, eq, gte, lte)
        #[arg(long)]
        operator: String,

        /// Threshold value
        #[arg(long)]
        threshold: f64,

        /// Duration in minutes
        #[arg(long, default_value = "5")]
        duration: i64,
    },

    /// Show active alerts
    AlertsActive {
        /// Filter by severity
        #[arg(long)]
        severity: Option<String>,

        /// Output format (table, yaml, json)
        #[arg(short, long, default_value = "table")]
        output: String,
    },

    /// Resolve alert
    AlertsResolve {
        /// Alert ID
        alert_id: String,
    },

    /// Generate insights
    InsightsGenerate {
        /// VM name (optional, analyzes all VMs if not provided)
        vm: Option<String>,

        /// Insight type (performance, cost, security, availability, capacity)
        #[arg(long)]
        insight_type: Option<String>,

        /// Minimum severity (low, medium, high)
        #[arg(long, default_value = "low")]
        min_severity: String,
    },

    /// Show recommendations
    Recommendations {
        /// Category (cost, performance, security, reliability, sustainability)
        #[arg(long)]
        category: Option<String>,

        /// Minimum priority (low, medium, high)
        #[arg(long, default_value = "low")]
        min_priority: String,

        /// Show estimated savings
        #[arg(long)]
        with_savings: bool,

        /// Output format (table, yaml, json)
        #[arg(short, long, default_value = "table")]
        output: String,
    },

    /// Analyze trends
    TrendsAnalyze {
        /// Metric name
        metric: String,

        /// Time window in hours
        #[arg(long, default_value = "24")]
        window: i64,

        /// Significance threshold percentage
        #[arg(long, default_value = "10")]
        threshold: f64,
    },

    /// Check system health
    HealthCheck {
        /// Component filter (optional)
        component: Option<String>,

        /// Output format (table, yaml, json)
        #[arg(short, long, default_value = "table")]
        output: String,
    },

    /// List activity events
    EventList {
        /// Filter by VM name
        #[arg(long)]
        vm: Option<String>,

        /// Maximum number of events to show
        #[arg(short, long, default_value = "20")]
        limit: usize,

        /// Output format (text, yaml, json)
        #[arg(short, long, default_value = "text")]
        output: String,
    },

    /// Show recent activity events
    EventRecent {
        /// Maximum number of events to show
        #[arg(short, long, default_value = "10")]
        limit: usize,

        /// Output format (text, yaml, json)
        #[arg(short, long, default_value = "text")]
        output: String,
    },
}

#[derive(Subcommand, Debug)]
pub enum TenancyCommands {
    // ========== MULTI-TENANCY & RBAC ==========
    /// List tenants
    TenantsList {
        /// Show only active tenants
        #[arg(long)]
        active_only: bool,

        /// Output format (table, yaml, json)
        #[arg(short, long, default_value = "table")]
        output: String,
    },

    /// Create tenant
    TenantsCreate {
        /// Tenant name
        name: String,

        /// Owner user ID
        #[arg(short, long)]
        owner: String,

        /// Contact email
        #[arg(short, long)]
        email: String,

        /// Description
        #[arg(short, long)]
        description: Option<String>,

        /// Default namespace
        #[arg(long)]
        namespace: Option<String>,
    },

    /// Show tenant details
    TenantsShow {
        /// Tenant ID or name
        tenant: String,

        /// Output format (yaml, json)
        #[arg(short, long, default_value = "yaml")]
        output: String,
    },

    /// Delete tenant
    TenantsDelete {
        /// Tenant ID
        tenant: String,

        /// Skip confirmation
        #[arg(short, long)]
        yes: bool,
    },

    /// List users
    UsersList {
        /// Show only active users
        #[arg(long)]
        active_only: bool,

        /// Filter by group
        #[arg(short, long)]
        group: Option<String>,

        /// Output format (table, yaml, json)
        #[arg(short, long, default_value = "table")]
        output: String,
    },

    /// Create user
    UsersCreate {
        /// Username
        username: String,

        /// Email address
        #[arg(short, long)]
        email: String,

        /// Assign role
        #[arg(short, long)]
        role: Option<String>,

        /// Add to group
        #[arg(short, long)]
        group: Option<String>,
    },

    /// Assign role to user
    UsersAssignRole {
        /// User ID or username
        user: String,

        /// Role to assign
        role: String,

        /// Scope (cluster or namespace:NAME)
        #[arg(short, long, default_value = "cluster")]
        scope: String,
    },

    /// List roles
    RolesList {
        /// Show only built-in roles
        #[arg(long)]
        builtin: bool,

        /// Show only custom roles
        #[arg(long)]
        custom: bool,

        /// Output format (table, yaml, json)
        #[arg(short, long, default_value = "table")]
        output: String,
    },

    /// Show role details
    RolesShow {
        /// Role name
        role: String,

        /// Output format (yaml, json)
        #[arg(short, long, default_value = "yaml")]
        output: String,
    },

    /// Create custom role
    RolesCreate {
        /// Role name
        name: String,

        /// Description
        #[arg(short, long)]
        description: Option<String>,

        /// Permissions (comma-separated, e.g. vm:create,vm:view)
        #[arg(short, long)]
        permissions: String,
    },

    /// List resource quotas
    QuotasList {
        /// Filter by namespace
        #[arg(short, long)]
        namespace: Option<String>,

        /// Show only exceeded quotas
        #[arg(long)]
        exceeded: bool,

        /// Output format (table, yaml, json)
        #[arg(short, long, default_value = "table")]
        output: String,
    },

    /// Create resource quota
    QuotasCreate {
        /// Quota name
        name: String,

        /// Namespace
        #[arg(short, long)]
        namespace: String,

        /// Preset (small, medium, large, unlimited)
        #[arg(short, long, default_value = "medium")]
        preset: String,
    },

    /// Show quota details
    QuotasShow {
        /// Quota ID or name
        quota: String,

        /// Show utilization
        #[arg(long)]
        utilization: bool,

        /// Output format (yaml, json)
        #[arg(short, long, default_value = "yaml")]
        output: String,
    },

    /// List groups
    GroupsList {
        /// Output format (table, yaml, json)
        #[arg(short, long, default_value = "table")]
        output: String,
    },

    /// Create group
    GroupsCreate {
        /// Group name
        name: String,

        /// Description
        #[arg(short, long)]
        description: Option<String>,

        /// Assign role to group
        #[arg(short, long)]
        role: Option<String>,
    },

    /// Add user to group
    GroupsAddUser {
        /// Group ID or name
        group: String,

        /// User ID or username
        user: String,
    },
}

#[derive(Subcommand, Debug)]
pub enum InventoryCommands {
    // ========== VCENTER-STYLE OPERATIONS ==========
    /// Show Datacenter -> Cluster -> Host/Folder -> VM inventory
    #[command(name = "show")]
    Inventory {
        #[arg(short = 'A', long)]
        all_namespaces: bool,
        #[arg(long)]
        datacenter: Option<String>,
        #[arg(long)]
        cluster: Option<String>,
        #[arg(long)]
        folder: Option<String>,
        #[arg(short, long, default_value = "table")]
        output: String,
    },

    /// Set/remove VM tags backed by Kubernetes labels
    TagSet {
        vm: String,
        key: String,
        value: String,
    },

    TagRemove {
        vm: String,
        key: String,
    },

    /// Set/remove custom attributes backed by Kubernetes annotations
    AttributeSet {
        vm: String,
        key: String,
        value: String,
    },

    AttributeRemove {
        vm: String,
        key: String,
    },

    /// Logical inventory assignment
    InventoryDatacenterSet {
        vm: String,
        datacenter: String,
    },

    InventoryClusterSet {
        vm: String,
        cluster: String,
    },

    InventoryFolderSet {
        vm: String,
        folder: String,
    },

    /// Resource pools (named VM sets with advisory limits), via the REST API (Experimental:
    /// needs ZORVIA_EXPERIMENTAL=1 on the server)
    Pool {
        #[command(flatten)]
        remote: RemoteArgs,
        #[command(subcommand)]
        cmd: PoolCommands,
    },

    /// Recent Tasks, Events and Alarms derived from Kubernetes Events
    Activity {
        #[arg(short = 'A', long)]
        all_namespaces: bool,
        #[arg(long)]
        target: Option<String>,
        #[arg(long)]
        severity: Option<String>,
        #[arg(long)]
        kind: Option<String>,
        #[arg(short, long, default_value = "100")]
        limit: usize,
        #[arg(short, long, default_value = "table")]
        output: String,
    },
}

#[derive(Subcommand, Debug)]
pub enum MaintenanceCommands {
    /// Dry-run a host maintenance/evacuation plan
    MaintenancePlan {
        node: String,
        #[arg(long, default_value = "2")]
        max_parallel: usize,
        #[arg(short, long, default_value = "table")]
        output: String,
    },

    /// Cordon a host and submit migrations/controlled stops
    MaintenanceEnter {
        node: String,
        #[arg(long, default_value = "2")]
        max_parallel: usize,
        #[arg(long)]
        dry_run: bool,
        #[arg(long)]
        force: bool,
    },

    /// Show host maintenance state and remaining VMIs
    MaintenanceStatus { node: String },

    /// Uncordon a host and leave maintenance mode
    MaintenanceExit { node: String },
}

#[derive(Subcommand, Debug)]
pub enum PlacementCommands {
    /// Explain the best node for a prospective VM
    PlacementAdvisor {
        #[arg(long)]
        cpu: f64,
        #[arg(long)]
        memory_gib: f64,
        #[arg(long)]
        required_label: Vec<String>,
        #[arg(long)]
        avoid_node: Vec<String>,
        #[arg(long)]
        preferred_zone: Vec<String>,
        #[arg(short, long, default_value = "table")]
        output: String,
    },

    /// Recommend migrations that reduce node imbalance; does not execute them
    PlacementRebalance {
        #[arg(long, default_value = "0.15")]
        threshold: f64,
        #[arg(long, default_value = "5")]
        max_migrations: usize,
        #[arg(short, long, default_value = "table")]
        output: String,
    },
}

#[derive(Subcommand, Debug)]
pub enum DevCommands {
    // ========== DEVELOPER EXPERIENCE & TOOLING ==========
    /// Generate shell completions
    Completions {
        /// Shell type (bash, zsh, fish, powershell, elvish)
        shell: String,

        /// Output file (defaults to stdout)
        #[arg(short, long)]
        output: Option<String>,

        /// Show install instructions
        #[arg(long)]
        install: bool,
    },

    /// Save a VM configuration as a reusable template
    ConfigSave {
        /// Template name
        name: String,

        /// Path to configuration file
        #[arg(short, long)]
        file: String,

        /// Description
        #[arg(short, long)]
        description: Option<String>,

        /// Category (dev, test, staging, prod, db, web, cicd, ml)
        #[arg(short, long, default_value = "dev")]
        category: String,

        /// Tags (comma-separated)
        #[arg(short, long)]
        tags: Option<String>,
    },

    /// Load a saved configuration template
    ConfigLoad {
        /// Template name
        name: String,

        /// Output file (defaults to stdout)
        #[arg(short, long)]
        output: Option<String>,

        /// Output format (yaml, json)
        #[arg(short, long, default_value = "yaml")]
        format: String,
    },

    /// List saved configuration templates
    ConfigList {
        /// Filter by category
        #[arg(short, long)]
        category: Option<String>,

        /// Filter by tag
        #[arg(short, long)]
        tag: Option<String>,

        /// Sort by (name, usage, created)
        #[arg(long, default_value = "name")]
        sort_by: String,

        /// Output format (table, yaml, json)
        #[arg(short, long, default_value = "table")]
        output: String,
    },

    /// Delete a saved configuration template
    ConfigDelete {
        /// Template name
        name: String,

        /// Skip confirmation
        #[arg(short, long)]
        yes: bool,
    },

    /// Compare two VM configurations
    Diff {
        /// First configuration file
        source: String,

        /// Second configuration file
        target: String,

        /// Show unchanged fields
        #[arg(long)]
        show_unchanged: bool,

        /// Output format (text, yaml, json)
        #[arg(short, long, default_value = "text")]
        output: String,
    },

    /// Write a Terraform scaffold that drives the Zorvia HTTP API
    TerraformScaffold {
        /// Output directory
        #[arg(short, long, default_value = "./terraform/zorvia-vm")]
        output: String,

        /// Zorvia API base URL embedded in the example
        #[arg(long, default_value = "https://127.0.0.1:30152")]
        url: String,
    },
}

#[derive(Subcommand, Debug)]
pub enum ChangeCommands {
    /// Lint VM manifests for day-2 pitfalls (live-migration blockers, ephemeral disks, secrets in cloud-init)
    Lint {
        /// KubeVirt VirtualMachine or Zorvia VMConfig files
        #[arg(required = true)]
        files: Vec<String>,

        /// Fail when a finding reaches this severity (none, info, low, medium, high)
        #[arg(long, default_value = "high")]
        fail_on: String,

        /// Output format (table, yaml, json)
        #[arg(short, long, default_value = "table")]
        output: String,
    },

    /// Detect semantic drift between a desired VM and live or captured state
    Drift {
        /// Desired VM manifest (KubeVirt VirtualMachine or Zorvia VMConfig)
        desired: String,

        /// Compare against another manifest instead of the live cluster
        #[arg(long, conflicts_with = "vm")]
        actual: Option<String>,

        /// VM name override for live comparison (defaults to metadata.name)
        #[arg(long)]
        vm: Option<String>,

        /// Ignore an RFC 6901 JSON pointer; repeat for multiple paths.
        /// A pointer ending in /* ignores the entire subtree.
        #[arg(long)]
        ignore: Vec<String>,

        /// Include controller-owned status in the comparison
        #[arg(long)]
        include_status: bool,

        /// Fail when drift reaches this severity
        /// (none, info, low, medium, high, critical)
        #[arg(long, default_value = "high")]
        fail_on: String,

        /// Output format (table, yaml, json)
        #[arg(short, long, default_value = "table")]
        output: String,
    },

    /// Translate semantic VM drift into a conservative operational change plan
    Plan {
        /// Desired VM manifest (KubeVirt VirtualMachine or Zorvia VMConfig)
        desired: String,

        /// Compare against another manifest instead of the live cluster
        #[arg(long, conflicts_with = "vm")]
        actual: Option<String>,

        /// VM name override for live comparison (defaults to metadata.name)
        #[arg(long)]
        vm: Option<String>,

        /// Ignore an RFC 6901 JSON pointer; repeat for multiple paths.
        /// A pointer ending in /* ignores the entire subtree.
        #[arg(long)]
        ignore: Vec<String>,

        /// Include controller-owned status in the comparison
        #[arg(long)]
        include_status: bool,

        /// Fail when the plan requires planned downtime
        #[arg(long)]
        fail_on_downtime: bool,

        /// Fail when the plan requires VM/VMI recreation
        #[arg(long)]
        fail_on_recreate: bool,

        /// Output format (table, yaml, json)
        #[arg(short, long, default_value = "table")]
        output: String,
    },
}

#[derive(Subcommand, Debug)]
pub enum GuestCommands {
    /// Inspect QEMU Guest Agent and guest OS/network visibility for a VM
    GuestInsight {
        /// VM name
        vm: String,

        /// Output format (table, yaml, json)
        #[arg(short, long, default_value = "table")]
        output: String,

        /// Return non-zero when QEMU Guest Agent is not detected
        #[arg(long)]
        strict: bool,
    },

    /// Generate a versioned CDI DataVolume plus stable DataSource golden-image bundle
    ImageBundle {
        /// Stable image name / DataSource alias
        name: String,

        /// Immutable image version (for example 24.04-r2)
        #[arg(long)]
        version: String,

        /// CDI source URL (http[s]://... or docker://...)
        #[arg(long)]
        source: String,

        /// Source type (http or registry)
        #[arg(long, default_value = "http")]
        source_type: String,

        /// Requested PVC size
        #[arg(long)]
        size: String,

        /// StorageClass for the imported DataVolume
        #[arg(long)]
        storage_class: Option<String>,

        /// Optional source checksum annotation
        #[arg(long)]
        checksum: Option<String>,

        /// Output file (defaults to stdout)
        #[arg(short, long)]
        output: Option<String>,

        /// Output format (yaml or json)
        #[arg(long, default_value = "yaml")]
        format: String,
    },

    /// Upload a local disk image (qcow2, raw, vmdk, vhdx, vhd, vdi, iso) to a new
    /// CDI DataVolume through the upload proxy (Experimental: needs ZORVIA_EXPERIMENTAL=1)
    ImageUpload {
        /// Path to the image file
        file: String,

        /// DataVolume / PVC name to create
        #[arg(long)]
        name: String,

        /// Requested PVC size (for example 20Gi); must hold the virtual disk size
        #[arg(long)]
        size: String,

        /// StorageClass for the DataVolume
        #[arg(long)]
        storage_class: Option<String>,

        /// Declared format (raw, qcow2, vmdk, vhdx, vhd, vdi, iso); must match detection
        #[arg(long)]
        format: Option<String>,

        /// Expected SHA-256 of the file; a mismatch aborts the upload
        #[arg(long)]
        sha256: Option<String>,

        /// CDI upload proxy URL (https)
        #[arg(long, env = "ZORVIA_CDI_UPLOAD_PROXY_URL")]
        proxy_url: Option<String>,

        /// PEM CA file for the proxy certificate
        #[arg(long, env = "ZORVIA_CDI_UPLOAD_PROXY_CA_FILE")]
        proxy_ca: Option<String>,

        /// Hard size cap in bytes (default 20 GiB)
        #[arg(long)]
        max_bytes: Option<u64>,

        /// Only detect and validate the format; do not touch the cluster
        #[arg(long)]
        validate_only: bool,
    },

    /// Wait until a VM has an IP and Ready=True (cloud-init / DHCP done)
    WaitReady {
        /// VM name
        name: String,

        /// Timeout in seconds
        #[arg(long, default_value_t = 120)]
        timeout: u64,
    },

    /// Wait until a CDI DataVolume reaches Succeeded
    WaitImage {
        /// DataVolume name
        name: String,

        /// Timeout in seconds
        #[arg(long, default_value_t = 90)]
        timeout: u64,
    },
}

#[derive(Subcommand, Debug)]
pub enum ApiCommands {
    // ========== API & REST INTERFACE ==========
    /// Start the REST API server
    ApiServe {
        /// Port to listen on
        #[arg(short, long)]
        port: Option<u16>,

        /// Host to bind to
        #[arg(long)]
        host: Option<String>,

        /// Enable TLS
        #[arg(long)]
        tls: bool,

        /// TLS certificate path
        #[arg(long)]
        tls_cert: Option<String>,

        /// TLS key path
        #[arg(long)]
        tls_key: Option<String>,

        /// Authentication method (none, api-key, bearer, basic, oauth2, mtls)
        #[arg(long)]
        auth: Option<String>,

        /// Rate limit (requests per minute, 0 to disable)
        #[arg(long)]
        rate_limit: Option<u32>,
    },

    /// Show API server status
    ApiStatus {
        /// Output format (text, yaml, json)
        #[arg(short, long, default_value = "text")]
        output: String,
    },

    /// List API routes
    ApiRoutes {
        /// Filter by method (GET, POST, PUT, DELETE)
        #[arg(short, long)]
        method: Option<String>,

        /// Output format (table, yaml, json)
        #[arg(short, long, default_value = "table")]
        output: String,
    },

    /// Generate OpenAPI specification
    ApiSpec {
        /// Output format (yaml, json)
        #[arg(short, long, default_value = "yaml")]
        format: String,

        /// Output file (defaults to stdout)
        #[arg(short, long)]
        output: Option<String>,
    },

    /// Manage API keys
    ApiKeyList {
        /// Show only active keys
        #[arg(long)]
        active_only: bool,

        /// Output format (table, yaml, json)
        #[arg(short, long, default_value = "table")]
        output: String,
    },

    /// Create an API key
    ApiKeyCreate {
        /// Key name
        name: String,

        /// Permissions (comma-separated: read, write, admin)
        #[arg(short, long, default_value = "read")]
        permissions: String,

        /// Rate limit for this key (requests per minute)
        #[arg(long)]
        rate_limit: Option<u32>,
    },

    /// Delete an API key
    ApiKeyDelete {
        /// Key ID or name
        key: String,

        /// Skip confirmation
        #[arg(short, long)]
        yes: bool,
    },

    /// List webhook registrations
    WebhookList {
        /// Show only active webhooks
        #[arg(long)]
        active_only: bool,

        /// Output format (table, yaml, json)
        #[arg(short, long, default_value = "table")]
        output: String,
    },

    /// Register a webhook
    WebhookCreate {
        /// Webhook name
        name: String,

        /// Webhook URL
        #[arg(short, long)]
        url: String,

        /// Events to subscribe to (comma-separated)
        #[arg(short, long)]
        events: String,

        /// Webhook secret for signing
        #[arg(short, long)]
        secret: Option<String>,
    },

    /// Delete a webhook
    WebhookDelete {
        /// Webhook ID or name
        webhook: String,

        /// Skip confirmation
        #[arg(short, long)]
        yes: bool,
    },

    /// Launch interactive TUI
    Tui {
        /// Disable splash screen
        #[arg(long)]
        no_splash: bool,

        /// Theme (light, dark)
        #[arg(long)]
        theme: Option<String>,

        /// Enable enhanced interactive mode with dialogs and menus
        #[arg(short, long)]
        interactive: bool,
    },
}

#[derive(Subcommand, Debug)]
pub enum ConfigCommands {
    /// Show current configuration
    #[command(name = "config-show")]
    ConfigShow {
        /// Show config file path only
        #[arg(long)]
        path: bool,
    },

    /// Initialize default configuration file
    #[command(name = "config-init")]
    ConfigInit {
        /// Overwrite existing config file
        #[arg(long)]
        force: bool,
    },
}

/// Parse duration strings like `5m`, `30s`, `1h`, or plain seconds.
fn parse_duration_arg(s: &str) -> Result<std::time::Duration, String> {
    let s = s.trim();
    if s.is_empty() {
        return Err("empty duration".into());
    }
    if let Ok(secs) = s.parse::<u64>() {
        return Ok(std::time::Duration::from_secs(secs));
    }
    let (num, unit) = s.split_at(s.len() - 1);
    let n: u64 = num.parse().map_err(|_| format!("invalid duration: {s}"))?;
    match unit {
        "s" | "S" => Ok(std::time::Duration::from_secs(n)),
        "m" | "M" => Ok(std::time::Duration::from_secs(n * 60)),
        "h" | "H" => Ok(std::time::Duration::from_secs(n * 3600)),
        _ => Err(format!("invalid duration unit in {s} (use s, m, or h)")),
    }
}

/// Connection options for the commands that call a running Zorvia API (`dr`, `volume`, `rescue`).
#[derive(Args, Debug, Clone)]
pub struct RemoteArgs {
    /// Base URL of the Zorvia API, e.g. https://zorvia.example.com:30152
    #[arg(long, env = "ZORVIA_URL", global = true)]
    pub url: Option<String>,

    /// API token (prefer the environment variable)
    #[arg(long, env = "ZORVIA_TOKEN", hide_env_values = true, global = true)]
    pub token: Option<String>,

    /// Accept an untrusted TLS certificate (lab clusters with a self-signed cert)
    #[arg(long, global = true)]
    pub insecure: bool,

    /// PEM file with the CA certificate that signed the server's certificate
    #[arg(long, global = true)]
    pub ca_cert: Option<String>,

    /// Output format (table, yaml, json)
    #[arg(short, long, default_value = "table", global = true)]
    pub output: String,
}

#[derive(Subcommand, Debug)]
pub enum PoolCommands {
    /// List pools with usage and limit status
    List,

    /// Define a pool with optional limits (evaluated read-only; advisory at VM create)
    Create {
        /// Pool name (lowercase letters, digits, '-')
        name: String,
        /// Short description
        #[arg(long)]
        description: Option<String>,
        /// Maximum number of VMs
        #[arg(long)]
        max_vms: Option<u64>,
        /// Maximum total vCPUs
        #[arg(long)]
        max_vcpus: Option<u64>,
        /// Maximum total memory in MiB
        #[arg(long)]
        max_memory_mib: Option<u64>,
    },

    /// Show one pool with its member VMs
    Show {
        /// Pool name
        name: String,
    },

    /// Usage versus limits for one pool (read-only)
    Report {
        /// Pool name
        name: String,
    },

    /// Datacenter > cluster > folder > pool view
    Hierarchy,

    /// Add a VM to a pool (sets the pool.zorvia.io/<pool> label)
    Assign {
        /// Pool name
        pool: String,
        /// VM name
        vm: String,
        /// VM namespace (default: the server's)
        #[arg(long)]
        namespace: Option<String>,
    },

    /// Remove a VM from a pool
    Unassign {
        /// Pool name
        pool: String,
        /// VM name
        vm: String,
        /// VM namespace (default: the server's)
        #[arg(long)]
        namespace: Option<String>,
    },

    /// Delete a pool definition (refused while VMs are members unless --unassign)
    Delete {
        /// Pool name
        name: String,
        /// Also remove the pool label from every member VM
        #[arg(long)]
        unassign: bool,
    },
}

#[derive(Subcommand, Debug)]
pub enum DrCommands {
    /// Disaster-recovery pairs (Experimental: needs ZORVIA_EXPERIMENTAL=1 on the server)
    Pair {
        #[command(subcommand)]
        cmd: DrPairCommands,
    },
}

#[derive(Subcommand, Debug)]
pub enum DrPairCommands {
    /// List pairs with their RPO/RTO status
    List,

    /// Create a pair for a VM
    Create {
        /// Pair name
        name: String,
        /// Source VM
        #[arg(long)]
        vm: String,
        /// Source namespace (default: the server's)
        #[arg(long)]
        namespace: Option<String>,
        /// Namespace the VM is restored into on failover
        #[arg(long)]
        dr_namespace: Option<String>,
        /// Recovery point objective in seconds (60..604800)
        #[arg(long)]
        rpo_seconds: u64,
        /// Recovery time objective in seconds
        #[arg(long)]
        rto_seconds: Option<u64>,
    },

    /// Delete a pair (the VMs and backups are not touched; refused while a failover or
    /// failback is active). Needs --yes
    Delete {
        /// Pair name
        name: String,
        /// Confirm the deletion
        #[arg(long)]
        yes: bool,
    },

    /// Show RPO/RTO health, lag and last success
    Status {
        /// Pair name
        name: String,
    },

    /// Fail over to the DR copy. Dry run (plan only) unless --execute is given
    Failover {
        /// Pair name
        name: String,
        /// Really fail over (otherwise only the plan is shown)
        #[arg(long)]
        execute: bool,
        /// With --execute: the exact phrase "failover <pair name>"
        #[arg(long)]
        confirm: Option<String>,
        /// Restore the VM but do not start it
        #[arg(long)]
        no_start: bool,
    },

    /// Show the manual failback steps and blockers
    FailbackPlan {
        /// Pair name
        name: String,
    },

    /// Resume replication after a manual failback
    Resume {
        /// Pair name
        name: String,
        /// The exact phrase "resume <pair name>"
        #[arg(long)]
        confirm: String,
    },
}

#[derive(Subcommand, Debug)]
pub enum CertsCommands {
    /// List certificates (subject, issuer, SANs, expiry, key, flags); never prints keys
    List {
        /// Only this namespace (also hides Zorvia's own certificate files)
        #[arg(long)]
        namespace: Option<String>,
        /// Only certificates expiring within this many days (or already expired)
        #[arg(long)]
        expiring_within_days: Option<i64>,
    },

    /// Expiry-monitoring settings and the last check
    Status,

    /// Recent expiry alerts
    Alerts,

    /// cert-manager Certificates and their Ready state
    CertManager {
        #[command(subcommand)]
        cmd: CertManagerCommands,
    },
}

#[derive(Subcommand, Debug)]
pub enum CertManagerCommands {
    /// List cert-manager Certificates with Ready state
    List,

    /// Ask cert-manager to re-issue a Certificate (marks it Issuing, like `cmctl renew`)
    Renew {
        /// Certificate namespace
        namespace: String,
        /// Certificate name
        name: String,
        /// The exact phrase "renew <namespace>/<name>"
        #[arg(long)]
        confirm: String,
    },
}

#[derive(Subcommand, Debug)]
pub enum VolumeCommands {
    /// Envelope encryption of volumes (Experimental: needs ZORVIA_EXPERIMENTAL=1 on the server)
    Encryption {
        #[command(subcommand)]
        cmd: VolumeEncryptionCommands,
    },
}

#[derive(Subcommand, Debug)]
pub enum VolumeEncryptionCommands {
    /// Show the key provider and its readiness
    Status,

    /// Preflight an encrypted volume (changes nothing)
    Plan {
        /// VM name
        vm: String,
        /// Disk name (the DataVolume is <vm>-<volume>)
        volume: String,
        /// Requested size, e.g. 20Gi
        #[arg(long)]
        size: String,
        /// StorageClass that encrypts
        #[arg(long)]
        storage_class: String,
        /// Accept a StorageClass whose provisioner Zorvia cannot verify as encrypting
        #[arg(long)]
        acknowledge_unverified_encryption: bool,
        /// LUKS inside the guest instead of a StorageClass that encrypts (Experimental, partial)
        #[arg(long)]
        guest_luks: bool,
    },

    /// Wrap a key, create its Secret and the DataVolume (needs --yes)
    Apply {
        /// VM name
        vm: String,
        /// Disk name
        volume: String,
        /// Requested size, e.g. 20Gi
        #[arg(long)]
        size: String,
        /// StorageClass that encrypts
        #[arg(long)]
        storage_class: String,
        /// Accept a StorageClass whose provisioner Zorvia cannot verify as encrypting
        #[arg(long)]
        acknowledge_unverified_encryption: bool,
        /// LUKS inside the guest instead of a StorageClass that encrypts (Experimental, partial)
        #[arg(long)]
        guest_luks: bool,
        /// Confirm the change
        #[arg(long)]
        yes: bool,
    },

    /// Issue a one-time guest-LUKS unlock token and the guest cloud-config (needs --yes).
    /// The output contains a single-use bearer token; treat it as a secret
    GuestToken {
        /// VM name
        vm: String,
        /// Disk name
        volume: String,
        /// Token lifetime in seconds (30-900)
        #[arg(long)]
        ttl: Option<i64>,
        /// Confirm
        #[arg(long)]
        yes: bool,
    },

    /// Re-wrap a volume's key under the current provider key (needs --yes)
    Rotate {
        /// VM name
        vm: String,
        /// Disk name
        volume: String,
        /// Confirm the change
        #[arg(long)]
        yes: bool,
    },
}

/// `--wait` for rescue operations: poll the job status until it finishes.
#[derive(Args, Debug, Clone, Default)]
pub struct WaitArgs {
    /// Wait for the job to finish and print its final status
    #[arg(long)]
    pub wait: bool,
    /// With --wait: give up after this many seconds (1..86400)
    #[arg(long, default_value_t = 600, requires = "wait")]
    pub timeout: u64,
}

#[derive(Subcommand, Debug)]
pub enum AutoscalerCommands {
    /// Loop mode, leader state, targets and their hysteresis state
    Status,

    /// Recent decisions, newest first
    Decisions {
        /// Only this target id
        #[arg(long)]
        target: Option<String>,
        /// Maximum number of decisions (1..=500)
        #[arg(long, default_value_t = 50)]
        limit: usize,
    },
}

#[derive(Subcommand, Debug)]
pub enum RescueCommands {
    /// Reset a guest user's password on a stopped VM. The password is read from a
    /// no-echo prompt, or one line of stdin when piped; there is no password option
    ResetPassword {
        /// VM name (must be stopped)
        vm: String,
        /// Guest user
        #[arg(long, default_value = "root")]
        user: String,
        #[command(flatten)]
        wait: WaitArgs,
    },

    /// Install packages into a stopped VM's disk
    InstallPackages {
        /// VM name (must be stopped)
        vm: String,
        /// Package names
        #[arg(required = true)]
        packages: Vec<String>,
        #[command(flatten)]
        wait: WaitArgs,
    },

    /// Collect a bounded, redacted summary of a stopped VM's disk
    Inspect {
        /// VM name (must be stopped)
        vm: String,
        #[command(flatten)]
        wait: WaitArgs,
    },

    /// Show the state and result of a rescue job
    Status {
        /// VM name
        vm: String,
        /// Job name returned when the operation was queued
        job: String,
    },
}

/// Build a cluster on a cloud and run Zorvia on it
#[derive(Subcommand, Debug)]
// The create variant carries every flag; it is built once per run, so its size does not matter.
#[allow(clippy::large_enum_variant)]
pub enum CloudCommands {
    /// Create a cluster on AWS, Azure or Google Cloud, install KubeVirt, CDI and Zorvia, and print the console address
    ///
    /// Uses the credentials you already have for the cloud (aws configure, az login, gcloud auth) and
    /// needs terraform (or tofu), kubectl and helm, plus the cloud's CLI. Creates billable resources.
    Create {
        /// Cluster name (3-24 characters: lowercase letters, digits, '-')
        name: String,
        /// Cloud: aws, azure or gcp
        #[arg(long)]
        provider: String,
        /// Region (default: us-east-1, eastus or us-central1)
        #[arg(long)]
        region: Option<String>,
        /// Google Cloud zone (default: <region>-a)
        #[arg(long)]
        zone: Option<String>,
        /// Google Cloud project ID (required for gcp)
        #[arg(long)]
        project: Option<String>,
        /// Azure subscription ID (required for azure; or set AZURE_SUBSCRIPTION_ID)
        #[arg(long)]
        subscription: Option<String>,
        /// Worker type (default: c5.metal on aws, Standard_D8s_v5 on azure, n2-standard-8 on gcp)
        #[arg(long)]
        node_type: Option<String>,
        /// Number of worker nodes
        #[arg(long, default_value_t = 1)]
        nodes: u32,
        /// Kubernetes version (default: the cloud's default)
        #[arg(long)]
        kubernetes_version: Option<String>,
        /// Helm chart: a directory or oci:// reference (default: charts/zorvia in the current directory)
        #[arg(long)]
        chart: Option<String>,
        /// Zorvia image tag (default: this binary's version)
        #[arg(long)]
        image_tag: Option<String>,
        /// Allow only this source range to reach the console (repeatable, for example 203.0.113.0/24)
        #[arg(long = "allow-cidr")]
        allow_cidr: Vec<String>,
        /// Show the steps without running anything or creating files
        #[arg(long)]
        dry_run: bool,
        /// Do not ask for confirmation
        #[arg(long)]
        yes: bool,
    },
    /// Delete a cluster made by `cloud create`: every VM and volume in it, then the cluster and network
    Delete {
        name: String,
        /// Show the steps without running anything
        #[arg(long)]
        dry_run: bool,
        /// Do not ask for confirmation
        #[arg(long)]
        yes: bool,
    },
    /// Show nodes, KubeVirt, CDI, Zorvia and VMs of a cluster
    Status { name: String },
    /// Print the path of a cluster's kubeconfig
    Kubeconfig { name: String },
    /// List the clusters made from this machine
    List,
}

#[cfg(test)]
mod tests {
    use super::*;
    use clap::Parser;

    fn parse(args: &[&str]) -> Result<Cli, clap::Error> {
        // The nested Commands enum tree has many variants, requiring a larger stack in debug mode.
        // Run parsing in a thread with 16MB stack to avoid stack overflow.
        let args_owned: Vec<String> = args.iter().map(|s| s.to_string()).collect();
        std::thread::Builder::new()
            .stack_size(16 * 1024 * 1024)
            .spawn(move || Cli::try_parse_from(args_owned))
            .expect("Failed to spawn parse thread")
            .join()
            .expect("Parse thread panicked")
    }

    #[test]
    fn test_create_command() {
        let cli = parse(&["zorvia", "vm", "create", "my-vm", "--template", "ubuntu"]).unwrap();
        match *cli.command {
            Commands::Vm(VmCommands::Create { name, template, .. }) => {
                assert_eq!(name, "my-vm");
                assert_eq!(template, Some("ubuntu".to_string()));
            }
            _ => panic!("Expected Create command"),
        }
    }

    #[test]
    fn test_status_platform_no_name() {
        let cli = parse(&["zorvia", "vm", "status"]).unwrap();
        match *cli.command {
            Commands::Vm(VmCommands::Status {
                name, wait, output, ..
            }) => {
                assert!(name.is_none());
                assert!(!wait);
                assert_eq!(output, "summary");
            }
            _ => panic!("Expected Status command"),
        }
    }

    #[test]
    fn test_status_vm_name() {
        let cli = parse(&["zorvia", "vm", "status", "myvm", "--watch"]).unwrap();
        match *cli.command {
            Commands::Vm(VmCommands::Status { name, watch, .. }) => {
                assert_eq!(name.as_deref(), Some("myvm"));
                assert!(watch);
            }
            _ => panic!("Expected Status command"),
        }
    }

    #[test]
    fn test_status_wait_duration() {
        let cli = parse(&["zorvia", "vm", "status", "--wait", "--wait-duration", "30s"]).unwrap();
        match *cli.command {
            Commands::Vm(VmCommands::Status {
                wait,
                wait_duration,
                ..
            }) => {
                assert!(wait);
                assert_eq!(wait_duration, std::time::Duration::from_secs(30));
            }
            _ => panic!("Expected Status command"),
        }
    }

    #[test]
    fn test_parse_duration_arg() {
        assert_eq!(
            parse_duration_arg("5m").unwrap(),
            std::time::Duration::from_secs(300)
        );
        assert_eq!(
            parse_duration_arg("90").unwrap(),
            std::time::Duration::from_secs(90)
        );
    }

    #[test]
    fn test_create_with_resources() {
        let cli = parse(&[
            "zorvia",
            "vm",
            "create",
            "test-vm",
            "--template",
            "fedora",
            "--cpus",
            "4",
            "--memory",
            "8Gi",
            "--disk-size",
            "100Gi",
        ])
        .unwrap();
        match *cli.command {
            Commands::Vm(VmCommands::Create {
                name,
                cpus,
                memory,
                disk_size,
                ..
            }) => {
                assert_eq!(name, "test-vm");
                assert_eq!(cpus, Some(4));
                assert_eq!(memory, Some("8Gi".to_string()));
                assert_eq!(disk_size, Some("100Gi".to_string()));
            }
            _ => panic!("Expected Create command"),
        }
    }

    #[test]
    fn test_create_dry_run() {
        let cli = parse(&[
            "zorvia",
            "vm",
            "create",
            "my-vm",
            "--template",
            "ubuntu",
            "--dry-run",
        ])
        .unwrap();
        match *cli.command {
            Commands::Vm(VmCommands::Create { dry_run, .. }) => assert!(dry_run),
            _ => panic!("Expected Create command"),
        }
    }

    #[test]
    fn test_list_command() {
        let cli = parse(&["zorvia", "vm", "list"]).unwrap();
        match *cli.command {
            Commands::Vm(VmCommands::List {
                all_namespaces,
                output,
            }) => {
                assert!(!all_namespaces);
                assert_eq!(output, "table");
            }
            _ => panic!("Expected List command"),
        }
    }

    #[test]
    fn test_list_all_namespaces() {
        let cli = parse(&["zorvia", "vm", "list", "-A"]).unwrap();
        match *cli.command {
            Commands::Vm(VmCommands::List { all_namespaces, .. }) => assert!(all_namespaces),
            _ => panic!("Expected List command"),
        }
    }

    #[test]
    fn test_get_command() {
        let cli = parse(&["zorvia", "vm", "get", "my-vm"]).unwrap();
        match *cli.command {
            Commands::Vm(VmCommands::Get { name, .. }) => assert_eq!(name, "my-vm"),
            _ => panic!("Expected Get command"),
        }
    }

    #[test]
    fn test_delete_command() {
        let cli = parse(&["zorvia", "vm", "delete", "my-vm", "--yes"]).unwrap();
        match *cli.command {
            Commands::Vm(VmCommands::Delete { name, yes }) => {
                assert_eq!(name, "my-vm");
                assert!(yes);
            }
            _ => panic!("Expected Delete command"),
        }
    }

    #[test]
    fn test_start_stop_restart() {
        let cli = parse(&["zorvia", "vm", "start", "vm1"]).unwrap();
        assert!(matches!(*cli.command, Commands::Vm(VmCommands::Start { name }) if name == "vm1"));

        let cli = parse(&["zorvia", "vm", "stop", "vm1"]).unwrap();
        assert!(matches!(*cli.command, Commands::Vm(VmCommands::Stop { name }) if name == "vm1"));

        let cli = parse(&["zorvia", "vm", "restart", "vm1"]).unwrap();
        assert!(
            matches!(*cli.command, Commands::Vm(VmCommands::Restart { name }) if name == "vm1")
        );
    }

    #[test]
    fn test_pause_resume() {
        let cli = parse(&["zorvia", "vm", "pause", "vm1"]).unwrap();
        assert!(matches!(*cli.command, Commands::Vm(VmCommands::Pause { name }) if name == "vm1"));

        let cli = parse(&["zorvia", "vm", "resume", "vm1"]).unwrap();
        assert!(matches!(*cli.command, Commands::Vm(VmCommands::Resume { name }) if name == "vm1"));
    }

    #[test]
    fn test_namespace_default() {
        let cli = parse(&["zorvia", "vm", "list"]).unwrap();
        assert_eq!(cli.namespace, "default");
    }

    #[test]
    fn test_namespace_override() {
        let cli = parse(&["zorvia", "--namespace", "prod", "vm", "list"]).unwrap();
        assert_eq!(cli.namespace, "prod");
    }

    #[test]
    fn test_verbose_flag() {
        let cli = parse(&["zorvia", "-v", "vm", "list"]).unwrap();
        assert!(cli.verbose);
    }

    #[test]
    fn test_generate_command() {
        let cli = parse(&[
            "zorvia",
            "template",
            "generate",
            "test-vm",
            "--template",
            "ubuntu",
            "--format",
            "json",
        ])
        .unwrap();
        match *cli.command {
            Commands::Template(TemplateCommands::Generate {
                name,
                template,
                format,
                ..
            }) => {
                assert_eq!(name, "test-vm");
                assert_eq!(template, Some("ubuntu".to_string()));
                assert_eq!(format, "json");
            }
            _ => panic!("Expected Generate command"),
        }
    }

    #[test]
    fn test_templates_command() {
        let cli = parse(&["zorvia", "template", "templates"]).unwrap();
        assert!(matches!(
            *cli.command,
            Commands::Template(TemplateCommands::Templates)
        ));
    }

    #[test]
    fn test_validate_command() {
        let cli = parse(&["zorvia", "template", "validate", "config.yaml"]).unwrap();
        match *cli.command {
            Commands::Template(TemplateCommands::Validate { file }) => {
                assert_eq!(file, "config.yaml")
            }
            _ => panic!("Expected Validate command"),
        }
    }

    #[test]
    fn test_profiles_command() {
        let cli = parse(&["zorvia", "profile", "profiles", "--details"]).unwrap();
        match *cli.command {
            Commands::Profile(ProfileCommands::Profiles { details }) => assert!(details),
            _ => panic!("Expected Profiles command"),
        }
    }

    #[test]
    fn test_health_command() {
        let cli = parse(&["zorvia", "advisor", "health", "my-vm", "--detailed"]).unwrap();
        match *cli.command {
            Commands::Advisor(AdvisorCommands::Health { target, detailed }) => {
                assert_eq!(target, "my-vm");
                assert!(detailed);
            }
            _ => panic!("Expected Health command"),
        }
    }

    #[test]
    fn test_cost_analyze() {
        let cli = parse(&[
            "zorvia",
            "cost",
            "cost-analyze",
            "db-vm",
            "--period",
            "weekly",
        ])
        .unwrap();
        match *cli.command {
            Commands::Cost(CostCommands::CostAnalyze { vm, period, .. }) => {
                assert_eq!(vm, Some("db-vm".to_string()));
                assert_eq!(period, "weekly");
            }
            _ => panic!("Expected CostAnalyze command"),
        }
    }

    #[test]
    fn test_security_scan() {
        let cli = parse(&[
            "zorvia",
            "security",
            "security-scan",
            "web-vm",
            "--scan-type",
            "deep",
            "--containers",
        ])
        .unwrap();
        match *cli.command {
            Commands::Security(SecurityCommands::SecurityScan {
                vm,
                scan_type,
                containers,
                ..
            }) => {
                assert_eq!(vm, "web-vm");
                assert_eq!(scan_type, "deep");
                assert!(containers);
            }
            _ => panic!("Expected SecurityScan command"),
        }
    }

    #[test]
    fn test_tui_command() {
        let cli = parse(&["zorvia", "api", "tui", "--interactive"]).unwrap();
        match *cli.command {
            Commands::Api(ApiCommands::Tui { interactive, .. }) => assert!(interactive),
            _ => panic!("Expected Tui command"),
        }
    }

    #[test]
    fn test_wait_ready_command() {
        let cli = parse(&["zorvia", "guest", "wait-ready", "web-01", "--timeout", "15"]).unwrap();
        match *cli.command {
            Commands::Guest(GuestCommands::WaitReady { name, timeout }) => {
                assert_eq!(name, "web-01");
                assert_eq!(timeout, 15);
            }
            _ => panic!("Expected WaitReady"),
        }
    }

    #[test]
    fn test_wait_image_command() {
        let cli = parse(&[
            "zorvia",
            "guest",
            "wait-image",
            "ubuntu-import",
            "--timeout",
            "30",
        ])
        .unwrap();
        match *cli.command {
            Commands::Guest(GuestCommands::WaitImage { name, timeout }) => {
                assert_eq!(name, "ubuntu-import");
                assert_eq!(timeout, 30);
            }
            _ => panic!("Expected WaitImage"),
        }
    }

    #[test]
    fn test_terraform_scaffold_command() {
        let cli = parse(&[
            "zorvia",
            "dev",
            "terraform-scaffold",
            "--output",
            "/tmp/tf",
            "--url",
            "https://lab:30152",
        ])
        .unwrap();
        match *cli.command {
            Commands::Dev(DevCommands::TerraformScaffold { output, url }) => {
                assert_eq!(output, "/tmp/tf");
                assert_eq!(url, "https://lab:30152");
            }
            _ => panic!("Expected TerraformScaffold"),
        }
    }

    #[test]
    fn test_unknown_command_fails() {
        assert!(parse(&["zorvia", "nonexistent"]).is_err());
    }

    #[test]
    fn test_missing_required_arg_fails() {
        assert!(parse(&["zorvia", "vm", "create"]).is_err()); // name is required
    }

    #[test]
    fn test_clone_command() {
        let cli = parse(&["zorvia", "vm", "clone", "source-vm", "clone-vm"]).unwrap();
        match *cli.command {
            Commands::Vm(VmCommands::Clone { source, target, .. }) => {
                assert_eq!(source, "source-vm");
                assert_eq!(target, "clone-vm");
            }
            _ => panic!("Expected Clone command"),
        }
    }

    #[test]
    fn test_snapshot_create() {
        let cli = parse(&[
            "zorvia",
            "snapshot",
            "snapshot-create",
            "my-vm",
            "--name",
            "snap1",
        ])
        .unwrap();
        match *cli.command {
            Commands::Snapshot(SnapshotCommands::SnapshotCreate { vm, name, .. }) => {
                assert_eq!(vm, "my-vm");
                assert_eq!(name, Some("snap1".to_string()));
            }
            _ => panic!("Expected SnapshotCreate command"),
        }
    }

    #[test]
    fn test_backup_create() {
        let cli = parse(&[
            "zorvia",
            "backup",
            "backup-create",
            "db-vm",
            "--backup-type",
            "incremental",
        ])
        .unwrap();
        match *cli.command {
            Commands::Backup(BackupCommands::BackupCreate {
                vm, backup_type, ..
            }) => {
                assert_eq!(vm, "db-vm");
                assert_eq!(backup_type, "incremental");
            }
            _ => panic!("Expected BackupCreate command"),
        }
    }

    #[test]
    fn test_migrate_command() {
        let cli = parse(&[
            "zorvia",
            "migration",
            "migrate",
            "vm1",
            "--target-node",
            "node2",
            "--plan",
        ])
        .unwrap();
        match *cli.command {
            Commands::Migration(MigrationCommands::Migrate {
                vm,
                target_node,
                plan,
                ..
            }) => {
                assert_eq!(vm, "vm1");
                assert_eq!(target_node, Some("node2".to_string()));
                assert!(plan);
            }
            _ => panic!("Expected Migrate command"),
        }
    }
}
