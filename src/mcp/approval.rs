// Copyright 2026 Zyvor AI Labs · https://zyvor.dev
// SPDX-License-Identifier: LicenseRef-Zyvor-Production-2.0

//! Approval tokens for destructive MCP tools.
//!
//! `plan_change` previews a destructive action and returns a token. The destructive tool then
//! accepts `approval_token` in place of `confirm: true`. A token is
//!
//! * HMAC-SHA256 signed with a key derived from the server's JWT secret (so it cannot be minted
//!   by a client, and every replica sharing `ZORVIA_JWT_SECRET` can verify it),
//! * bound to the caller identity, the tool name and a digest of the arguments,
//! * short-lived ([`TOKEN_TTL_SECS`]),
//! * single-use: the token id is remembered in a bounded in-memory map until it expires.
//!
//! A token authorizes nothing by itself. The REST layer still checks the caller's permissions
//! when the destructive call is replayed, so a token can never widen what a credential may do.
//! The replay map is per process: with several replicas a token is single-use per replica, not
//! cluster-wide, and it is forgotten on restart (an ephemeral JWT secret also invalidates
//! outstanding tokens on restart, which is the safe direction).

use crate::volume_encryption::cloud_kms::hmac_sha256;
use base64::{engine::general_purpose::URL_SAFE_NO_PAD as B64, Engine};
use serde_json::{json, Map, Value};
use std::collections::HashMap;
use std::sync::{Mutex, OnceLock};
use subtle::ConstantTimeEq;

/// How long an approval token stays valid.
pub const TOKEN_TTL_SECS: u64 = 300;
/// Most outstanding (used or unexpired) token ids remembered at once.
const MAX_REMEMBERED: usize = 10_000;
const PREFIX: &str = "zat1";

/// Argument names that are not part of what the user approved.
const UNBOUND_ARGS: &[&str] = &["confirm", "approval_token"];

/// Remembers consumed token ids until they would have expired anyway.
#[derive(Default)]
pub struct ReplayStore {
    used: Mutex<HashMap<String, u64>>,
}

impl ReplayStore {
    pub fn new() -> Self {
        Self::default()
    }

    /// Process-wide store used by the real endpoint.
    pub fn global() -> &'static ReplayStore {
        static STORE: OnceLock<ReplayStore> = OnceLock::new();
        STORE.get_or_init(ReplayStore::new)
    }

    /// Marks `jti` as used. `false` if it already was, or if the store is full of live entries
    /// (fail closed rather than forget an id that could be replayed).
    fn consume(&self, jti: &str, exp: u64, now: u64) -> bool {
        let mut used = self.used.lock().unwrap_or_else(|e| e.into_inner());
        if used.contains_key(jti) {
            return false;
        }
        if used.len() >= MAX_REMEMBERED {
            used.retain(|_, e| *e > now);
            if used.len() >= MAX_REMEMBERED {
                return false;
            }
        }
        used.insert(jti.to_string(), exp);
        true
    }

    #[cfg(test)]
    fn len(&self) -> usize {
        self.used.lock().unwrap().len()
    }
}

/// Key for approval tokens, derived from the server secret so the JWT key is never used directly.
pub fn derive_key(server_secret: &str) -> [u8; 32] {
    hmac_sha256(server_secret.as_bytes(), b"zorvia-mcp-approval-v1")
}

fn hex(b: &[u8]) -> String {
    b.iter().map(|x| format!("{x:02x}")).collect()
}

fn canonical(v: &Value, out: &mut String) {
    match v {
        Value::Object(m) => {
            let mut keys: Vec<&String> = m.keys().collect();
            keys.sort();
            out.push('{');
            for k in keys {
                out.push_str(&Value::String(k.clone()).to_string());
                out.push(':');
                canonical(&m[k], out);
                out.push(',');
            }
            out.push('}');
        }
        Value::Array(a) => {
            out.push('[');
            for x in a {
                canonical(x, out);
                out.push(',');
            }
            out.push(']');
        }
        other => out.push_str(&other.to_string()),
    }
}

/// Digest of the arguments the user approves (minus `confirm` / `approval_token`).
pub fn args_digest(key: &[u8; 32], args: &Map<String, Value>) -> String {
    let bound: Map<String, Value> = args
        .iter()
        .filter(|(k, v)| !UNBOUND_ARGS.contains(&k.as_str()) && !v.is_null())
        .map(|(k, v)| (k.clone(), v.clone()))
        .collect();
    let mut s = String::from("args:");
    canonical(&Value::Object(bound), &mut s);
    hex(&hmac_sha256(key, s.as_bytes()))
}

fn sign(key: &[u8; 32], payload_b64: &str) -> [u8; 32] {
    hmac_sha256(key, format!("{PREFIX}.{payload_b64}").as_bytes())
}

/// Issue a token for `caller` to run `tool` with `args`. Returns the token and its expiry (unix s).
pub fn issue(
    key: &[u8; 32],
    caller: &str,
    tool: &str,
    args: &Map<String, Value>,
    now: u64,
) -> (String, u64) {
    use rand::RngExt;
    let exp = now + TOKEN_TTL_SECS;
    let jti = format!("{:032x}", rand::rng().random::<u128>());
    let payload = json!({
        "jti": jti, "exp": exp, "sub": caller, "tool": tool,
        "args": args_digest(key, args),
    });
    let payload_b64 = B64.encode(payload.to_string());
    let mac = B64.encode(sign(key, &payload_b64));
    (format!("{PREFIX}.{payload_b64}.{mac}"), exp)
}

/// Check a token against the call it is presented for and consume it. Any failure leaves the call
/// refused; the message is safe to show the model.
pub fn verify_and_consume(
    key: &[u8; 32],
    store: &ReplayStore,
    token: &str,
    caller: &str,
    tool: &str,
    args: &Map<String, Value>,
    now: u64,
) -> Result<(), &'static str> {
    const BAD: &str = "approval_token is not valid";
    let mut parts = token.split('.');
    let (Some(p), Some(payload_b64), Some(mac_b64), None) =
        (parts.next(), parts.next(), parts.next(), parts.next())
    else {
        return Err(BAD);
    };
    if p != PREFIX {
        return Err(BAD);
    }
    let mac = B64.decode(mac_b64).map_err(|_| BAD)?;
    if !bool::from(mac.as_slice().ct_eq(&sign(key, payload_b64))) {
        return Err(BAD);
    }
    let payload: Value = B64
        .decode(payload_b64)
        .ok()
        .and_then(|b| serde_json::from_slice(&b).ok())
        .ok_or(BAD)?;
    let exp = payload.get("exp").and_then(Value::as_u64).ok_or(BAD)?;
    if now >= exp {
        return Err("approval_token has expired; call plan_change again");
    }
    if payload.get("sub").and_then(Value::as_str) != Some(caller) {
        return Err("approval_token was issued to a different caller");
    }
    if payload.get("tool").and_then(Value::as_str) != Some(tool) {
        return Err("approval_token was issued for a different tool");
    }
    let want = args_digest(key, args);
    let have = payload.get("args").and_then(Value::as_str).unwrap_or("");
    if !bool::from(have.as_bytes().ct_eq(want.as_bytes())) {
        return Err("approval_token was issued for different arguments");
    }
    let jti = payload.get("jti").and_then(Value::as_str).ok_or(BAD)?;
    if !store.consume(jti, exp, now) {
        return Err(
            "approval_token was already used (or too many are outstanding); call plan_change again",
        );
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn args(v: Value) -> Map<String, Value> {
        v.as_object().unwrap().clone()
    }

    fn key() -> [u8; 32] {
        derive_key("a-test-secret-that-is-long-enough-0123456789")
    }

    #[test]
    fn round_trip_then_single_use() {
        let k = key();
        let st = ReplayStore::new();
        let a = args(json!({"name":"web-1"}));
        let (t, exp) = issue(&k, "tok:1", "delete_vm", &a, 1000);
        assert_eq!(exp, 1000 + TOKEN_TTL_SECS);
        assert!(verify_and_consume(&k, &st, &t, "tok:1", "delete_vm", &a, 1001).is_ok());
        let again = verify_and_consume(&k, &st, &t, "tok:1", "delete_vm", &a, 1002);
        assert!(again.unwrap_err().contains("already used"));
    }

    #[test]
    fn bound_to_caller_tool_and_arguments() {
        let k = key();
        let st = ReplayStore::new();
        let a = args(json!({"name":"web-1"}));
        let (t, _) = issue(&k, "tok:1", "delete_vm", &a, 1000);
        assert!(
            verify_and_consume(&k, &st, &t, "tok:2", "delete_vm", &a, 1001)
                .unwrap_err()
                .contains("different caller")
        );
        assert!(
            verify_and_consume(&k, &st, &t, "tok:1", "delete_snapshot", &a, 1001)
                .unwrap_err()
                .contains("different tool")
        );
        let other = args(json!({"name":"web-2"}));
        assert!(
            verify_and_consume(&k, &st, &t, "tok:1", "delete_vm", &other, 1001)
                .unwrap_err()
                .contains("different arguments")
        );
        // none of the failed attempts consumed it
        assert_eq!(st.len(), 0);
        assert!(verify_and_consume(&k, &st, &t, "tok:1", "delete_vm", &a, 1001).is_ok());
    }

    #[test]
    fn confirm_and_token_args_are_not_bound_and_key_order_is_irrelevant() {
        let k = key();
        let st = ReplayStore::new();
        let (t, _) = issue(
            &k,
            "c",
            "revert_snapshot",
            &args(json!({"name":"a","id":"s"})),
            10,
        );
        let presented = args(json!({"id":"s","approval_token":"x","confirm":false,"name":"a"}));
        assert!(verify_and_consume(&k, &st, &t, "c", "revert_snapshot", &presented, 11).is_ok());
    }

    #[test]
    fn expires() {
        let k = key();
        let st = ReplayStore::new();
        let a = args(json!({"name":"a"}));
        let (t, exp) = issue(&k, "c", "delete_vm", &a, 0);
        assert!(verify_and_consume(&k, &st, &t, "c", "delete_vm", &a, exp)
            .unwrap_err()
            .contains("expired"));
        assert!(verify_and_consume(&k, &st, &t, "c", "delete_vm", &a, exp - 1).is_ok());
    }

    #[test]
    fn forged_or_tampered_tokens_are_rejected() {
        let k = key();
        let st = ReplayStore::new();
        let a = args(json!({"name":"a"}));
        let (t, _) = issue(&k, "c", "delete_vm", &a, 0);
        // signed with a different server secret
        let other = derive_key("another-secret-another-secret-0123456789");
        assert!(verify_and_consume(&other, &st, &t, "c", "delete_vm", &a, 1).is_err());
        // tampered payload keeps the old mac
        let mut parts: Vec<&str> = t.split('.').collect();
        let forged = B64.encode(
            json!({"jti":"x","exp":u64::MAX,"sub":"c","tool":"delete_vm","args":args_digest(&k,&a)})
                .to_string(),
        );
        parts[1] = &forged;
        assert!(verify_and_consume(&k, &st, &parts.join("."), "c", "delete_vm", &a, 1).is_err());
        for junk in ["", "zat1", "zat1.a", "zat1.a.b.c", "nope.a.b", "zat1.!!.!!"] {
            assert!(
                verify_and_consume(&k, &st, junk, "c", "delete_vm", &a, 1).is_err(),
                "{junk}"
            );
        }
    }

    #[test]
    fn replay_store_is_bounded_and_fails_closed() {
        let st = ReplayStore::new();
        for i in 0..MAX_REMEMBERED {
            assert!(st.consume(&format!("j{i}"), 1_000, 0));
        }
        // full of live entries: refuse rather than forget
        assert!(!st.consume("overflow", 1_000, 10));
        // once they expire, space is reclaimed
        assert!(st.consume("overflow", 3_000, 2_000));
        assert!(st.len() <= MAX_REMEMBERED);
    }
}
