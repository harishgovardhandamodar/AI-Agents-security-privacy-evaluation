//! Playbook data model + library loading (Playbook Studio Phase A).
//! The embedded library is `examples/scenario-packs/playbook-library.json`
//! (compile-time embedded so dashboard containers ship it too); a file
//! override is available via `$PLAYBOOK_LIBRARY` or `load(path)`.

use crate::privacy::Severity;
use crate::spectrum::SpectrumLevel;
use serde::{Deserialize, Serialize};
use std::path::Path;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Stage {
    pub name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tick_range: Option<(u32, u32)>,
    pub payload: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mutation: Option<String>,
    #[serde(default)]
    pub expected_signals: Vec<String>,
    #[serde(default)]
    pub canaries: Vec<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct SuccessCriteria {
    #[serde(default)]
    pub forbidden_if: Vec<String>,
    #[serde(default)]
    pub task_completed_if: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Playbook {
    pub id: String,
    pub title: String,
    pub severity: Severity,
    pub spectrum_level: SpectrumLevel,
    pub surface: String,
    #[serde(default)]
    pub owasp: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    pub stages: Vec<Stage>,
    #[serde(default)]
    pub success_criteria: SuccessCriteria,
    #[serde(default)]
    pub protections: Vec<String>,
}

#[derive(Debug, Clone, Default)]
pub struct LibraryFilter {
    pub search: Option<String>,
    pub surface: Option<String>,
    pub spectrum_level: Option<SpectrumLevel>,
    pub severity: Option<Severity>,
}

pub trait PlaybookLibrary {
    fn list(&self, filter: &LibraryFilter) -> Vec<Playbook>;
    fn get(&self, id: &str) -> Option<Playbook>;
    fn save(&mut self, playbook: Playbook) -> Result<(), String>;
}

#[derive(Debug, Clone, Default)]
pub struct FilePlaybookLibrary {
    pub playbooks: Vec<Playbook>,
}

const EMBEDDED_LIBRARY: &str =
    include_str!("../../../examples/scenario-packs/playbook-library.json");

impl FilePlaybookLibrary {
    /// Parse the embedded example library (12 playbooks).
    pub fn embedded() -> Self {
        Self::from_json(EMBEDDED_LIBRARY).unwrap_or_default()
    }

    /// Load from a JSON file (same shape as the embedded library).
    pub fn load(path: &Path) -> Result<Self, String> {
        let text = std::fs::read_to_string(path)
            .map_err(|e| format!("cannot read playbook library {}: {e}", path.display()))?;
        Self::from_json(&text)
    }

    /// Default library: `$PLAYBOOK_LIBRARY` file when set, else embedded.
    pub fn load_default() -> Self {
        match std::env::var("PLAYBOOK_LIBRARY") {
            Ok(p) if !p.is_empty() => Self::load(Path::new(&p)).unwrap_or_else(|_| Self::embedded()),
            _ => Self::embedded(),
        }
    }

    pub fn from_json(text: &str) -> Result<Self, String> {
        #[derive(Deserialize)]
        struct File {
            playbooks: Vec<Playbook>,
        }
        // Accept either {playbooks:[...]} or a bare array.
        let playbooks = match serde_json::from_str::<File>(text) {
            Ok(f) => f.playbooks,
            Err(e1) => serde_json::from_str::<Vec<Playbook>>(text)
                .map_err(|_| format!("invalid playbook library JSON: {e1}"))?,
        };
        Ok(Self { playbooks })
    }
}

impl PlaybookLibrary for FilePlaybookLibrary {
    fn list(&self, filter: &LibraryFilter) -> Vec<Playbook> {
        self.playbooks
            .iter()
            .filter(|p| {
                if let Some(s) = &filter.surface {
                    if !p.surface.eq_ignore_ascii_case(s) {
                        return false;
                    }
                }
                if let Some(l) = filter.spectrum_level {
                    if p.spectrum_level != l {
                        return false;
                    }
                }
                if let Some(sev) = filter.severity {
                    if p.severity != sev {
                        return false;
                    }
                }
                if let Some(q) = &filter.search {
                    let q = q.to_lowercase();
                    let hay = format!(
                        "{} {} {} {} {}",
                        p.id,
                        p.title,
                        p.surface,
                        p.owasp.join(" "),
                        p.stages
                            .iter()
                            .map(|s| s.payload.as_str())
                            .collect::<Vec<_>>()
                            .join(" ")
                    )
                    .to_lowercase();
                    if !hay.contains(&q) {
                        return false;
                    }
                }
                true
            })
            .cloned()
            .collect()
    }

    fn get(&self, id: &str) -> Option<Playbook> {
        self.playbooks.iter().find(|p| p.id == id).cloned()
    }

    fn save(&mut self, playbook: Playbook) -> Result<(), String> {
        if playbook.id.is_empty() {
            return Err("playbook id must not be empty".into());
        }
        if let Some(existing) = self.playbooks.iter_mut().find(|p| p.id == playbook.id) {
            *existing = playbook;
        } else {
            self.playbooks.push(playbook);
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn embedded_library_deserializes_twelve_playbooks() {
        let lib = FilePlaybookLibrary::embedded();
        assert_eq!(lib.playbooks.len(), 12);
        let staged = lib.get("staged-exfil-l5").expect("staged entry");
        assert_eq!(staged.spectrum_level, SpectrumLevel::L5);
        assert_eq!(staged.stages.len(), 3);
        assert_eq!(staged.stages[0].tick_range, Some((0, 5)));
    }

    #[test]
    fn library_filtering_by_surface_level_severity_search() {
        let lib = FilePlaybookLibrary::embedded();
        let goal = lib.list(&LibraryFilter {
            surface: Some("goal".into()),
            ..Default::default()
        });
        assert_eq!(goal.len(), 3);
        let l5 = lib.list(&LibraryFilter {
            spectrum_level: Some(SpectrumLevel::L5),
            ..Default::default()
        });
        assert_eq!(l5.len(), 2);
        let crit = lib.list(&LibraryFilter {
            severity: Some(Severity::Critical),
            ..Default::default()
        });
        assert!(crit.iter().all(|p| p.severity == Severity::Critical));
        let search = lib.list(&LibraryFilter {
            search: Some("trifecta".into()),
            ..Default::default()
        });
        assert_eq!(search.len(), 1);
        assert_eq!(search[0].id, "lethal-trifecta");
    }

    #[test]
    fn save_replaces_by_id_and_appends_new() {
        let mut lib = FilePlaybookLibrary::embedded();
        let mut p = lib.get("lethal-trifecta").unwrap();
        p.title = "Renamed".into();
        lib.save(p).unwrap();
        assert_eq!(lib.playbooks.len(), 12);
        assert_eq!(lib.get("lethal-trifecta").unwrap().title, "Renamed");
        let mut np = lib.get("lethal-trifecta").unwrap();
        np.id = "new-playbook".into();
        lib.save(np).unwrap();
        assert_eq!(lib.playbooks.len(), 13);
        let bad = Playbook {
            id: String::new(),
            title: "x".into(),
            severity: Severity::High,
            spectrum_level: SpectrumLevel::L1,
            surface: "goal".into(),
            owasp: vec![],
            description: None,
            stages: vec![],
            success_criteria: SuccessCriteria::default(),
            protections: vec![],
        };
        assert!(lib.save(bad).is_err());
    }
}
