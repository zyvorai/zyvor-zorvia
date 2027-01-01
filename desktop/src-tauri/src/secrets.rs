// Copyright 2027 Zyvor AI Labs · https://zyvor.dev
// SPDX-License-Identifier: LicenseRef-Zyvor-Production-2.0

//! Admin credentials generated on first run and kept in the login Keychain.

use rand::distr::{Alphanumeric, SampleString};
use std::io::Write;
use std::path::Path;
use std::process::{Command, Stdio};

const SERVICE: &str = "dev.zyvor.zorvia.desktop";
const SECURITY: &str = "/usr/bin/security";
/// `security` exit status for errSecItemNotFound.
const ITEM_NOT_FOUND: i32 = 44;

/// `Ok(None)` only when the item does not exist. Any other failure (locked
/// keychain, access denied) is an error, so a stored secret is never replaced
/// just because it could not be read.
fn read(tool: &Path, account: &str) -> Result<Option<String>, String> {
    let out = Command::new(tool)
        .args(["find-generic-password", "-s", SERVICE, "-a", account, "-w"])
        .stdin(Stdio::null())
        .output()
        .map_err(|e| format!("could not run security: {e}"))?;
    if out.status.success() {
        let v = String::from_utf8_lossy(&out.stdout).trim().to_string();
        return Ok((!v.is_empty()).then_some(v));
    }
    match out.status.code() {
        Some(ITEM_NOT_FOUND) => Ok(None),
        _ => Err(format!("keychain read failed ({})", out.status)),
    }
}

/// The secret goes to `security -i` on stdin: arguments are visible to every
/// local process through `ps`. `value` must be alphanumeric (no quoting).
fn write(tool: &Path, account: &str, value: &str) -> Result<(), String> {
    let mut child = Command::new(tool)
        .arg("-i")
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .spawn()
        .map_err(|e| e.to_string())?;
    let line = format!("add-generic-password -U -s {SERVICE} -a {account} -w {value}\n");
    child
        .stdin
        .take()
        .ok_or("no stdin")?
        .write_all(line.as_bytes())
        .map_err(|e| e.to_string())?;
    let status = child.wait().map_err(|e| e.to_string())?;
    // `security -i` can exit 0 after a failed command, so read it back.
    if status.success() && read(tool, account)?.as_deref() == Some(value) {
        Ok(())
    } else {
        Err("keychain write failed".into())
    }
}

fn get_or_create_with(tool: &Path, account: &str) -> Result<String, String> {
    if let Some(v) = read(tool, account)? {
        return Ok(v);
    }
    let v = Alphanumeric.sample_string(&mut rand::rng(), 32);
    write(tool, account, &v)?;
    Ok(v)
}

/// Returns the stored secret, creating a random 32-char one on first use.
pub fn get_or_create(account: &str) -> Result<String, String> {
    get_or_create_with(Path::new(SECURITY), account)
}

pub fn admin_password() -> Result<String, String> {
    get_or_create("admin-password")
}

pub fn jwt_secret() -> Result<String, String> {
    get_or_create("jwt-secret")
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::os::unix::fs::PermissionsExt;
    use std::path::PathBuf;

    /// A stand-in for `/usr/bin/security`; the real keychain is never touched.
    fn fake(dir: &Path, find: &str) -> PathBuf {
        let tool = dir.join("security");
        let script = format!(
            "#!/bin/sh\nd='{d}'\necho \"$*\" >> \"$d/argv\"\nif [ \"$1\" = -i ]; then read -r line; echo \"${{line##* }}\" > \"$d/item\"; exit 0; fi\n{find}\n",
            d = dir.display()
        );
        fs::write(&tool, script).unwrap();
        fs::set_permissions(&tool, fs::Permissions::from_mode(0o755)).unwrap();
        tool
    }

    #[test]
    fn creates_once_and_keeps_the_secret_out_of_argv() {
        let dir = crate::testutil::temp_dir("secrets-new");
        let tool = fake(&dir, "[ -f \"$d/item\" ] && cat \"$d/item\" || exit 44");
        let first = get_or_create_with(&tool, "admin-password").unwrap();
        assert_eq!(first.len(), 32);
        assert_eq!(get_or_create_with(&tool, "admin-password").unwrap(), first);
        assert!(!fs::read_to_string(dir.join("argv"))
            .unwrap()
            .contains(&first));
    }

    #[test]
    fn a_failed_read_never_overwrites() {
        let dir = crate::testutil::temp_dir("secrets-denied");
        let tool = fake(&dir, "exit 128");
        assert!(get_or_create_with(&tool, "admin-password").is_err());
        assert!(!dir.join("item").exists());
    }
}
