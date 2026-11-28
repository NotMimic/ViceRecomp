//! Integration sketch for the VIctory source tree.
//!
//! This file is a design starting point, not a drop-in patch: wire calls at
//! the actual pipeline/frame lifecycle points after reviewing the checked-out
//! VIctory revision.

use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;

#[derive(Default)]
pub struct ShaderCounters {
    pub pipeline_objects: AtomicU64,
    pub pending_pipelines: AtomicU64,
    pub vertex_shaders: AtomicU64,
    pub pixel_shaders: AtomicU64,
    pub compute_shaders: AtomicU64,
    pub cache_hits: AtomicU64,
    pub cache_misses: AtomicU64,
    pub translation_failures: AtomicU64,
    pub translation_time_ns_total: AtomicU64,
    pub translation_count: AtomicU64,
}

impl ShaderCounters {
    pub fn record_translation(&self, elapsed: Duration, cache_hit: bool, succeeded: bool) {
        self.translation_count.fetch_add(1, Ordering::Relaxed);
        self.translation_time_ns_total.fetch_add(
            elapsed.as_nanos().min(u64::MAX as u128) as u64,
            Ordering::Relaxed,
        );
        if cache_hit {
            self.cache_hits.fetch_add(1, Ordering::Relaxed);
        } else {
            self.cache_misses.fetch_add(1, Ordering::Relaxed);
        }
        if !succeeded {
            self.translation_failures.fetch_add(1, Ordering::Relaxed);
        }
    }

    pub fn average_translation_ms(&self) -> Option<f64> {
        let count = self.translation_count.load(Ordering::Relaxed);
        if count == 0 { return None; }
        let total = self.translation_time_ns_total.load(Ordering::Relaxed);
        Some(total as f64 / count as f64 / 1_000_000.0)
    }

    pub fn cache_hit_rate(&self) -> Option<f64> {
        let hits = self.cache_hits.load(Ordering::Relaxed);
        let misses = self.cache_misses.load(Ordering::Relaxed);
        let total = hits + misses;
        (total > 0).then_some(hits as f64 / total as f64 * 100.0)
    }
}
