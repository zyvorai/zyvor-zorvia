// Copyright 2026 Zyvor AI Labs · https://zyvor.dev
// SPDX-License-Identifier: LicenseRef-Zyvor-Production-2.0

//! Sign-in abuse controls that run *before* any password hashing or PAM work.
//!
//! * a per-source-IP limiter: a token bucket for failed attempts (401/403) and a
//!   larger one for all attempts, so successes count toward a generous cap;
//! * a global failure budget, so a distributed spray cannot burn unbounded CPU;
//! * [`BoundedMap`], the sharded, size-bounded map used by those trackers and by the
//!   per-username lockout. Insertion into a full shard evicts the oldest entry in
//!   O(1) amortised; nothing scans the whole map under a lock.
//!
//! The client address is the TCP peer. Zorvia has no trusted-proxy setting, so
//! `X-Forwarded-For` is deliberately ignored (a client could forge it). Behind a
//! reverse proxy every client then shares the proxy's address: raise
//! `ZORVIA_LOGIN_IP_FAILS_PER_MIN` / `ZORVIA_LOGIN_IP_ATTEMPTS_PER_MIN`, or set them to
//! 0 to disable the per-IP limit.

use std::collections::{HashMap, VecDeque};
use std::hash::{BuildHasher, Hash, RandomState};
use std::net::{IpAddr, Ipv6Addr};
use std::sync::Mutex;
use std::time::{Duration, Instant};

const SHARDS: usize = 16;

struct Shard<K, V> {
    map: HashMap<K, (V, u64)>,
    order: VecDeque<(K, u64)>,
    seq: u64,
}

/// A sharded map holding at most `SHARDS * per_shard` entries. When a shard is full,
/// inserting a new key evicts the oldest-inserted one.
pub struct BoundedMap<K, V> {
    shards: Vec<Mutex<Shard<K, V>>>,
    hasher: RandomState,
    per_shard: usize,
}

impl<K: Hash + Eq + Clone, V> BoundedMap<K, V> {
    pub fn new(max_total: usize) -> Self {
        let per_shard = (max_total / SHARDS).max(1);
        Self {
            shards: (0..SHARDS)
                .map(|_| {
                    Mutex::new(Shard {
                        map: HashMap::new(),
                        order: VecDeque::new(),
                        seq: 0,
                    })
                })
                .collect(),
            hasher: RandomState::new(),
            per_shard,
        }
    }

    fn shard(&self, k: &K) -> &Mutex<Shard<K, V>> {
        &self.shards[(self.hasher.hash_one(k) as usize) % SHARDS]
    }

    /// Run `f` on the entry for `k`, inserting `init()` first if absent.
    pub fn with<R>(&self, k: &K, init: impl FnOnce() -> V, f: impl FnOnce(&mut V) -> R) -> R {
        let mut g = self.shard(k).lock().unwrap_or_else(|e| e.into_inner());
        let s = &mut *g;
        if !s.map.contains_key(k) {
            // Each queue item is pushed once and popped once, so this loop is
            // amortised O(1); stale items (removed keys) are skipped.
            while s.map.len() >= self.per_shard {
                let Some((old, seq)) = s.order.pop_front() else {
                    break;
                };
                if s.map.get(&old).is_some_and(|(_, q)| *q == seq) {
                    s.map.remove(&old);
                }
            }
            s.seq += 1;
            let seq = s.seq;
            s.order.push_back((k.clone(), seq));
            s.map.insert(k.clone(), (init(), seq));
        }
        let (v, _) = s.map.get_mut(k).expect("just inserted");
        let r = f(v);
        // Removed keys leave stale queue items; keep the queue within 2x the cap.
        if s.order.len() > self.per_shard * 2 {
            let live: VecDeque<_> = s
                .order
                .drain(..)
                .filter(|(k, q)| s.map.get(k).is_some_and(|(_, m)| m == q))
                .collect();
            s.order = live;
        }
        r
    }

    /// Run `f` on an existing entry only.
    pub fn with_existing<R>(&self, k: &K, f: impl FnOnce(&mut V) -> R) -> Option<R> {
        let mut g = self.shard(k).lock().unwrap_or_else(|e| e.into_inner());
        g.map.get_mut(k).map(|(v, _)| f(v))
    }

    pub fn remove(&self, k: &K) {
        let mut g = self.shard(k).lock().unwrap_or_else(|e| e.into_inner());
        g.map.remove(k);
    }

    pub fn is_empty(&self) -> bool {
        self.shards
            .iter()
            .all(|s| s.lock().unwrap_or_else(|e| e.into_inner()).map.is_empty())
    }

    pub fn len(&self) -> usize {
        self.shards
            .iter()
            .map(|s| s.lock().unwrap_or_else(|e| e.into_inner()).map.len())
            .sum()
    }
}

#[derive(Clone, Copy)]
struct Bucket {
    tokens: f64,
    last: Instant,
}

impl Bucket {
    fn full(cap: f64, now: Instant) -> Self {
        Self {
            tokens: cap,
            last: now,
        }
    }
    fn refill(&mut self, cap: f64, per_sec: f64, now: Instant) {
        let dt = now.saturating_duration_since(self.last).as_secs_f64();
        self.tokens = (self.tokens + dt * per_sec).min(cap);
        self.last = now;
    }
    fn wait_secs(&self, per_sec: f64) -> u64 {
        (((1.0 - self.tokens) / per_sec).ceil() as u64).max(1)
    }
}

#[derive(Clone, Copy)]
struct IpState {
    fails: Bucket,
    all: Bucket,
}

#[derive(Clone, Copy, Debug)]
pub struct LoginLimits {
    /// Failed attempts (401/403) per minute per IP; also the burst size. 0 disables.
    pub ip_fails_per_min: u32,
    /// All attempts per minute per IP, successes included. 0 disables.
    pub ip_attempts_per_min: u32,
    /// Failed attempts per minute across all clients. 0 disables.
    pub global_fails_per_min: u32,
}

impl Default for LoginLimits {
    fn default() -> Self {
        Self {
            ip_fails_per_min: 20,
            ip_attempts_per_min: 120,
            global_fails_per_min: 300,
        }
    }
}

impl LoginLimits {
    pub fn from_env() -> Self {
        let d = Self::default();
        let get = |name: &str, def: u32| {
            std::env::var(name)
                .ok()
                .and_then(|v| v.trim().parse().ok())
                .unwrap_or(def)
        };
        Self {
            ip_fails_per_min: get("ZORVIA_LOGIN_IP_FAILS_PER_MIN", d.ip_fails_per_min),
            ip_attempts_per_min: get("ZORVIA_LOGIN_IP_ATTEMPTS_PER_MIN", d.ip_attempts_per_min),
            global_fails_per_min: get("ZORVIA_LOGIN_GLOBAL_FAILS_PER_MIN", d.global_fails_per_min),
        }
    }
}

/// Proof that an attempt was admitted. Pass it to [`LoginLimiter::finish`].
pub struct Admission {
    ip: Option<IpAddr>,
}

pub struct LoginLimiter {
    limits: LoginLimits,
    ips: BoundedMap<IpAddr, IpState>,
    global: Mutex<Bucket>,
}

/// IPv6 clients are tracked per /64, since one host usually owns the whole prefix.
fn normalize(ip: IpAddr) -> IpAddr {
    match ip {
        IpAddr::V6(v6) => match v6.to_ipv4_mapped() {
            Some(v4) => IpAddr::V4(v4),
            None => {
                let o = v6.octets();
                let mut p = [0u8; 16];
                p[..8].copy_from_slice(&o[..8]);
                IpAddr::V6(Ipv6Addr::from(p))
            }
        },
        v4 => v4,
    }
}

fn per_sec(per_min: u32) -> f64 {
    per_min as f64 / 60.0
}

impl LoginLimiter {
    pub fn new(limits: LoginLimits) -> Self {
        Self {
            limits,
            ips: BoundedMap::new(65_536),
            global: Mutex::new(Bucket::full(
                limits.global_fails_per_min as f64,
                Instant::now(),
            )),
        }
    }

    /// Admit or reject an attempt before any password work. One failure token (and one
    /// attempt token) is taken up front so concurrent bursts cannot overshoot; `finish`
    /// refunds the failure token on success. `Err` carries the `Retry-After` seconds.
    pub fn admit(&self, ip: Option<IpAddr>) -> Result<Admission, u64> {
        self.admit_at(ip, Instant::now())
    }

    pub fn admit_at(&self, ip: Option<IpAddr>, now: Instant) -> Result<Admission, u64> {
        let l = self.limits;
        let ip = ip.map(normalize);
        if let Some(ip) = ip {
            if l.ip_fails_per_min > 0 || l.ip_attempts_per_min > 0 {
                let fcap = l.ip_fails_per_min as f64;
                let acap = l.ip_attempts_per_min as f64;
                let verdict = self.ips.with(
                    &ip,
                    || IpState {
                        fails: Bucket::full(fcap, now),
                        all: Bucket::full(acap, now),
                    },
                    |st| {
                        st.fails.refill(fcap, per_sec(l.ip_fails_per_min), now);
                        st.all.refill(acap, per_sec(l.ip_attempts_per_min), now);
                        if l.ip_fails_per_min > 0 && st.fails.tokens < 1.0 {
                            return Err(st.fails.wait_secs(per_sec(l.ip_fails_per_min)));
                        }
                        if l.ip_attempts_per_min > 0 && st.all.tokens < 1.0 {
                            return Err(st.all.wait_secs(per_sec(l.ip_attempts_per_min)));
                        }
                        if l.ip_fails_per_min > 0 {
                            st.fails.tokens -= 1.0;
                        }
                        if l.ip_attempts_per_min > 0 {
                            st.all.tokens -= 1.0;
                        }
                        Ok(())
                    },
                );
                verdict?;
            }
        }
        if l.global_fails_per_min > 0 {
            let cap = l.global_fails_per_min as f64;
            let mut g = self.global.lock().unwrap_or_else(|e| e.into_inner());
            g.refill(cap, per_sec(l.global_fails_per_min), now);
            if g.tokens < 1.0 {
                let wait = g.wait_secs(per_sec(l.global_fails_per_min));
                drop(g);
                // Give back what the per-IP step took: this attempt did no work.
                self.refund_ip(ip, true, true);
                return Err(wait);
            }
            g.tokens -= 1.0;
        }
        Ok(Admission { ip })
    }

    fn refund_ip(&self, ip: Option<IpAddr>, fails: bool, all: bool) {
        let l = self.limits;
        if let Some(ip) = ip {
            self.ips.with_existing(&ip, |st| {
                if fails && l.ip_fails_per_min > 0 {
                    st.fails.tokens = (st.fails.tokens + 1.0).min(l.ip_fails_per_min as f64);
                }
                if all && l.ip_attempts_per_min > 0 {
                    st.all.tokens = (st.all.tokens + 1.0).min(l.ip_attempts_per_min as f64);
                }
            });
        }
    }

    /// Record the outcome. Only 401 and 403 keep their failure token; anything else
    /// (success, 400, 429, 5xx) gets it back. Every attempt keeps its attempt token.
    pub fn finish(&self, adm: Admission, failed: bool) {
        if failed {
            return;
        }
        self.refund_ip(adm.ip, true, false);
        if self.limits.global_fails_per_min > 0 {
            let cap = self.limits.global_fails_per_min as f64;
            let mut g = self.global.lock().unwrap_or_else(|e| e.into_inner());
            g.tokens = (g.tokens + 1.0).min(cap);
        }
    }

    #[cfg(test)]
    fn tracked_ips(&self) -> usize {
        self.ips.len()
    }
}

/// How long a 429 caller should wait, as a header value.
pub fn retry_after_header(secs: u64) -> String {
    secs.clamp(1, 3600).to_string()
}

pub fn lockout_retry_after(d: Duration) -> String {
    retry_after_header(d.as_secs())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ip(n: u8) -> Option<IpAddr> {
        Some(IpAddr::from([203, 0, 113, n]))
    }

    fn small() -> LoginLimiter {
        LoginLimiter::new(LoginLimits {
            ip_fails_per_min: 5,
            ip_attempts_per_min: 50,
            global_fails_per_min: 1000,
        })
    }

    #[test]
    fn per_ip_limit_trips_and_recovers() {
        let l = small();
        let t0 = Instant::now();
        for _ in 0..5 {
            let a = l.admit_at(ip(1), t0).expect("admitted");
            l.finish(a, true);
        }
        let wait = l.admit_at(ip(1), t0).err().expect("tripped");
        assert!((1..=60).contains(&wait));
        // 12 s refills one failure token at 5/min.
        assert!(l.admit_at(ip(1), t0 + Duration::from_secs(13)).is_ok());
        assert!(l.admit_at(ip(1), t0 + Duration::from_secs(13)).is_err());
        assert!(l.admit_at(ip(1), t0 + Duration::from_secs(120)).is_ok());
    }

    #[test]
    fn spraying_many_usernames_from_one_ip_is_throttled_other_ip_unaffected() {
        let l = small();
        let t0 = Instant::now();
        let mut admitted = 0;
        for _ in 0..500 {
            // Each iteration stands for a different username; the IP is what counts.
            if let Ok(a) = l.admit_at(ip(7), t0) {
                admitted += 1;
                l.finish(a, true);
            }
        }
        assert_eq!(admitted, 5);
        assert!(l.admit_at(ip(8), t0).is_ok());
    }

    #[test]
    fn successes_count_toward_the_generous_cap_only() {
        let l = small();
        let t0 = Instant::now();
        for _ in 0..50 {
            let a = l.admit_at(ip(2), t0).expect("admitted");
            l.finish(a, false);
        }
        assert!(l.admit_at(ip(2), t0).is_err());
    }

    #[test]
    fn global_budget_trips_across_ips_and_refunds_ip_tokens() {
        let l = LoginLimiter::new(LoginLimits {
            ip_fails_per_min: 20,
            ip_attempts_per_min: 120,
            global_fails_per_min: 10,
        });
        let t0 = Instant::now();
        for i in 0..10u8 {
            let a = l.admit_at(ip(i), t0).expect("admitted");
            l.finish(a, true);
        }
        assert!(l.admit_at(ip(100), t0).is_err());
        assert!(l.admit_at(ip(101), t0).is_err());
        assert!(l.admit_at(ip(100), t0 + Duration::from_secs(30)).is_ok());
    }

    #[test]
    fn ipv6_is_tracked_per_64() {
        let l = small();
        let t0 = Instant::now();
        let a: IpAddr = "2001:db8::1".parse().unwrap();
        let b: IpAddr = "2001:db8::ffff".parse().unwrap();
        for _ in 0..5 {
            let adm = l.admit_at(Some(a), t0).unwrap();
            l.finish(adm, true);
        }
        assert!(l.admit_at(Some(b), t0).is_err());
    }

    #[test]
    fn zero_disables() {
        let l = LoginLimiter::new(LoginLimits {
            ip_fails_per_min: 0,
            ip_attempts_per_min: 0,
            global_fails_per_min: 0,
        });
        for _ in 0..1000 {
            let a = l.admit_at(ip(1), Instant::now()).unwrap();
            l.finish(a, true);
        }
    }

    #[test]
    fn tracker_is_bounded_under_a_flood_of_unique_keys() {
        let m: BoundedMap<String, u32> = BoundedMap::new(1600);
        let start = Instant::now();
        for i in 0..200_000u32 {
            m.with(&format!("user-{i}"), || 0, |v| *v += 1);
        }
        assert!(!m.is_empty());
        assert!(m.len() <= 1600, "len {}", m.len());
        assert!(
            start.elapsed() < Duration::from_secs(10),
            "took {:?}",
            start.elapsed()
        );
    }

    #[test]
    fn ip_tracker_is_bounded_under_a_flood_of_unique_ips() {
        let l = small();
        let t0 = Instant::now();
        for i in 0..300_000u32 {
            let ip = IpAddr::from(i.to_be_bytes());
            let _ = l.admit_at(Some(ip), t0);
        }
        assert!(l.tracked_ips() <= 65_536);
    }

    #[test]
    fn removed_keys_do_not_grow_the_queue_unboundedly() {
        let m: BoundedMap<u32, u32> = BoundedMap::new(160);
        for i in 0..100_000u32 {
            m.with(&(i % 5), || 0, |v| *v += 1);
            m.remove(&(i % 5));
        }
        let q: usize = m.shards.iter().map(|s| s.lock().unwrap().order.len()).sum();
        assert!(q <= 160 * 2 + 5 * 2, "queue {q}");
    }
}
