//! The in-process attempt limiter for public authentication endpoints.
//!
//! The store bounds a single code to five attempts and the login request path
//! is bounded per email and globally. `/auth/verify` is public, so it needs its
//! own bound before the store lookup. The limiter is per replica; the store's
//! per-code attempt count remains the cross-replica backstop.

use std::collections::BTreeMap;
use std::sync::Mutex;
use std::time::{Duration, Instant};

/// A fixed-window attempt limiter keyed by arbitrary labels.
#[derive(Debug)]
pub struct AttemptLimiter {
    window: Duration,
    attempts: Mutex<BTreeMap<String, Vec<Instant>>>,
}

impl Default for AttemptLimiter {
    fn default() -> Self {
        Self::new(Duration::from_secs(60))
    }
}

impl AttemptLimiter {
    /// Build a limiter with an explicit window.
    #[must_use]
    pub fn new(window: Duration) -> Self {
        Self {
            window,
            attempts: Mutex::new(BTreeMap::new()),
        }
    }

    /// Check every key and record the attempt only when all pass.
    ///
    /// The keys are checked and recorded under one lock, so concurrent callers
    /// cannot all pass the same last slot.
    pub fn allow(&self, limits: &[(&str, usize)]) -> bool {
        let now = Instant::now();
        let Ok(mut attempts) = self.attempts.lock() else {
            return false;
        };
        for entries in attempts.values_mut() {
            entries.retain(|at| now.duration_since(*at) < self.window);
        }
        attempts.retain(|_, entries| !entries.is_empty());
        for (key, limit) in limits {
            let len = attempts.get(*key).map_or(0, Vec::len);
            if len >= *limit {
                return false;
            }
        }
        for (key, _) in limits {
            attempts.entry((*key).to_owned()).or_default().push(now);
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::AttemptLimiter;
    use std::time::Duration;

    #[test]
    fn a_limit_stops_the_next_attempt() {
        let limiter = AttemptLimiter::new(Duration::from_secs(60));
        assert!(limiter.allow(&[("email:a@b.test", 2)]));
        assert!(limiter.allow(&[("email:a@b.test", 2)]));
        assert!(!limiter.allow(&[("email:a@b.test", 2)]));
        assert!(limiter.allow(&[("email:other@b.test", 2)]));
    }

    #[test]
    fn a_failed_global_check_does_not_record_the_email_key() {
        let limiter = AttemptLimiter::new(Duration::from_secs(60));
        assert!(limiter.allow(&[("global", 1), ("email:a@b.test", 2)]));
        assert!(!limiter.allow(&[("global", 1), ("email:a@b.test", 2)]));
        assert!(limiter.allow(&[("email:a@b.test", 2)]));
    }
}
