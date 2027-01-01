// Copyright 2027 Zyvor AI Labs · https://zyvor.dev
// SPDX-License-Identifier: LicenseRef-Zyvor-Production-2.0

//! Locations of the bundled backend, the web UI and the app's data dir.

use serde::{Deserialize, Serialize};
use std::fs;
use std::io::{ErrorKind, Read};
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::mpsc;
use std::thread;
use std::time::Duration;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct AppSettings {
    /// Open this Zorvia server instead of running the bundled one.
    #[serde(default)]
    pub remote_url: Option<String>,
    /// Kubeconfig to use; empty means the default (`~/.kube/config`).
    #[serde(default)]
    pub kubeconfig: Option<String>,
    /// Namespace; empty means "default".
    #[serde(default)]
    pub namespace: Option<String>,
}

pub fn app_data_dir() -> PathBuf {
    dirs::home_dir()
        .map(|h| h.join("Library/Application Support/Zorvia"))
        .unwrap_or_else(|| PathBuf::from(".zorvia-desktop"))
}

pub fn settings_path() -> PathBuf {
    app_data_dir().join("settings.json")
}

/// Creates the data dir, private to this user (it holds the auth database).
pub fn ensure_private_dir(dir: &Path) -> Result<(), String> {
    fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    fs::set_permissions(dir, fs::Permissions::from_mode(0o700)).map_err(|e| e.to_string())
}

/// A missing file means defaults. An unreadable or damaged one is an error:
/// falling back would silently manage a different cluster than the one set up.
fn load_from(path: &Path) -> Result<AppSettings, String> {
    match fs::read_to_string(path) {
        Ok(s) => serde_json::from_str(&s).map_err(|e| {
            format!(
                "{} is damaged ({e}). Open Settings and save again.",
                path.display()
            )
        }),
        Err(e) if e.kind() == ErrorKind::NotFound => Ok(AppSettings::default()),
        Err(e) => Err(format!("could not read {} ({e})", path.display())),
    }
}

pub fn load_settings() -> Result<AppSettings, String> {
    load_from(&settings_path())
}

fn save_to(dir: &Path, settings: &AppSettings) -> Result<(), String> {
    ensure_private_dir(dir)?;
    let json = serde_json::to_string_pretty(settings).map_err(|e| e.to_string())?;
    let tmp = dir.join("settings.json.tmp");
    fs::write(&tmp, json).map_err(|e| e.to_string())?;
    fs::rename(&tmp, dir.join("settings.json")).map_err(|e| e.to_string())
}

/// Validates, normalizes and atomically writes the settings.
pub fn save_settings(settings: AppSettings) -> Result<(), String> {
    let settings = validate(settings, dirs::home_dir().as_deref())?;
    save_to(&app_data_dir(), &settings)
}

/// Only `http(s)` URLs with a host, and no embedded password (the settings
/// file is plain text).
pub fn normalize_remote_url(input: &str) -> Result<String, String> {
    let url = tauri::Url::parse(input.trim())
        .map_err(|_| "Enter a full URL, such as https://zorvia.example.com".to_string())?;
    if !matches!(url.scheme(), "http" | "https") || url.host_str().is_none() {
        return Err("The remote URL must start with https:// or http://".into());
    }
    if !url.username().is_empty() || url.password().is_some() {
        return Err("Leave the user name and password out of the URL".into());
    }
    Ok(url.as_str().trim_end_matches('/').to_string())
}

/// `~` is a shell feature; neither the server nor kube expands it. Handles the
/// `:`-separated list form of `KUBECONFIG`.
pub fn expand_tilde(value: &str, home: Option<&Path>) -> String {
    let Some(home) = home else {
        return value.to_string();
    };
    value
        .split(':')
        .map(|part| match part.strip_prefix("~/") {
            Some(rest) => home.join(rest).display().to_string(),
            None => part.to_string(),
        })
        .collect::<Vec<_>>()
        .join(":")
}

fn validate(s: AppSettings, home: Option<&Path>) -> Result<AppSettings, String> {
    let clean = |v: Option<String>| v.map(|v| v.trim().to_string()).filter(|v| !v.is_empty());
    let remote_url = clean(s.remote_url)
        .map(|u| normalize_remote_url(&u))
        .transpose()?;
    let kubeconfig = clean(s.kubeconfig);
    if let Some(k) = &kubeconfig {
        let expanded = expand_tilde(k, home);
        if !expanded.split(':').any(|p| Path::new(p).is_file()) {
            return Err(format!("No kubeconfig file at {k}"));
        }
    }
    let namespace = clean(s.namespace);
    if let Some(n) = &namespace {
        let ok = n.len() <= 63
            && n.bytes()
                .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
            && !n.starts_with('-')
            && !n.ends_with('-');
        if !ok {
            return Err("A namespace uses lowercase letters, digits and hyphens".into());
        }
    }
    Ok(AppSettings {
        remote_url,
        kubeconfig,
        namespace,
    })
}

/// Bundled `zorvia` binary: `<Resources>/bin/zorvia`. Debug builds also try
/// the repo's `target/release/zorvia` and `PATH`. A release build never does:
/// whatever it runs receives the admin password and signing secret.
pub fn resolve_zorvia_bin(resource_dir: Option<PathBuf>) -> Result<PathBuf, String> {
    if let Some(dir) = resource_dir {
        let p = dir.join("bin/zorvia");
        if p.is_file() {
            return Ok(p);
        }
    }
    if !cfg!(debug_assertions) {
        return Err(
            "The app is incomplete: the bundled server is missing. Reinstall Zorvia.".into(),
        );
    }
    let dev = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../target/release/zorvia");
    if dev.is_file() {
        return Ok(dev);
    }
    Ok(PathBuf::from("zorvia"))
}

/// Bundled web UI (`<Resources>/web`), else the repo's `web/dist`.
pub fn resolve_web_dir(resource_dir: Option<PathBuf>) -> PathBuf {
    if let Some(dir) = resource_dir {
        let p = dir.join("web");
        if p.join("index.html").is_file() {
            return p;
        }
    }
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../web/dist")
}

const PATH_MARK: &str = "__ZORVIA_PATH__";

/// Profile scripts may print things of their own; take what follows the mark.
fn parse_path(output: &str) -> Option<String> {
    let path = output.rsplit_once(PATH_MARK)?.1.trim();
    (!path.is_empty()).then(|| path.to_string())
}

/// A GUI app doesn't inherit the shell PATH, so kubeconfig exec plugins
/// (aws, gke-gcloud-auth-plugin, ...) wouldn't be found. Ask a login shell,
/// but never let a stuck profile script keep the app from starting.
pub fn login_shell_path() -> Option<String> {
    let mut child = Command::new("/bin/zsh")
        .args(["-lc", &format!("printf '{PATH_MARK}%s' \"$PATH\"")])
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .ok()?;
    let mut out = child.stdout.take()?;
    let (tx, rx) = mpsc::channel();
    thread::spawn(move || {
        let mut s = String::new();
        let _ = out.read_to_string(&mut s);
        let _ = tx.send(s);
    });
    let output = rx.recv_timeout(Duration::from_secs(5));
    if output.is_err() {
        let _ = child.kill();
    }
    let _ = child.wait();
    parse_path(&output.ok()?)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn remote_url_is_checked() {
        assert_eq!(
            normalize_remote_url(" https://z.example.com/ ").unwrap(),
            "https://z.example.com"
        );
        assert!(normalize_remote_url("http://10.0.0.2:30152").is_ok());
        for bad in [
            "javascript:alert(1)",
            "file:///etc/passwd",
            "z.example.com",
            "https://a:b@z.example.com",
        ] {
            assert!(normalize_remote_url(bad).is_err(), "{bad}");
        }
    }

    #[test]
    fn tilde_is_expanded_in_each_entry() {
        let home = Path::new("/h");
        assert_eq!(expand_tilde("~/a:/b:~/c", Some(home)), "/h/a:/b:/h/c");
    }

    #[test]
    fn bad_kubeconfig_and_namespace_are_refused() {
        let home = crate::testutil::temp_dir("validate");
        fs::write(home.join("kc"), "x").unwrap();
        let s = |kc: &str, ns: &str| AppSettings {
            remote_url: None,
            kubeconfig: Some(kc.into()),
            namespace: Some(ns.into()),
        };
        assert!(validate(s("~/kc", "vms-1"), Some(&home)).is_ok());
        assert!(validate(s("~/missing", ""), Some(&home)).is_err());
        assert!(validate(s("", "Bad_NS"), Some(&home)).is_err());
    }

    #[test]
    fn damaged_settings_are_not_replaced_by_defaults() {
        let dir = crate::testutil::temp_dir("settings");
        let file = dir.join("settings.json");
        assert!(load_from(&file).unwrap().remote_url.is_none());
        save_to(
            &dir,
            &AppSettings {
                remote_url: Some("https://a".into()),
                ..Default::default()
            },
        )
        .unwrap();
        assert_eq!(
            load_from(&file).unwrap().remote_url.as_deref(),
            Some("https://a")
        );
        fs::write(&file, "{\"remote_url\":").unwrap();
        assert!(load_from(&file).is_err());
    }

    #[test]
    fn profile_noise_is_not_part_of_path() {
        assert_eq!(
            parse_path("hello\n__ZORVIA_PATH__/a:/b").as_deref(),
            Some("/a:/b")
        );
        assert_eq!(parse_path("hello"), None);
    }
}
