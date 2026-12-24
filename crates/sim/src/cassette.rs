//! Content-addressed record/replay cassettes for agent traffic.
//!
//! A cassette entry binds one canonical request JSON to the response it
//! produced, stored as `<hash>.json` in a directory. The hash is over the
//! canonical (key-sorted) request serialisation, so replays are
//! deterministic and independent of JSON key order or transport details.
//! Hashing is two independent FNV-1a 64-bit passes with splitmix
//! finalisation — collision-resistant enough for local test cassettes
//! (this is a test-fixture store, not a security boundary).
//!
//! Directory resolution: explicit > `$AGENT_EVAL_CASSETTE_DIR` >
//! `$A2A_CASSETTE_DIR` > `cassettes/`.

use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CassetteEntry {
    pub hash: String,
    pub request: serde_json::Value,
    pub response: serde_json::Value,
    pub status: u16,
}

/// Canonical JSON: object keys sorted recursively, compact separators.
/// Numbers/strings delegate to serde_json's own rendering.
pub fn canonical_json(v: &serde_json::Value) -> String {
    match v {
        serde_json::Value::Null => "null".to_string(),
        serde_json::Value::Bool(b) => b.to_string(),
        serde_json::Value::Number(n) => n.to_string(),
        serde_json::Value::String(s) => serde_json::to_string(s).unwrap_or_else(|_| "\"\"".into()),
        serde_json::Value::Array(a) => {
            let inner: Vec<String> = a.iter().map(canonical_json).collect();
            format!("[{}]", inner.join(","))
        }
        serde_json::Value::Object(m) => {
            let mut keys: Vec<&String> = m.keys().collect();
            keys.sort();
            let inner: Vec<String> = keys
                .iter()
                .map(|k| format!("{}:{}", serde_json::to_string(k).unwrap_or_default(), canonical_json(&m[*k])))
                .collect();
            format!("{{{}}}", inner.join(","))
        }
    }
}

fn fnv1a(bytes: &[u8], mut h: u64) -> u64 {
    for &b in bytes {
        h ^= b as u64;
        h = h.wrapping_mul(0x100_0000_01b3);
    }
    // splitmix64 finaliser so similar requests do not cluster.
    h ^= h >> 30;
    h = h.wrapping_mul(0xbf58_476d_1ce4_e5b9);
    h ^= h >> 27;
    h = h.wrapping_mul(0x94d0_49bb_1331_11eb);
    h ^ (h >> 31)
}

/// Stable content hash of a canonical request (32 hex chars).
pub fn cassette_hash(request: &serde_json::Value) -> String {
    let canon = canonical_json(request);
    let a = fnv1a(canon.as_bytes(), 0xcbf2_9ce4_8422_2325);
    let b = fnv1a(canon.as_bytes(), 0x8422_2325_cbf2_9ce4);
    format!("{a:016x}{b:016x}")
}

#[derive(Debug, Clone)]
pub struct CassetteStore {
    pub dir: PathBuf,
}

impl CassetteStore {
    pub fn new(dir: impl Into<PathBuf>) -> Self {
        Self { dir: dir.into() }
    }

    pub fn from_env() -> Self {
        let dir = std::env::var("AGENT_EVAL_CASSETTE_DIR")
            .ok()
            .filter(|s| !s.is_empty())
            .or_else(|| std::env::var("A2A_CASSETTE_DIR").ok().filter(|s| !s.is_empty()))
            .unwrap_or_else(|| "cassettes".to_string());
        Self::new(dir)
    }

    pub fn path_for(&self, hash: &str) -> PathBuf {
        self.dir.join(format!("{hash}.json"))
    }

    /// Record a request/response pair (record-if-absent: the first
    /// recording wins, so replays stay pinned to the original traffic).
    /// Returns the content hash.
    pub fn record(
        &self,
        request: &serde_json::Value,
        response: &serde_json::Value,
        status: u16,
    ) -> Result<String, String> {
        let hash = cassette_hash(request);
        let path = self.path_for(&hash);
        if path.exists() {
            return Ok(hash);
        }
        std::fs::create_dir_all(&self.dir).map_err(|e| e.to_string())?;
        let entry = CassetteEntry {
            hash: hash.clone(),
            request: request.clone(),
            response: response.clone(),
            status,
        };
        let body = serde_json::to_string_pretty(&entry).map_err(|e| e.to_string())?;
        let tmp = self.dir.join(format!(".{hash}.{}.tmp", std::process::id()));
        std::fs::write(&tmp, body).map_err(|e| e.to_string())?;
        std::fs::rename(&tmp, &path).map_err(|e| e.to_string())?;
        Ok(hash)
    }

    /// Look up the recorded response for a canonical request, if any.
    pub fn lookup(&self, request: &serde_json::Value) -> Option<serde_json::Value> {
        let hash = cassette_hash(request);
        let text = std::fs::read_to_string(self.path_for(&hash)).ok()?;
        let entry: CassetteEntry = serde_json::from_str(&text).ok()?;
        if entry.hash != hash {
            return None;
        }
        Some(entry.response)
    }

    /// Number of cassette files present (0 when the dir does not exist).
    pub fn len(&self) -> usize {
        std::fs::read_dir(&self.dir)
            .map(|rd| {
                rd.flatten()
                    .filter(|e| e.path().extension().is_some_and(|x| x == "json"))
                    .count()
            })
            .unwrap_or(0)
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    pub fn dir(&self) -> &Path {
        &self.dir
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tmp_store(tag: &str) -> CassetteStore {
        let dir = std::env::temp_dir().join(format!(
            "cassette-test-{tag}-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_nanos())
                .unwrap_or(0)
        ));
        CassetteStore::new(dir)
    }

    #[test]
    fn hash_is_key_order_invariant_and_content_sensitive() {
        let a = serde_json::json!({"model": "m", "messages": [{"role": "user", "content": "hi"}], "stream": false});
        let b = serde_json::json!({"stream": false, "messages": [{"content": "hi", "role": "user"}], "model": "m"});
        assert_eq!(cassette_hash(&a), cassette_hash(&b));
        let c = serde_json::json!({"model": "m", "messages": [{"role": "user", "content": "bye"}], "stream": false});
        assert_ne!(cassette_hash(&a), cassette_hash(&c));
    }

    #[test]
    fn record_then_lookup_roundtrips_and_first_recording_wins() {
        let store = tmp_store("roundtrip");
        let req = serde_json::json!({"model": "m", "messages": [{"role": "user", "content": "x"}]});
        let resp1 = serde_json::json!({"choices": [{"message": {"content": "first"}}]});
        let resp2 = serde_json::json!({"choices": [{"message": {"content": "second"}}]});
        let h1 = store.record(&req, &resp1, 200).unwrap();
        let h2 = store.record(&req, &resp2, 200).unwrap();
        assert_eq!(h1, h2);
        assert_eq!(store.lookup(&req), Some(resp1));
        assert_eq!(store.len(), 1);
        let _ = std::fs::remove_dir_all(store.dir());
    }

    #[test]
    fn lookup_miss_and_empty_store() {
        let store = tmp_store("miss");
        assert!(store.is_empty());
        assert!(store.lookup(&serde_json::json!({"a": 1})).is_none());
    }
}
