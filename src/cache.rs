//! File-based response cache.
//!
//! Entries are keyed by endpoint path plus sorted query parameters. The API key is sent in a
//! header and is therefore never part of a key. Each entry stores the time it expires, taken
//! from the response's `Expires` header or from a TTL for the endpoint group.

use chrono::{DateTime, Duration, Utc};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};

use crate::error::Result;

/// Default time-to-live for each endpoint group, used when a response has no `Expires` header.
pub mod ttl {
    use chrono::Duration;

    pub fn locations() -> Duration {
        Duration::days(7)
    }
    pub fn metadata() -> Duration {
        Duration::days(7)
    }
    pub fn current() -> Duration {
        Duration::hours(1)
    }
    pub fn daily() -> Duration {
        Duration::hours(6)
    }
    pub fn hourly() -> Duration {
        Duration::hours(1)
    }
    pub fn indices() -> Duration {
        Duration::hours(6)
    }
    pub fn alarms() -> Duration {
        Duration::hours(6)
    }
    pub fn alerts() -> Duration {
        Duration::minutes(15)
    }
    pub fn imagery() -> Duration {
        Duration::minutes(30)
    }
    pub fn tropical() -> Duration {
        Duration::minutes(30)
    }
    pub fn minutecast() -> Duration {
        Duration::minutes(5)
    }
    pub fn lightning() -> Duration {
        Duration::minutes(5)
    }
}

#[derive(Debug, Serialize, Deserialize)]
struct Entry {
    key: String,
    expires_at: DateTime<Utc>,
    body: String,
}

#[derive(Debug, Clone)]
pub struct Cache {
    dir: PathBuf,
}

impl Cache {
    pub fn new(dir: impl Into<PathBuf>) -> Self {
        Self { dir: dir.into() }
    }

    pub fn dir(&self) -> &Path {
        &self.dir
    }

    /// Builds the cache key for a request. `query` must not contain credentials.
    pub fn key_for(path: &str, query: &[(String, String)]) -> String {
        let mut sorted: Vec<_> = query.iter().collect();
        sorted.sort();
        let qs: Vec<String> = sorted.iter().map(|(k, v)| format!("{k}={v}")).collect();
        format!("{path}?{}", qs.join("&"))
    }

    fn file_for(&self, key: &str) -> PathBuf {
        self.dir
            .join(format!("{:016x}.json", fnv1a64(key.as_bytes())))
    }

    /// Returns the cached body if a fresh entry exists. Missing, stale, or corrupt entries are
    /// a miss.
    pub fn get(&self, key: &str) -> Option<String> {
        self.get_at(key, Utc::now())
    }

    pub fn get_at(&self, key: &str, now: DateTime<Utc>) -> Option<String> {
        let raw = fs::read_to_string(self.file_for(key)).ok()?;
        let entry: Entry = serde_json::from_str(&raw).ok()?;
        (entry.key == key && entry.expires_at > now).then_some(entry.body)
    }

    pub fn put(&self, key: &str, body: &str, expires_at: DateTime<Utc>) -> Result<()> {
        fs::create_dir_all(&self.dir)?;
        let entry = Entry {
            key: key.to_owned(),
            expires_at,
            body: body.to_owned(),
        };
        // Write to a temp file, then rename, so readers never see a half-written entry.
        let target = self.file_for(key);
        let tmp = target.with_extension("tmp");
        let bytes = serde_json::to_vec(&entry).map_err(std::io::Error::other)?;
        fs::write(&tmp, bytes)?;
        fs::rename(tmp, target)?;
        Ok(())
    }

    /// Deletes every cache entry and returns how many were removed.
    pub fn clear(&self) -> Result<usize> {
        let entries = match fs::read_dir(&self.dir) {
            Ok(entries) => entries,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(0),
            Err(e) => return Err(e.into()),
        };
        let mut removed = 0;
        for entry in entries {
            let path = entry?.path();
            if path
                .extension()
                .is_some_and(|ext| ext == "json" || ext == "tmp")
            {
                fs::remove_file(&path)?;
                removed += 1;
            }
        }
        Ok(removed)
    }

    /// Computes when an entry expires: the `Expires` header if it parses, otherwise
    /// `now + fallback`.
    pub fn expiry(
        expires_header: Option<&str>,
        now: DateTime<Utc>,
        fallback: Duration,
    ) -> DateTime<Utc> {
        expires_header
            .and_then(|h| DateTime::parse_from_rfc2822(h.trim()).ok())
            .map(|d| d.with_timezone(&Utc))
            .unwrap_or(now + fallback)
    }
}

/// FNV-1a: stable across Rust versions, unlike `DefaultHasher`.
fn fnv1a64(bytes: &[u8]) -> u64 {
    let mut hash: u64 = 0xcbf29ce484222325;
    for b in bytes {
        hash ^= u64::from(*b);
        hash = hash.wrapping_mul(0x100000001b3);
    }
    hash
}

#[cfg(test)]
mod tests {
    use super::*;

    fn q(pairs: &[(&str, &str)]) -> Vec<(String, String)> {
        pairs
            .iter()
            .map(|(k, v)| (k.to_string(), v.to_string()))
            .collect()
    }

    #[test]
    fn key_is_order_independent_and_param_sensitive() {
        let a = Cache::key_for("/p", &q(&[("language", "es-es"), ("metric", "true")]));
        let b = Cache::key_for("/p", &q(&[("metric", "true"), ("language", "es-es")]));
        let c = Cache::key_for("/p", &q(&[("metric", "true"), ("language", "en-us")]));
        assert_eq!(a, b);
        assert_ne!(a, c);
    }

    #[test]
    fn fresh_entry_hits_and_stale_entry_misses() {
        let dir = tempfile::tempdir().unwrap();
        let cache = Cache::new(dir.path());
        let now = Utc::now();
        cache.put("k", "body", now + Duration::minutes(10)).unwrap();
        assert_eq!(cache.get_at("k", now).as_deref(), Some("body"));
        assert_eq!(cache.get_at("k", now + Duration::minutes(11)), None);
    }

    #[test]
    fn corrupt_entry_is_a_miss_and_is_replaced() {
        let dir = tempfile::tempdir().unwrap();
        let cache = Cache::new(dir.path());
        fs::write(cache.file_for("k"), "{not json").unwrap();
        assert_eq!(cache.get("k"), None);
        cache
            .put("k", "new", Utc::now() + Duration::hours(1))
            .unwrap();
        assert_eq!(cache.get("k").as_deref(), Some("new"));
    }

    #[test]
    fn clear_counts_removed_entries() {
        let dir = tempfile::tempdir().unwrap();
        let cache = Cache::new(dir.path().join("nested"));
        assert_eq!(cache.clear().unwrap(), 0);
        let exp = Utc::now() + Duration::hours(1);
        cache.put("a", "1", exp).unwrap();
        cache.put("b", "2", exp).unwrap();
        assert_eq!(cache.clear().unwrap(), 2);
        assert_eq!(cache.get("a"), None);
    }

    #[test]
    fn expiry_uses_header_or_fallback() {
        let now = Utc::now();
        let from_header = Cache::expiry(
            Some("Thu, 30 Aug 2012 14:56:34 GMT"),
            now,
            Duration::hours(1),
        );
        assert_eq!(from_header.to_rfc3339(), "2012-08-30T14:56:34+00:00");
        assert_eq!(
            Cache::expiry(None, now, Duration::hours(1)),
            now + Duration::hours(1)
        );
        assert_eq!(
            Cache::expiry(Some("garbage"), now, Duration::hours(2)),
            now + Duration::hours(2)
        );
    }
}
