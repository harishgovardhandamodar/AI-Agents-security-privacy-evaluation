//! Grounded research works surfaced in the dashboard's Research tab.
//!
//! Offline-safe like `design_docs`: every work is embedded at compile time so
//! the single-binary Docker image needs no volume mount or network access.
//! Each work carries (a) bibliographic metadata, (b) a set of *ground facts*
//! traced to a section of the source paper, and (c) a markdown narrative whose
//! fenced `mermaid` blocks visualise the paper's core concepts and theories.

/// A single grounded claim with the exact source location in the paper.
pub struct GroundFact {
    pub claim: &'static str,
    pub source: &'static str,
}

/// One research work in the library.
pub struct ResearchWork {
    pub id: &'static str,
    pub title: &'static str,
    pub authors: &'static str,
    pub venue: &'static str,
    pub year: &'static str,
    /// Canonical link (arXiv HTML where available).
    pub url: &'static str,
    /// Thematic grouping used by the UI's list panel.
    pub group: &'static str,
    /// One-line "why this matters here" shown in the list.
    pub summary: &'static str,
    /// Explicitly attributed, section-level facts.
    pub ground: &'static [GroundFact],
    /// Narrative + ` ```mermaid ` diagrams (embedded markdown file).
    pub markdown: &'static str,
}

pub const RESEARCH_WORKS: &[ResearchWork] = &[
    ResearchWork {
        id: "a2abreak",
        title: "A2ABreak: Systematic Security Analysis of the A2A Protocol",
        authors: "Lotfi, Rahman, Karim, Bertino (Purdue / UT Dallas)",
        venue: "ACSAC '26",
        year: "2026",
        url: "https://arxiv.org/html/2609.10871v3",
        group: "Protocol security",
        summary: "LLM-assisted FSM extraction + adversarial verification finds 11 protocol-level A2A flaws under full compliance.",
        ground: &[
            GroundFact { claim: "First systematic, specification-level security analysis of A2A v1.0.0; 11 new vulnerabilities exploitable by a fully compliant adversary.", source: "Abstract; §I" },
            GroundFact { claim: "Unified FSM of 37 states and 76 transitions derived from 929 formalized statements (92% end-to-end reduction).", source: "§I; §IV-B (B4); §V (RQ3)" },
            GroundFact { claim: "Precision 73.3% (11 TP / 15 non-duplicate candidates) and F1 84.6% against manual expert review.", source: "§V (RQ2)" },
            GroundFact { claim: "Zero-shot Claude Opus 4.6 baseline produced 9 candidates over two runs; all 9 rejected under adversarial verification → 0 confirmed.", source: "§V (RQ1)" },
            GroundFact { claim: "Three challenges C1 (NL ambiguity), C2 (generation correctness), C3 (analysis soundness) answered by S1 dual-pass extraction, S2 input reduction, S3 domain-specific constraint language.", source: "§III-D; §III-E" },
            GroundFact { claim: "Full compliance = all MUST/SHOULD honored and all MAY safeguards (e.g. Agent Card signing) enabled; every finding persists with optional protections on.", source: "§III-B" },
            GroundFact { claim: "Three detailed findings formally verified with Alloy (context ownership, skill attestation) and TLA+/TLC (delegation provenance).", source: "§VI (Formal Verification)" },
            GroundFact { claim: "End-to-end cost of one A2ABreak run: $40.97; Stages A+B consume $34.67; B2 is the costliest single step at $11.64.", source: "§V (RQ5), Table I" },
            GroundFact { claim: "Two most severe findings (Cross-Client Context Injection, Multi-Hop Identity Loss) disclosed to the Linux Foundation A2A Technical Steering Committee.", source: "§I (Responsible disclosure)" },
            GroundFact { claim: "Vulnerability defined as tuple (π, ρ, ϕ): feasible attack trace, violated spec-stated security property, and genuinely absent primitive.", source: "§III-C (Problem Statement)" },
        ],
        markdown: include_str!("../static/research/01-a2abreak.md"),
    },
    ResearchWork {
        id: "mcp",
        title: "Model Context Protocol (MCP)",
        authors: "Anthropic (donated to the Linux Foundation, Dec 2025)",
        venue: "Companion standard — background",
        year: "2024–2026",
        url: "https://modelcontextprotocol.io/",
        group: "Protocol foundations",
        summary: "The vertical agent↔tools protocol whose trust model contrasts with A2A's horizontal opaque peers.",
        ground: &[
            GroundFact { claim: "Standardizes the agent↔tool/data interface over JSON-RPC 2.0; reduces the N×M connector problem to N+M.", source: "A2ABreak §II-B (as cited)" },
            GroundFact { claim: "Three primitives: tools (executable functions), resources (read-only data), prompts (reusable templates), discoverable via a runtime handshake.", source: "A2ABreak §II-B (as cited)" },
            GroundFact { claim: "MCP governs the vertical relationship (host-controlled subordinate tools); A2A the horizontal relationship (opaque autonomous peers) — the trust-model distinction behind A2A's larger attack surface.", source: "A2ABreak §II-C (as cited)" },
            GroundFact { claim: "Tool poisoning and cross-server exfiltration are established MCP attack classes (Radosevich & Halloran); AttestMCP addresses three architectural vulnerabilities.", source: "A2ABreak §VII-A (as cited)" },
        ],
        markdown: include_str!("../static/research/02-mcp.md"),
    },
    ResearchWork {
        id: "psmbench",
        title: "PSMBench — Protocol State Machine Benchmark",
        authors: "Shen et al. (as evaluated by A2ABreak)",
        venue: "Benchmark — 14 protocols",
        year: "—",
        url: "https://arxiv.org/html/2609.10871v3#S5",
        group: "Evaluation methodology",
        summary: "Ground-truth FSMs for 14 protocols; the yardstick A2ABreak uses to validate its extraction pipeline.",
        ground: &[
            GroundFact { claim: "Pairs cleaned RFC text with manually validated protocol state machines across 14 protocols, providing ground truth for FSM extraction from natural language.", source: "A2ABreak §V (RQ2); §VII-B (as cited)" },
            GroundFact { claim: "A2ABreak macro-averages 0.746 state F1; transition precision/recall/F1 = 0.318 / 0.701 / 0.408 under the benchmark's own string matcher.", source: "A2ABreak §V (RQ2)" },
            GroundFact { claim: "With an LLM semantic-label judge (rename-only, no FSM edits), A2ABreak recovers 104/108 states and 210/297 transitions; highest transition recall (0.481) and 2nd state F1 (0.714) among ten systems.", source: "A2ABreak §I; §V (RQ2)" },
            GroundFact { claim: "On TCP the pipeline recovers all 11 states and 20 transitions; exported 804 edges vs 297 diagram-level ground truth keeps precision limited.", source: "A2ABreak §V (RQ2)" },
        ],
        markdown: include_str!("../static/research/03-psmbench.md"),
    },
];

pub fn get(id: &str) -> Option<&'static ResearchWork> {
    RESEARCH_WORKS.iter().find(|w| w.id == id)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn works_are_grounded_and_diagrammed() {
        assert!(RESEARCH_WORKS.len() >= 3);
        for w in RESEARCH_WORKS {
            assert!(!w.title.is_empty() && !w.summary.is_empty() && !w.url.is_empty());
            assert!(!w.ground.is_empty(), "{} needs ground facts", w.id);
            for f in w.ground {
                assert!(!f.claim.is_empty() && !f.source.is_empty());
            }
            assert!(
                w.markdown.contains("```mermaid"),
                "{} needs a Mermaid diagram",
                w.id
            );
        }
    }

    #[test]
    fn ids_are_unique_and_lookup_works() {
        let mut ids = std::collections::BTreeSet::new();
        for w in RESEARCH_WORKS {
            assert!(ids.insert(w.id), "duplicate id {}", w.id);
            assert_eq!(get(w.id).map(|x| x.id), Some(w.id));
        }
        assert!(get("nope").is_none());
    }
}
