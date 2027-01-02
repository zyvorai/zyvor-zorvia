// Copyright 2026 Zyvor AI Labs · https://zyvor.dev
// SPDX-License-Identifier: LicenseRef-Zyvor-Production-2.0

//! Right-sizing and idle-VM advice from measured usage. Plain arithmetic over samples the server
//! took itself: nothing is estimated for a VM, or a figure, that was not measured, and no model
//! is involved (a model may only explain the result afterwards).
//!
//! History is kept in memory, so it starts again when the server restarts.

use serde::Serialize;
use std::collections::{HashMap, VecDeque};
use std::sync::{Mutex, OnceLock};

/// How often the server samples each VM.
pub const SAMPLE_INTERVAL_SECS: u64 = 300;
/// Seven days at that rate.
const MAX_SAMPLES: usize = 7 * 24 * 12;
/// A VM is oversized when its 95th percentile stays under these.
const CPU_LOW_PERCENT: f64 = 30.0;
const MEMORY_LOW_PERCENT: f64 = 40.0;
const IDLE_CPU_PERCENT: f64 = 5.0;
/// A suggested size puts the measured 95th percentile at about this use.
const TARGET_PERCENT: f64 = 70.0;

#[derive(Debug, Clone, Copy)]
pub struct Sample {
    /// Unix seconds.
    pub at: u64,
    pub cpu_percent: f64,
    pub memory_percent: Option<f64>,
}

/// What the samples of one VM say.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Measured {
    pub samples: usize,
    pub hours: f64,
    pub cpu_p95: f64,
    pub cpu_max: f64,
    /// `None` unless memory was measured in enough samples.
    pub memory_p95: Option<f64>,
}

#[derive(Debug, Default)]
struct VmHistory {
    /// vCPUs and MiB the samples were taken at: a percentage means nothing across a resize.
    size: (u32, u64),
    samples: VecDeque<Sample>,
}

#[derive(Debug, Default)]
pub struct History(Mutex<HashMap<String, VmHistory>>);

impl History {
    pub fn global() -> &'static History {
        static H: OnceLock<History> = OnceLock::new();
        H.get_or_init(History::default)
    }

    pub fn record(&self, vm: &str, size: (u32, u64), sample: Sample) {
        let mut map = self.0.lock().unwrap_or_else(|e| e.into_inner());
        let h = map.entry(vm.to_string()).or_default();
        if h.size != size {
            h.size = size;
            h.samples.clear();
        }
        h.samples.push_back(sample);
        while h.samples.len() > MAX_SAMPLES {
            h.samples.pop_front();
        }
    }

    /// Drop VMs that no longer exist.
    pub fn retain(&self, names: &[String]) {
        let mut map = self.0.lock().unwrap_or_else(|e| e.into_inner());
        map.retain(|k, _| names.contains(k));
    }

    /// Samples taken at the VM's current size.
    pub fn samples(&self, vm: &str, size: (u32, u64)) -> Vec<Sample> {
        let map = self.0.lock().unwrap_or_else(|e| e.into_inner());
        map.get(vm)
            .filter(|h| h.size == size)
            .map(|h| h.samples.iter().copied().collect())
            .unwrap_or_default()
    }
}

/// `ZORVIA_ADVICE_MIN_HOURS`: how much history advice needs (default 24, 1 to 168).
pub fn min_hours() -> u64 {
    std::env::var("ZORVIA_ADVICE_MIN_HOURS")
        .ok()
        .and_then(|v| v.parse::<u64>().ok())
        .map_or(24, |h| h.clamp(1, 168))
}

fn p95(mut values: Vec<f64>) -> f64 {
    values.sort_by(f64::total_cmp);
    let rank = (values.len() * 95).div_ceil(100).max(1);
    values[rank - 1]
}

/// `None` until the samples span `min_hours` and fill at least half of that time, so a VM seen
/// twice, a day apart, does not count as a day of measurements.
pub fn summarize(samples: &[Sample], min_hours: u64) -> Option<Measured> {
    let (first, last) = (samples.first()?, samples.last()?);
    let span = last.at.saturating_sub(first.at);
    let needed = (min_hours * 3600 / SAMPLE_INTERVAL_SECS / 2) as usize;
    if span < min_hours * 3600 || samples.len() < needed {
        return None;
    }
    let cpu: Vec<f64> = samples.iter().map(|s| s.cpu_percent).collect();
    let memory: Vec<f64> = samples.iter().filter_map(|s| s.memory_percent).collect();
    Some(Measured {
        samples: samples.len(),
        hours: span as f64 / 3600.0,
        cpu_max: cpu.iter().copied().fold(0.0, f64::max),
        cpu_p95: p95(cpu),
        memory_p95: (memory.len() >= needed).then(|| p95(memory)),
    })
}

#[derive(Debug, Clone, PartialEq)]
pub struct Sizing {
    pub cpus: u32,
    pub memory_mib: u64,
}

/// A smaller size, or `None` if nothing should shrink. A figure that was not measured is kept.
pub fn smaller_size(m: &Measured, cpus: u32, memory_mib: u64) -> Option<Sizing> {
    let scale = |current: f64, used_percent: f64| (current * used_percent / TARGET_PERCENT).ceil();
    let new_cpus = if m.cpu_p95 < CPU_LOW_PERCENT {
        (scale(f64::from(cpus), m.cpu_p95) as u32).clamp(1, cpus.max(1))
    } else {
        cpus
    };
    let new_memory = match m.memory_p95 {
        // Whole 256 MiB steps, never under 512 MiB and never more than now.
        Some(p) if p < MEMORY_LOW_PERCENT => ((scale(memory_mib as f64, p) as u64).div_ceil(256)
            * 256)
            .max(512)
            .min(memory_mib),
        _ => memory_mib,
    };
    (new_cpus < cpus || new_memory < memory_mib).then_some(Sizing {
        cpus: new_cpus,
        memory_mib: new_memory,
    })
}

pub fn is_idle(m: &Measured) -> bool {
    m.cpu_p95 < IDLE_CPU_PERCENT
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(hours: u64, cpu: f64, memory: Option<f64>) -> Vec<Sample> {
        (0..=hours * 12)
            .map(|i| Sample {
                at: 1_000 + i * SAMPLE_INTERVAL_SECS,
                cpu_percent: cpu,
                memory_percent: memory,
            })
            .collect()
    }

    #[test]
    fn needs_enough_history() {
        assert_eq!(summarize(&[], 24), None);
        assert_eq!(summarize(&run(23, 1.0, None), 24), None);
        // Two samples a day apart are not a day of measurements.
        let mut two = run(24, 1.0, None);
        two.drain(1..two.len() - 1);
        assert_eq!(summarize(&two, 24), None);
        assert!(summarize(&run(24, 1.0, None), 24).is_some());
    }

    #[test]
    fn sizes_from_the_95th_percentile_and_ignores_a_short_spike() {
        let mut s = run(24, 10.0, Some(20.0));
        s[3].cpu_percent = 100.0;
        let m = summarize(&s, 24).unwrap();
        assert_eq!((m.cpu_p95, m.cpu_max), (10.0, 100.0));
        assert_eq!(
            smaller_size(&m, 8, 16_384),
            Some(Sizing {
                cpus: 2,
                memory_mib: 4_864
            })
        );
        assert!(!is_idle(&m));
    }

    #[test]
    fn unmeasured_memory_is_left_alone_and_busy_vms_are_not_shrunk() {
        let m = summarize(&run(24, 2.0, None), 24).unwrap();
        assert!(is_idle(&m));
        assert_eq!(smaller_size(&m, 4, 8_192).unwrap().memory_mib, 8_192);
        let busy = summarize(&run(24, 80.0, Some(90.0)), 24).unwrap();
        assert_eq!(smaller_size(&busy, 4, 8_192), None);
        let floor = summarize(&run(24, 1.0, Some(1.0)), 24).unwrap();
        assert_eq!(smaller_size(&floor, 1, 512), None);
    }

    #[test]
    fn a_resize_drops_the_old_history() {
        let h = History::default();
        let s = run(1, 50.0, None)[0];
        h.record("a", (4, 4096), s);
        h.record("a", (4, 4096), s);
        assert_eq!(h.samples("a", (4, 4096)).len(), 2);
        assert!(h.samples("a", (2, 4096)).is_empty());
        h.record("a", (2, 4096), s);
        assert_eq!(h.samples("a", (2, 4096)).len(), 1);
        h.retain(&[]);
        assert!(h.samples("a", (2, 4096)).is_empty());
    }
}
