// Copyright 2026 Zyvor AI Labs · https://zyvor.dev
// SPDX-License-Identifier: LicenseRef-Zyvor-Production-2.0

use anyhow::Result;
use chrono::Utc;
use jsonwebtoken::{decode, encode, DecodingKey, EncodingKey, Header, Validation};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Role {
    Admin,
    User,
    Viewer,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Claims {
    pub sub: String,
    pub username: String,
    pub role: Role,
    pub exp: usize,
    /// Issue time of this token (seconds). 0 on tokens minted before renewal existed.
    #[serde(default)]
    pub iat: usize,
    /// When the user actually signed in. Renewal keeps it, so a chain of renewed tokens
    /// cannot outlive the maximum session age. 0 on tokens minted before renewal existed.
    #[serde(default)]
    pub auth_time: usize,
    pub jti: String,
    /// Token version — must match `users.token_version` for local accounts.
    #[serde(default)]
    pub tv: u32,
}

pub struct JwtConfig {
    secret: String,
    /// Access-token lifetime in minutes (default 60).
    expiration_minutes: i64,
    /// Longest a session may be kept alive by renewing, counted from sign-in (default 1440).
    max_session_minutes: i64,
}

/// Shortest accepted `ZORVIA_JWT_SECRET` outside lab mode.
pub const MIN_JWT_SECRET_LEN: usize = 32;

impl JwtConfig {
    pub fn new(secret: impl Into<String>) -> Self {
        Self {
            secret: secret.into(),
            expiration_minutes: 60,
            max_session_minutes: 24 * 60,
        }
    }

    pub fn with_expiration_minutes(mut self, minutes: i64) -> Self {
        self.expiration_minutes = minutes.max(1);
        self
    }

    pub fn with_max_session_minutes(mut self, minutes: i64) -> Self {
        self.max_session_minutes = minutes.max(1);
        self
    }

    pub fn secret(&self) -> &str {
        &self.secret
    }

    pub fn from_env() -> Self {
        let secret = match std::env::var("ZORVIA_JWT_SECRET") {
            // An empty or short HMAC key is brute-forceable offline from any
            // issued token, so refuse it (lab mode keeps short lab secrets).
            Ok(s) if s.len() >= MIN_JWT_SECRET_LEN || super::lab_mode() => s,
            other => {
                let fallback = uuid::Uuid::new_v4().to_string();
                match other {
                    Ok(_) => log::error!(
                        "ZORVIA_JWT_SECRET is shorter than {MIN_JWT_SECRET_LEN} bytes; \
                         ignoring it and using an ephemeral secret (tokens reset on restart)"
                    ),
                    Err(_) => log::warn!(
                        "ZORVIA_JWT_SECRET unset; using ephemeral secret (tokens reset on restart)"
                    ),
                }
                fallback
            }
        };
        let minutes = std::env::var("ZORVIA_JWT_TTL_MINUTES")
            .ok()
            .and_then(|s| s.parse().ok())
            .unwrap_or(60)
            .clamp(1, 24 * 60);
        let max_session = std::env::var("ZORVIA_JWT_MAX_SESSION_MINUTES")
            .ok()
            .and_then(|s| s.parse().ok())
            .unwrap_or(24 * 60)
            .clamp(minutes, 30 * 24 * 60);
        Self::new(secret)
            .with_expiration_minutes(minutes)
            .with_max_session_minutes(max_session)
    }

    pub fn generate(
        &self,
        user_id: &str,
        username: &str,
        role: Role,
        token_version: u32,
    ) -> Result<String> {
        let now = Utc::now().timestamp() as usize;
        self.mint(user_id, username, role, token_version, now, now)
    }

    fn mint(
        &self,
        user_id: &str,
        username: &str,
        role: Role,
        token_version: u32,
        now: usize,
        auth_time: usize,
    ) -> Result<String> {
        let mut exp = now + (self.expiration_minutes.max(1) as usize) * 60;
        // A renewed token never outlives the maximum session age.
        exp = exp.min(auth_time + (self.max_session_minutes.max(1) as usize) * 60);
        let claims = Claims {
            sub: user_id.to_string(),
            username: username.to_string(),
            role,
            exp,
            iat: now,
            auth_time,
            jti: uuid::Uuid::new_v4().to_string(),
            tv: token_version,
        };
        Ok(encode(
            &Header::default(),
            &claims,
            &EncodingKey::from_secret(self.secret.as_bytes())?,
        )?)
    }

    /// Mint a fresh token for a session whose current token (`claims`) has already been
    /// validated against the user store. Returns `None` once the session is older than the
    /// maximum session age, so the user has to sign in again.
    pub fn renew(&self, claims: &Claims) -> Result<Option<String>> {
        self.renew_at(claims, Utc::now().timestamp() as usize)
    }

    fn renew_at(&self, claims: &Claims, now: usize) -> Result<Option<String>> {
        // Tokens minted before renewal existed carry no sign-in time: derive it from the expiry.
        let auth_time = if claims.auth_time > 0 {
            claims.auth_time
        } else {
            claims
                .exp
                .saturating_sub((self.expiration_minutes.max(1) as usize) * 60)
        };
        if now >= auth_time + (self.max_session_minutes.max(1) as usize) * 60 {
            return Ok(None);
        }
        Ok(Some(self.mint(
            &claims.sub,
            &claims.username,
            claims.role.clone(),
            claims.tv,
            now,
            auth_time,
        )?))
    }

    pub fn validate(&self, token: &str) -> Result<Claims> {
        let data = decode::<Claims>(
            token,
            &DecodingKey::from_secret(self.secret.as_bytes())?,
            &Validation::default(),
        )?;
        Ok(data.claims)
    }
}

#[cfg(test)]
mod renewal_tests {
    use super::*;

    /// A real, current time: `validate` checks expiry against the wall clock.
    fn t0() -> usize {
        Utc::now().timestamp() as usize
    }

    fn cfg() -> JwtConfig {
        JwtConfig::new("x".repeat(40))
            .with_expiration_minutes(60)
            .with_max_session_minutes(180)
    }

    fn token_at(c: &JwtConfig, now: usize, auth_time: usize) -> Claims {
        let t = c
            .mint("u1", "alice", Role::User, 7, now, auth_time)
            .unwrap();
        c.validate(&t).unwrap()
    }

    #[test]
    fn renewal_keeps_identity_and_sign_in_time_and_extends_expiry() {
        let c = cfg();
        let t0 = t0();
        let old = token_at(&c, t0, t0);
        let t = c.renew_at(&old, t0 + 40 * 60).unwrap().expect("renewed");
        let new = c.validate(&t).unwrap();
        assert_eq!(
            (new.sub.as_str(), new.username.as_str(), new.tv),
            ("u1", "alice", 7)
        );
        assert_eq!(new.role, Role::User);
        assert_eq!(new.auth_time, t0, "sign-in time is carried over");
        assert_eq!(new.iat, t0 + 40 * 60);
        assert_eq!(new.exp, t0 + 40 * 60 + 60 * 60);
        assert_ne!(new.jti, old.jti);
    }

    #[test]
    fn renewal_is_refused_once_the_session_is_older_than_the_maximum() {
        let c = cfg();
        let t0 = t0();
        let old = token_at(&c, t0, t0);
        assert!(c.renew_at(&old, t0 + 180 * 60).unwrap().is_none());
        assert!(c.renew_at(&old, t0 + 179 * 60).unwrap().is_some());
    }

    #[test]
    fn a_renewed_token_never_outlives_the_maximum_session() {
        let c = cfg();
        let t0 = t0();
        let old = token_at(&c, t0, t0);
        let t = c.renew_at(&old, t0 + 150 * 60).unwrap().unwrap();
        let new = c.validate(&t).unwrap();
        assert_eq!(new.exp, t0 + 180 * 60, "capped at sign-in + max session");
    }

    #[test]
    fn tokens_without_a_sign_in_time_use_their_expiry_minus_the_lifetime() {
        let c = cfg();
        let t0 = t0();
        let mut legacy = token_at(&c, t0, t0);
        legacy.auth_time = 0;
        legacy.iat = 0;
        let t = c.renew_at(&legacy, t0 + 30 * 60).unwrap().unwrap();
        assert_eq!(c.validate(&t).unwrap().auth_time, t0);
    }
}
