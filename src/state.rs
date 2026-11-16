use sqlx::SqlitePool;
use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use tera::Tera;

/// Inner application state holding shared services.
pub struct AppStateInner {
    pub tera: Tera,
    pub db: SqlitePool,
    /// Brevo transactional email API key (empty string = dev skip mode).
    pub brevo_api_key: String,
    /// Fixed-window, per-IP rate limiter for auth / quest endpoints.
    pub rate: RateLimiter,
    /// Global daily budget for outgoing confirmation emails. Protects the
    /// Brevo free tier (300/day) from being burned by registration spam.
    pub email_budget: DailyCounter,
}

/// AppState is an Arc wrapper around AppStateInner.
///
/// This provides single-heap-allocation sharing across all Axum handlers,
/// and transparent field access via `std::ops::Deref`.
pub type AppState = Arc<AppStateInner>;

/// Fixed-window rate limiter keyed by an arbitrary string (IP + bucket).
///
/// In-memory on purpose: the app is a single-process SQLite service, and a
/// restart resetting the counters is acceptable. The map is pruned
/// opportunistically so a long-running process cannot leak memory.
#[derive(Default)]
pub struct RateLimiter {
    buckets: Mutex<HashMap<String, (Instant, u32)>>,
}

impl RateLimiter {
    /// Returns `true` when the request is allowed, `false` when the window is
    /// exhausted. `window` is the length of the fixed window.
    pub fn check(&self, key: &str, limit: u32, window: Duration) -> bool {
        let now = Instant::now();
        let mut buckets = self.buckets.lock().unwrap_or_else(|e| e.into_inner());

        // Opportunistic cleanup: expired buckets are useless and an attacker
        // rotating IPs could otherwise grow the map without bound.
        if buckets.len() > 4096 {
            buckets.retain(|_, (start, _)| now.duration_since(*start) < window);
        }

        let entry = buckets.entry(key.to_string()).or_insert((now, 0));
        if now.duration_since(entry.0) >= window {
            *entry = (now, 0);
        }
        if entry.1 >= limit {
            return false;
        }
        entry.1 += 1;
        true
    }
}

/// Calendar-day counter (UTC). Used as a global cap on outgoing emails.
pub struct DailyCounter {
    limit: u32,
    state: Mutex<(String, u32)>,
}

impl DailyCounter {
    pub fn new(limit: u32) -> Self {
        Self { limit, state: Mutex::new((String::new(), 0)) }
    }

    /// Consume one unit of today's budget. Returns `false` when exhausted.
    pub fn try_consume(&self) -> bool {
        let today = chrono::Utc::now().format("%Y-%m-%d").to_string();
        let mut guard = self.state.lock().unwrap_or_else(|e| e.into_inner());
        if guard.0 != today {
            *guard = (today, 0);
        }
        if guard.1 >= self.limit {
            return false;
        }
        guard.1 += 1;
        true
    }
}
