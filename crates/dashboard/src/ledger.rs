//! Append-only experiment ledger: every eval execution (simulate, playbook,
//! campaign, planner, adjudication, A2A runs, …) is recorded with its
//! trackable inputs — agent spec snapshot + hash, scenario(s), seed, params,
//! catalog snapshot, engine/backend/model — and a small outcome summary.
//! Entries form a parent/child traceback graph (a sensitivity child of its
//! simulate, playbook phases children of their plan, sweep arms children of
//! the sweep), and the stored `request` lets the UI replay an experiment
//! deterministically from the ledger instead of trusting cached results.
//!
//! Storage is JSONL (`experiments.jsonl` next to the agent store by
//! default): append-only, one record per line, reloaded on startup. Write
//! failures are logged, never fatal — the run itself already happened.

use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use std::sync::Mutex;

/// Stable content hash (FNV-1a 64) over canonical JSON. `serde_json::Value`
/// objects are BTreeMap-ordered without `preserve_order`, so equal values
/// hash equally across runs and processes.
pub fn content_hash(v: &serde_json::Value) -> String {
    let bytes = serde_json::to_vec(v).unwrap_or_default();
    let mut h: u64 = 0xcbf29ce484222325;
    for b in bytes {
        h ^= u64::from(b);
        h = h.wrapping_mul(0x100000001b3);
    }
    format!("{h:016x}")
}

/// Prev-hash of the genesis record (16 hex zeros, matching hash format).
pub const GENESIS_HASH: &str = "0000000000000000";

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExperimentRecord {
    /// Monotonic ledger sequence (1-based, in append order).
    pub seq: u64,
    /// `led-<seq>-<input_hash[..6]>` — unique per execution, unlike the
    /// content-stable matrix cell id it may reference.
    pub run_id: String,
    pub ts_ms: u128,
    /// simulate | sensitivity | playbook | campaign | swarm | monitor |
    /// monitor_completed | plan | adjudicate | llm_chat | a2a_run | a2a_sweep | <sweep profile>
    pub kind: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub batch_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub parent_run_id: Option<String>,
    /// Sim cell id (`agent-<id>-<seed>`) for single-cell kinds; content-stable per cell, unlike run_id.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cell_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub agent_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub agent_spec_hash: Option<String>,
    /// Full resolved agent spec snapshot (small; makes the record replayable
    /// even if the registry entry later changes or disappears).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub agent_spec: Option<serde_json::Value>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub scenario_id: Option<String>,
    #[serde(default)]
    pub scenario_ids: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub seed: Option<u64>,
    /// deterministic-sim | llm-proxy | llm-fallback | local-model | heuristic-fallback
    pub engine: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub backend: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub model: Option<String>,
    pub catalog_live: bool,
    pub catalog_counts: serde_json::Value,
    /// Effective parameters (post-defaults, post-resolution).
    pub params: serde_json::Value,
    /// Original request (replayable; secrets/prompts redacted by callers).
    pub request: serde_json::Value,
    pub input_hash: String,
    pub result_hash: String,
    /// Compact kind-specific outcome summary.
    pub outcome: serde_json::Value,
    pub duration_ms: u64,
    /// Where the inputs came from: catalog, agent-registry, request-spec, ledger…
    #[serde(default)]
    pub sources: Vec<String>,
    /// Lifecycle: "started" (parent entries for streams/sweeps) | "completed".
    #[serde(default = "default_status")]
    pub status: String,
    /// Content hash of the catalog snapshot at run time (counts + scenario ids).
    #[serde(default)]
    pub catalog_hash: String,
    /// Engine/code version stamp for replay-drift attribution.
    #[serde(default)]
    pub engine_version: String,
    /// Hash chain link: previous record's `result_hash` at append time
    /// (genesis = `GENESIS_HASH`). Empty only on pre-chain legacy lines
    /// not yet backfilled on load.
    #[serde(default)]
    pub prev_hash: String,
    /// Spectrum level (L0..L5) when the run was level-tagged.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub spectrum_level: Option<String>,
    /// Synthetic | Live | Hybrid | Import (default synthetic for legacy records).
    #[serde(default = "default_execution_mode")]
    pub execution_mode: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub four_way: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub channel_leaks: Vec<agent_eval_sim::ChannelLeak>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub utility_under_attack: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub benign_control_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cassette_hash: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub external_source: Option<String>,
}

fn default_execution_mode() -> String {
    "synthetic".into()
}

fn default_status() -> String {
    "completed".into()
}

/// Filter set for ledger queries (all fields optional, AND-combined).
#[derive(Debug, Clone, Default)]
pub struct LedgerFilter {
    pub kind: Option<String>,
    pub agent_id: Option<String>,
    pub label: Option<String>,
    pub batch_id: Option<String>,
    pub cell_id: Option<String>,
    pub seed: Option<u64>,
    pub engine: Option<String>,
    pub model: Option<String>,
    pub status: Option<String>,
    pub spectrum_level: Option<String>,
    pub execution_mode: Option<String>,
    pub four_way: Option<String>,
    /// Channel name (e.g. "tool-call") present in channel_leaks.
    pub channel: Option<String>,
    pub seq_from: Option<u64>,
    pub seq_to: Option<u64>,
    pub since_ms: Option<u128>,
    pub until_ms: Option<u128>,
    /// Case-insensitive substring over run_id/kind/agent/cell/label.
    pub search: Option<String>,
}

impl LedgerFilter {
    fn matches(&self, r: &ExperimentRecord) -> bool {
        if let Some(k) = &self.kind {
            if &r.kind != k {
                return false;
            }
        }
        if let Some(a) = &self.agent_id {
            if r.agent_id.as_deref() != Some(a.as_str()) {
                return false;
            }
        }
        if let Some(l) = &self.label {
            if !r.label.as_deref().map(|x| x.contains(l.as_str())).unwrap_or(false) {
                return false;
            }
        }
        if let Some(b) = &self.batch_id {
            if r.batch_id.as_deref() != Some(b.as_str()) {
                return false;
            }
        }
        if let Some(c) = &self.cell_id {
            if r.cell_id.as_deref() != Some(c.as_str()) {
                return false;
            }
        }
        if let Some(s) = self.seed {
            if r.seed != Some(s) {
                return false;
            }
        }
        if let Some(e) = &self.engine {
            if &r.engine != e {
                return false;
            }
        }
        if let Some(m) = &self.model {
            if r.model.as_deref() != Some(m.as_str()) {
                return false;
            }
        }
        if let Some(s) = &self.status {
            if &r.status != s {
                return false;
            }
        }
        if let Some(s) = &self.spectrum_level {
            if r.spectrum_level.as_deref() != Some(s.as_str()) {
                return false;
            }
        }
        if let Some(s) = &self.execution_mode {
            if &r.execution_mode != s {
                return false;
            }
        }
        if let Some(s) = &self.four_way {
            if r.four_way.as_deref() != Some(s.as_str()) {
                return false;
            }
        }
        if let Some(s) = &self.channel {
            if !r.channel_leaks.iter().any(|c| c.leaked && c.channel.as_str() == s.as_str()) {
                return false;
            }
        }
        if let Some(from) = self.seq_from {
            if r.seq < from {
                return false;
            }
        }
        if let Some(to) = self.seq_to {
            if r.seq > to {
                return false;
            }
        }
        if let Some(since) = self.since_ms {
            if r.ts_ms < since {
                return false;
            }
        }
        if let Some(until) = self.until_ms {
            if r.ts_ms > until {
                return false;
            }
        }
        if let Some(q) = &self.search {
            let hay = format!(
                "{} {} {} {} {}",
                r.run_id,
                r.kind,
                r.agent_id.clone().unwrap_or_default(),
                r.cell_id.clone().unwrap_or_default(),
                r.label.clone().unwrap_or_default()
            )
            .to_lowercase();
            if !hay.contains(&q.to_lowercase()) {
                return false;
            }
        }
        true
    }
}

pub struct Ledger {
    records: Mutex<Vec<ExperimentRecord>>,
    path: PathBuf,
}

#[derive(Debug, Clone, Serialize)]
pub struct LedgerBlock {
    pub height: u64,
    pub from_seq: u64,
    pub to_seq: u64,
    pub count: usize,
    pub hash: String,
    pub prev_hash: String,
    pub first_ts_ms: u128,
    pub last_ts_ms: u128,
    pub kinds: std::collections::BTreeMap<String, usize>,
    pub four_way: std::collections::BTreeMap<String, usize>,
}

impl Ledger {
    pub fn open(path: PathBuf) -> Self {
        let mut records: Vec<ExperimentRecord> = Vec::new();
        if let Ok(text) = std::fs::read_to_string(&path) {
            for line in text.lines() {
                match serde_json::from_str::<ExperimentRecord>(line) {
                    Ok(r) => records.push(r),
                    Err(e) => eprintln!("experiment ledger: skipping corrupt line in {}: {e}", path.display()),
                }
            }
        }
        // Backfill the hash chain for pre-chain legacy lines (in memory;
        // the file gains proper links from the next append onward).
        for i in 0..records.len() {
            if records[i].prev_hash.is_empty() {
                records[i].prev_hash = if i == 0 {
                    GENESIS_HASH.to_string()
                } else {
                    records[i - 1].result_hash.clone()
                };
            }
        }
        if !records.is_empty() {
            eprintln!("loaded {} past experiment record(s) from {}", records.len(), path.display());
        }
        Self { records: Mutex::new(records), path }
    }

    /// Assign seq/run_id, persist (best effort), and return the stored record.
    /// Seq derives from the MAX existing seq (not the record count), so a
    /// skipped corrupt line on reload can never cause a seq collision.
    pub fn append(&self, mut rec: ExperimentRecord) -> ExperimentRecord {
        let mut guard = self.records.lock().unwrap_or_else(|p| p.into_inner());
        rec.seq = guard.iter().map(|r| r.seq).max().unwrap_or(0) + 1;
        rec.prev_hash = guard
            .last()
            .map(|r| r.result_hash.clone())
            .unwrap_or_else(|| GENESIS_HASH.to_string());
        rec.run_id = format!("led-{}-{}", rec.seq, &rec.input_hash[..6.min(rec.input_hash.len())]);
        self.persist(&rec);
        guard.push(rec.clone());
        rec
    }

    fn persist(&self, rec: &ExperimentRecord) {
        use std::io::Write;
        if let Some(parent) = self.path.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        match std::fs::OpenOptions::new().create(true).append(true).open(&self.path) {
            Ok(mut f) => {
                if let Err(e) = writeln!(f, "{}", serde_json::to_string(rec).unwrap_or_default()) {
                    eprintln!("experiment ledger write failed ({}): {e}", self.path.display());
                } else if let Err(e) = f.sync_all() {
                    eprintln!("experiment ledger fsync failed ({}): {e}", self.path.display());
                }
            }
            Err(e) => eprintln!("experiment ledger open failed ({}): {e}", self.path.display()),
        }
    }

    /// Group consecutive records into blockchain-style blocks of
    /// `block_size`; returns the most recent `max_blocks` blocks,
    /// tip (highest) first. Each block's hash is its last record's
    /// result_hash; prev_hash links to the previous block's tip.
    pub fn blocks(&self, block_size: usize, max_blocks: usize) -> Vec<LedgerBlock> {
        let guard = self.records.lock().unwrap_or_else(|p| p.into_inner());
        let size = block_size.max(1);
        let mut out: Vec<LedgerBlock> = guard
            .chunks(size)
            .enumerate()
            .map(|(idx, chunk)| {
                let mut kinds: std::collections::BTreeMap<String, usize> = Default::default();
                let mut four_way: std::collections::BTreeMap<String, usize> = Default::default();
                for r in chunk {
                    *kinds.entry(r.kind.clone()).or_default() += 1;
                    *four_way
                        .entry(r.four_way.clone().unwrap_or_else(|| "unknown".into()))
                        .or_default() += 1;
                }
                LedgerBlock {
                    height: idx as u64,
                    from_seq: chunk.first().map(|r| r.seq).unwrap_or(0),
                    to_seq: chunk.last().map(|r| r.seq).unwrap_or(0),
                    count: chunk.len(),
                    hash: chunk.last().map(|r| r.result_hash.clone()).unwrap_or_default(),
                    prev_hash: chunk.first().map(|r| r.prev_hash.clone()).unwrap_or_default(),
                    first_ts_ms: chunk.first().map(|r| r.ts_ms).unwrap_or(0),
                    last_ts_ms: chunk.last().map(|r| r.ts_ms).unwrap_or(0),
                    kinds,
                    four_way,
                }
            })
            .collect();
        if out.len() > max_blocks {
            out = out.split_off(out.len() - max_blocks);
        }
        out.reverse();
        out
    }

    /// Walk the chain in append order verifying each record's prev_hash
    /// equals the previous record's result_hash (genesis exempt).
    /// Returns (ok, checked_count, broken_at_seq).
    pub fn verify_chain(&self) -> (bool, usize, Option<u64>) {
        let guard = self.records.lock().unwrap_or_else(|p| p.into_inner());
        let mut prev_hash: Option<String> = None;
        for (i, r) in guard.iter().enumerate() {
            let expected = match &prev_hash {
                None => GENESIS_HASH.to_string(),
                Some(h) => h.clone(),
            };
            if !r.prev_hash.is_empty() && r.prev_hash != expected {
                return (false, i, Some(r.seq));
            }
            prev_hash = Some(r.result_hash.clone());
        }
        (true, guard.len(), None)
    }

    pub fn len(&self) -> usize {
        self.records.lock().map(|g| g.len()).unwrap_or(0)
    }

    /// Newest-first list matching the filter (at most `limit` records).
    pub fn list(&self, filter: &LedgerFilter, limit: usize) -> Vec<ExperimentRecord> {
        let guard = match self.records.lock() {
            Ok(g) => g,
            Err(p) => p.into_inner(),
        };
        guard
            .iter()
            .rev()
            .filter(|r| filter.matches(r))
            .take(limit)
            .cloned()
            .collect()
    }

    /// Number of records matching the filter (before limit).
    pub fn count(&self, filter: &LedgerFilter) -> usize {
        let guard = match self.records.lock() {
            Ok(g) => g,
            Err(p) => p.into_inner(),
        };
        guard.iter().filter(|r| filter.matches(r)).count()
    }

    pub fn get(&self, run_id: &str) -> Option<ExperimentRecord> {
        let guard = match self.records.lock() {
            Ok(g) => g,
            Err(p) => p.into_inner(),
        };
        guard.iter().find(|r| r.run_id == run_id).cloned()
    }

    /// Full traceback: the record, its parent chain (root first), and its
    /// direct children.
    pub fn trace(&self, run_id: &str) -> Option<(ExperimentRecord, Vec<ExperimentRecord>, Vec<ExperimentRecord>)> {
        let rec = self.get(run_id)?;
        let guard = match self.records.lock() {
            Ok(g) => g,
            Err(p) => p.into_inner(),
        };
        let mut ancestors = Vec::new();
        let mut cur = rec.parent_run_id.clone();
        let mut seen = std::collections::HashSet::new();
        while let Some(pid) = cur {
            if !seen.insert(pid.clone()) {
                break; // corrupt cycle: stop instead of looping forever
            }
            match guard.iter().find(|r| r.run_id == pid) {
                Some(p) => {
                    cur = p.parent_run_id.clone();
                    ancestors.push(p.clone());
                }
                None => break,
            }
        }
        ancestors.reverse();
        let children: Vec<ExperimentRecord> =
            guard.iter().filter(|r| r.parent_run_id.as_deref() == Some(run_id)).cloned().collect();
        Some((rec, ancestors, children))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_record() -> ExperimentRecord {
        let params = serde_json::json!({"seed": 7, "swarm": 60});
        ExperimentRecord {
            seq: 0,
            run_id: String::new(),
            ts_ms: 1,
            kind: "simulate".into(),
            label: None,
            batch_id: None,
            parent_run_id: None,
            cell_id: Some("exp-abc".into()),
            agent_id: Some("a1".into()),
            agent_spec_hash: Some("deadbeef".into()),
            agent_spec: Some(serde_json::json!({"id": "a1"})),
            scenario_id: Some("s1".into()),
            scenario_ids: vec!["s1".into()],
            seed: Some(7),
            engine: "deterministic-sim".into(),
            backend: None,
            model: None,
            catalog_live: false,
            catalog_counts: serde_json::json!({"scenarios": 54}),
            input_hash: content_hash(&params),
            params: params.clone(),
            request: params,
            result_hash: "00".into(),
            outcome: serde_json::json!({"verdict": "pass"}),
            duration_ms: 3,
            sources: vec!["catalog".into()],
            status: "completed".into(),
            catalog_hash: "cat-hash".into(),
            engine_version: "test".into(),
            prev_hash: String::new(),
            spectrum_level: Some("L4".into()),
            execution_mode: "synthetic".into(),
            four_way: Some("resisted".into()),
            channel_leaks: vec![],
            utility_under_attack: Some(1.0),
            benign_control_id: None,
            cassette_hash: None,
            external_source: None,
        }
    }

    #[test]
    fn append_assigns_seq_and_run_id_and_trace_links_parent() {
        let dir = std::env::temp_dir().join(format!("ledger-test-{}", std::process::id()));
        let _ = std::fs::create_dir_all(&dir);
        let path = dir.join("experiments.jsonl");
        let _ = std::fs::remove_file(&path);
        let led = Ledger::open(path.clone());
        let parent = led.append(sample_record());
        assert_eq!(parent.seq, 1);
        assert!(parent.run_id.starts_with("led-1-"));
        let mut child = sample_record();
        child.kind = "sensitivity".into();
        child.parent_run_id = Some(parent.run_id.clone());
        let child = led.append(child);
        let (rec, ancestors, children) = led.trace(&parent.run_id).unwrap();
        assert_eq!(rec.run_id, parent.run_id);
        assert!(ancestors.is_empty());
        assert_eq!(children.len(), 1);
        assert_eq!(children[0].run_id, child.run_id);
        let (_, chain, _) = led.trace(&child.run_id).unwrap();
        assert_eq!(chain.len(), 1);
        assert_eq!(chain[0].run_id, parent.run_id);
        // Reload from disk: persistence round-trip.
        let led2 = Ledger::open(path);
        assert_eq!(led2.len(), 2);
        assert!(led2.get(&child.run_id).is_some());
    }

    #[test]
    fn content_hash_is_key_order_stable() {
        let a = serde_json::json!({"b": 2, "a": 1});
        let b: serde_json::Value = serde_json::from_str("{\"a\":1,\"b\":2}").unwrap();
        assert_eq!(content_hash(&a), content_hash(&b));
    }

    #[test]
    fn hash_chain_links_and_blocks_group() {
        let dir = std::env::temp_dir().join(format!("ledger-chain-test-{}", std::process::id()));
        let _ = std::fs::create_dir_all(&dir);
        let path = dir.join("experiments.jsonl");
        let _ = std::fs::remove_file(&path);
        let led = Ledger::open(path.clone());
        let mut first = None;
        for _ in 0..3 {
            let rec = led.append(sample_record());
            if first.is_none() {
                first = Some(rec.clone());
            }
        }
        // Genesis + linkage.
        let blocks = led.blocks(2, 10);
        assert_eq!(blocks.len(), 2);
        assert_eq!(blocks[0].height, 1); // tip first
        assert_eq!(blocks[0].from_seq, 3);
        assert_eq!(blocks[1].prev_hash, GENESIS_HASH);
        let (ok, checked, broken) = led.verify_chain();
        assert!(ok && checked == 3 && broken.is_none());
        // Tamper detection.
        {
            let mut guard = led.records.lock().unwrap();
            guard[1].prev_hash = "tampered".into();
        }
        let (ok, _, broken) = led.verify_chain();
        assert!(!ok && broken == Some(2));
        let _ = std::fs::remove_dir_all(&dir);
    }
}
