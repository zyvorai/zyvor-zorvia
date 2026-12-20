// Copyright 2026 Zyvor AI Labs · https://zyvor.dev
// SPDX-License-Identifier: LicenseRef-Zyvor-Production-2.0

//! `zorvia cloud ...`: command handlers. The planning lives in [`crate::cloud`].

use crate::cli::CloudCommands;
use crate::cloud::{self, CloudSpec, Paths, Provider, Step};
use anyhow::{anyhow, bail, Context, Result};
use std::io::{IsTerminal, Write};
use std::path::Path;

fn subscription_from_env() -> Option<String> {
    ["AZURE_SUBSCRIPTION_ID", "ARM_SUBSCRIPTION_ID"]
        .iter()
        .find_map(|k| std::env::var(k).ok().filter(|v| !v.trim().is_empty()))
}

fn print_plan(heading: &str, steps: &[Step]) {
    println!("{heading}");
    for (i, s) in steps.iter().enumerate() {
        println!("  {:>2}. {}", i + 1, s.title());
        let line = s.display();
        if !line.is_empty() {
            println!("      $ {line}");
        }
    }
}

fn confirm(what: &str, name: &str, yes: bool) -> Result<()> {
    if yes {
        return Ok(());
    }
    if !std::io::stdin().is_terminal() {
        bail!("not running in a terminal: add --yes to {what} without being asked");
    }
    print!("Type the cluster name ({name}) to {what}: ");
    std::io::stdout().flush()?;
    let mut line = String::new();
    std::io::stdin().read_line(&mut line)?;
    if line.trim() != name {
        bail!("not confirmed, nothing was changed");
    }
    Ok(())
}

fn load_spec(root: &Path, name: &str) -> Result<(CloudSpec, Paths)> {
    let paths = Paths::new(root, name);
    let raw = std::fs::read_to_string(&paths.record).with_context(|| {
        format!(
            "no cluster named '{name}' here (looked for {}); see `zorvia cloud list`",
            paths.record.display()
        )
    })?;
    let spec = cloud::spec_from_record(&serde_json::from_str(&raw)?)?;
    Ok((spec, paths))
}

pub fn handle_cloud(cmd: CloudCommands) -> Result<()> {
    let root = cloud::default_root()?;
    match cmd {
        CloudCommands::Create {
            name,
            provider,
            region,
            zone,
            project,
            subscription,
            node_type,
            nodes,
            kubernetes_version,
            chart,
            image_tag,
            allow_cidr,
            dry_run,
            yes,
        } => {
            let provider = Provider::parse(&provider)?;
            let chart = match chart {
                Some(c) => c,
                None if Path::new("charts/zorvia/Chart.yaml").is_file() => "charts/zorvia".to_string(),
                None => bail!(
                    "--chart is required: give the path to charts/zorvia in a checkout of this repository \
                     (run the command from the checkout root and it is found automatically)"
                ),
            };
            let spec = CloudSpec {
                name: name.clone(),
                provider,
                region,
                zone,
                project,
                subscription: subscription.or_else(subscription_from_env),
                node_type,
                nodes,
                kubernetes_version,
                chart,
                image_tag: image_tag.unwrap_or_else(|| env!("CARGO_PKG_VERSION").to_string()),
                allow_cidrs: allow_cidr,
            };
            spec.validate()?;
            let paths = Paths::new(&root, &name);
            let tf = cloud::terraform_on_path();
            let plan = cloud::create_plan(&spec, &paths, tf);

            let missing = cloud::missing_on_path(&plan);
            println!(
                "Cluster '{}' on {}: {} x {} in {} (files in {})",
                spec.name,
                spec.provider.as_str(),
                spec.nodes,
                spec.node_type(),
                spec.region(),
                paths.dir.display()
            );
            if spec.allow_cidrs.is_empty() {
                println!("Warning: no --allow-cidr given, so the console's load balancer accepts connections from anywhere (HTTPS and sign-in still apply).");
            }
            if dry_run {
                print_plan("\nPlan (nothing is created in --dry-run):", &plan);
                if !missing.is_empty() {
                    println!(
                        "\nNot installed here, needed to run it: {}",
                        missing.join(", ")
                    );
                }
                return Ok(());
            }
            if !missing.is_empty() {
                bail!(
                    "install these first (they are not on PATH): {}",
                    missing.join(", ")
                );
            }
            if let Ok(raw) = std::fs::read_to_string(&paths.record) {
                let old: serde_json::Value = serde_json::from_str(&raw)?;
                if old["provider"] != spec.provider.as_str() || old["region"] != spec.region() {
                    bail!(
                        "'{name}' already exists on {} in {}: choose another name, or delete it first",
                        old["provider"].as_str().unwrap_or("?"),
                        old["region"].as_str().unwrap_or("?")
                    );
                }
                println!("'{name}' already exists: continuing it (every step can be repeated).");
            }
            println!(
                "\nThis creates billable cloud resources (cluster, nodes, network, load balancer)."
            );
            confirm("create it", &name, yes)?;
            cloud::write_terraform(&spec, &paths)?;
            std::fs::write(
                &paths.record,
                serde_json::to_string_pretty(&cloud::record(&spec))?,
            )?;
            cloud::run_plan(&plan)?;
            println!(
                "\nDone. Cluster files: {}\nUse it with: export KUBECONFIG={}",
                paths.dir.display(),
                paths.kubeconfig.display()
            );
        }
        CloudCommands::Delete { name, dry_run, yes } => {
            let (spec, paths) = load_spec(&root, &name)?;
            let plan = cloud::delete_plan(&paths, cloud::terraform_on_path());
            if dry_run {
                print_plan("Plan (nothing is deleted in --dry-run):", &plan);
                return Ok(());
            }
            let missing = cloud::missing_on_path(&plan);
            if !missing.is_empty() {
                bail!(
                    "install these first (they are not on PATH): {}",
                    missing.join(", ")
                );
            }
            println!(
                "This deletes cluster '{}' on {} ({}): every VM, every volume and the network. It cannot be undone.",
                spec.name,
                spec.provider.as_str(),
                spec.region()
            );
            confirm("delete it", &name, yes)?;
            cloud::run_plan(&plan)?;
            println!("\nDeleted.");
        }
        CloudCommands::Status { name } => {
            let (_, paths) = load_spec(&root, &name)?;
            cloud::run_plan(&cloud::status_plan(&paths))?;
        }
        CloudCommands::Kubeconfig { name } => {
            let (_, paths) = load_spec(&root, &name)?;
            if !paths.kubeconfig.is_file() {
                return Err(anyhow!("'{name}' has no kubeconfig yet: `zorvia cloud create {name}` did not get that far"));
            }
            println!("{}", paths.kubeconfig.display());
        }
        CloudCommands::List => {
            let Ok(rd) = std::fs::read_dir(&root) else {
                println!("No clusters yet. Create one with `zorvia cloud create`.");
                return Ok(());
            };
            let mut rows = Vec::new();
            for e in rd.flatten() {
                if let Ok(raw) = std::fs::read_to_string(e.path().join("cloud.json")) {
                    if let Ok(v) = serde_json::from_str::<serde_json::Value>(&raw) {
                        rows.push(format!(
                            "{:<24} {:<6} {:<16} {} x {}",
                            v["name"].as_str().unwrap_or("?"),
                            v["provider"].as_str().unwrap_or("?"),
                            v["region"].as_str().unwrap_or("?"),
                            v["nodes"],
                            v["node_type"].as_str().unwrap_or("?")
                        ));
                    }
                }
            }
            rows.sort();
            if rows.is_empty() {
                println!("No clusters yet. Create one with `zorvia cloud create`.");
            } else {
                println!("{:<24} {:<6} {:<16} NODES", "NAME", "CLOUD", "REGION");
                for r in rows {
                    println!("{r}");
                }
            }
        }
    }
    Ok(())
}
