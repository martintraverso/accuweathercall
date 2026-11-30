//! Shared helpers for integration tests.
#![allow(dead_code)]

use clima::{AccuWeatherClient, Cache};
use std::path::Path;
use wiremock::MockServer;

pub const TEST_KEY: &str = "test-secret-key-123";

pub fn fixture(name: &str) -> String {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures")
        .join(name);
    std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("fixture {}: {e}", path.display()))
}

pub fn client(server: &MockServer) -> AccuWeatherClient {
    AccuWeatherClient::builder()
        .api_key(TEST_KEY)
        .base_url(server.uri())
        .build()
        .expect("client builds")
}

pub fn cached_client(server: &MockServer, cache_dir: &Path) -> AccuWeatherClient {
    AccuWeatherClient::builder()
        .api_key(TEST_KEY)
        .base_url(server.uri())
        .cache(Some(Cache::new(cache_dir)))
        .build()
        .expect("client builds")
}

/// Asserts no file under `dir` contains `needle`, in its name or contents.
pub fn assert_not_in_dir(dir: &Path, needle: &str) {
    for entry in walk(dir) {
        assert!(
            !entry.to_string_lossy().contains(needle),
            "{} contains secret",
            entry.display()
        );
        if let Ok(text) = std::fs::read_to_string(&entry) {
            assert!(
                !text.contains(needle),
                "{} contents contain secret",
                entry.display()
            );
        }
    }
}

fn walk(dir: &Path) -> Vec<std::path::PathBuf> {
    let mut out = Vec::new();
    if let Ok(entries) = std::fs::read_dir(dir) {
        for e in entries.flatten() {
            let p = e.path();
            if p.is_dir() {
                out.extend(walk(&p));
            } else {
                out.push(p);
            }
        }
    }
    out
}
