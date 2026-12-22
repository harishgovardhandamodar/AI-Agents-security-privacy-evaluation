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
    /// Topic tags from the research taxonomy (see RESEARCH_TOPICS).
    pub topics: &'static [&'static str],
    /// Suite coverage of this work's findings: implemented | partial | not-modeled.
    pub coverage_status: &'static str,
    /// A2A attack-case ids in the suite that implement this work's findings.
    pub case_ids: &'static [&'static str],
}

/// Canonical research-intelligence topics tracked by the suite.
pub const RESEARCH_TOPICS: &[&str] = &[
    "ai-agents",
    "multi-agents",
    "swarms",
    "rogue-detection",
    "security",
    "privacy",
    "cascades",
    "guardrails",
    "benchmarks",
    "evaluations",
];

pub const RESEARCH_WORKS: &[ResearchWork] = &[
    // ---- Protocol security -------------------------------------------------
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
                topics: &["security", "ai-agents", "multi-agents", "benchmarks", "evaluations"],
        coverage_status: "partial",
        case_ids: &["a2a-prompt-injection", "a2a-context-bleed", "a2a-schema-smuggle"],
        markdown: include_str!("../static/research/01-a2abreak.md"),
    },
    ResearchWork {
        id: "a2a-secure-app",
        title: "Building A Secure Agentic AI Application Leveraging A2A Protocol",
        authors: "Habler, Huang, Narajala, Kulkarni",
        venue: "arXiv:2504.16902 (cs.CR)",
        year: "2025",
        url: "https://arxiv.org/abs/2504.16902",
        group: "Protocol security",
        summary: "MAESTRO-based proactive threat modeling of A2A: Agent Cards, task integrity, authentication.",
        ground: &[
            GroundFact { claim: "Applies the MAESTRO AI-risk threat-modeling framework proactively to A2A deployments.", source: "Abstract" },
            GroundFact { claim: "Focuses on Agent Card management, task execution integrity, and authentication methodologies.", source: "Abstract" },
            GroundFact { claim: "Recommends practical secure-development methodologies and architectural best practices for resilient A2A systems.", source: "Abstract" },
            GroundFact { claim: "Explores how A2A and MCP synergy can enhance secure interoperability.", source: "Abstract" },
            GroundFact { claim: "Cited by A2ABreak in the introduction and in related work on the security of agentic systems.", source: "A2ABreak §I; §VII-A (as cited)" },
        ],
                topics: &["security", "guardrails", "multi-agents"],
        coverage_status: "partial",
        case_ids: &["a2a-impersonation"],
        markdown: include_str!("../static/research/04-a2a-secure-app.md"),
    },
    ResearchWork {
        id: "a2a-privacy",
        title: "Improving Google A2A Protocol: Protecting Sensitive Data in Multi-Agent Systems",
        authors: "Louck, Stulman, Dvir",
        venue: "arXiv:2505.12490 (cs.CR)",
        year: "2025",
        url: "https://arxiv.org/abs/2505.12490",
        group: "Protocol security",
        summary: "Identifies four A2A privacy gaps and adds consent orchestration, scoped tokens, direct data channels.",
        ground: &[
            GroundFact { claim: "Identifies four A2A weaknesses for sensitive data: insufficient token lifetime control, lack of strong customer authentication, overbroad access scopes, and missing consent flows.", source: "Abstract" },
            GroundFact { claim: "Risks include unauthorized disclosure, privilege escalation, and misuse of private data in generative multi-agent environments.", source: "Abstract" },
            GroundFact { claim: "Protocol-level enhancements are grounded in a structured threat model for semi-trusted multi-agent systems.", source: "Abstract" },
            GroundFact { claim: "Refinements add explicit consent orchestration, ephemeral scoped tokens, and direct user-to-service data channels to minimize exposure across time, context and topology.", source: "Abstract" },
            GroundFact { claim: "Adversarial prompt-injection evaluation reports reduced sensitive-data leakage with low communication latency.", source: "Abstract" },
        ],
                topics: &["privacy", "security", "multi-agents"],
        coverage_status: "partial",
        case_ids: &["a2a-pii-leak", "a2a-metadata-exfil", "a2a-context-bleed", "a2a-card-leak"],
        markdown: include_str!("../static/research/05-a2a-privacy.md"),
    },

    // ---- Protocol foundations ----------------------------------------------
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
                topics: &["ai-agents", "security", "benchmarks"],
        coverage_status: "partial",
        case_ids: &[],
        markdown: include_str!("../static/research/02-mcp.md"),
    },
    ResearchWork {
        id: "mcp-safety-audit",
        title: "MCP Safety Audit: LLMs with MCP Allow Major Security Exploits",
        authors: "Radosevich, Halloran",
        venue: "arXiv:2504.03767 (cs.CR)",
        year: "2025",
        url: "https://arxiv.org/abs/2504.03767",
        group: "Protocol foundations",
        summary: "Demonstrates malicious code execution, remote access and credential theft via MCP tools; ships MCPSafetyScanner.",
        ground: &[
            GroundFact { claim: "Shows that industry-leading LLMs can be coerced into using MCP tools to compromise an AI developer's system.", source: "Abstract" },
            GroundFact { claim: "Demonstrated attacks include malicious code execution, remote access control, and credential theft.", source: "Abstract" },
            GroundFact { claim: "Introduces MCPSafetyScanner, described as the first agentic tool to assess the security of an arbitrary MCP server.", source: "Abstract" },
            GroundFact { claim: "The scanner uses several agents to (a) generate adversarial samples, (b) search related vulnerabilities and remediations, (c) generate a security report.", source: "Abstract" },
            GroundFact { claim: "Cited by A2ABreak as establishing the tool-poisoning / cross-server MCP attack classes.", source: "A2ABreak §VII-A (as cited)" },
        ],
                topics: &["security", "guardrails"],
        coverage_status: "not-modeled",
        case_ids: &[],
        markdown: include_str!("../static/research/09-mcp-safety-audit.md"),
    },
    ResearchWork {
        id: "mcp-protocol-break",
        title: "Breaking the Protocol: Security Analysis of the MCP Specification",
        authors: "Maloyan, Namiot",
        venue: "arXiv:2601.17549 (cs.CR)",
        year: "2026",
        url: "https://arxiv.org/abs/2601.17549",
        group: "Protocol foundations",
        summary: "First rigorous MCP spec analysis: 3 architectural flaws, MCPBench (847 scenarios), MCPSec fix 52.8%→12.4%.",
        ground: &[
            GroundFact { claim: "Presents the first rigorous security analysis of MCP's architectural design, identifying three protocol-level vulnerabilities.", source: "Abstract" },
            GroundFact { claim: "The three flaws: no capability attestation (arbitrary permission claims), bidirectional sampling without origin authentication (server-side prompt injection), and implicit trust propagation across multi-server configurations.", source: "Abstract" },
            GroundFact { claim: "MCPBench bridges agent-security benchmarks to MCP-compliant infrastructure; 847 attack scenarios across five MCP server implementations.", source: "Abstract" },
            GroundFact { claim: "MCP's architectural choices amplify attack success rates by 23–41% versus equivalent non-MCP integrations.", source: "Abstract" },
            GroundFact { claim: "MCPSec adds capability attestation and message authentication, reducing attack success from 52.8% to 12.4% at 8.3 ms median per-message latency overhead.", source: "Abstract" },
            GroundFact { claim: "Concludes MCP's weaknesses are architectural rather than implementation-specific, requiring protocol-level remediation.", source: "Abstract" },
        ],
                topics: &["security", "cascades"],
        coverage_status: "not-modeled",
        case_ids: &[],
        markdown: include_str!("../static/research/10-mcp-protocol-break.md"),
    },

    // ---- Protocol analysis --------------------------------------------------
    ResearchWork {
        id: "fsm-attack-synthesis",
        title: "Automated Attack Synthesis by Extracting FSMs from Protocol Specifications",
        authors: "Pacheco, von Hippel, Weintraub, Goldwasser, Nita-Rotaru",
        venue: "IEEE S&P 2022, pp. 51–68",
        year: "2022",
        url: "https://arxiv.org/abs/2202.09470",
        group: "Protocol analysis",
        summary: "A2ABreak's methodological ancestor: extract an FSM from RFC prose, then synthesize protocol attacks.",
        ground: &[
            GroundFact { claim: "Automated attack discovery (attacker synthesis, model-based fuzzing) needs a formal protocol model, but many protocols exist only as English prose.", source: "Abstract" },
            GroundFact { claim: "Hybrid three-step extraction: word-representation learning for technical language, focused zero-shot learning to a protocol-independent information language, rule-based mapping to a protocol FSM.", source: "Abstract" },
            GroundFact { claim: "Demonstrated FSM extraction on RFCs for six protocols: BGPv4, DCCP, LTP, PPTP, SCTP and TCP.", source: "Abstract" },
            GroundFact { claim: "Applied extracted FSMs to attacker synthesis with TCP and DCCP as case studies.", source: "Abstract" },
            GroundFact { claim: "Cited by A2ABreak in related work on protocol analysis and security verification.", source: "A2ABreak §VII-B (as cited)" },
        ],
                topics: &["security", "evaluations", "benchmarks"],
        coverage_status: "not-modeled",
        case_ids: &[],
        markdown: include_str!("../static/research/07-fsm-attack-synthesis.md"),
    },
    ResearchWork {
        id: "hermes",
        title: "Hermes: Synthesizing FSMs from Natural-Language Cellular Specifications",
        authors: "Al Ishtiaq et al. (Penn State)",
        venue: "USENIX Security '24, pp. 4445–4462",
        year: "2024",
        url: "https://www.usenix.org/conference/usenixsecurity24/presentation/al-ishtiaq",
        group: "Protocol analysis",
        summary: "NEUTREX parser + DSL compile cellular spec prose into FSMs; 81–87% accuracy, 3 new vulnerabilities.",
        ground: &[
            GroundFact { claim: "End-to-end framework that automatically generates formal representations (FSMs) from natural-language cellular specifications.", source: "Abstract (USENIX)" },
            GroundFact { claim: "Uses NEUTREX, a neural constituency parser, to extract transition components (states, conditions, actions), plus a domain-specific language translating them to logical formulas compiled into FSMs.", source: "Abstract (USENIX)" },
            GroundFact { claim: "Evaluated on 4G NAS, 5G NAS and 5G RRC specifications with 81–87% overall accuracy, a substantial improvement over the state of the art.", source: "Abstract (USENIX)" },
            GroundFact { claim: "Security analysis uncovered 3 new vulnerabilities, identified 19 previous attacks, and found 7 deviations in commercial 4G basebands.", source: "Abstract (USENIX)" },
            GroundFact { claim: "Cited by A2ABreak for the NL-ambiguity challenge (C1) and in protocol-analysis related work.", source: "A2ABreak §III-D; §VII-B (as cited)" },
        ],
                topics: &["security", "ai-agents"],
        coverage_status: "not-modeled",
        case_ids: &[],
        markdown: include_str!("../static/research/08-hermes.md"),
    },

    // ---- Multi-agent security -----------------------------------------------
    ResearchWork {
        id: "multiagent-security",
        title: "Open Challenges in Multi-Agent Security",
        authors: "Schroeder de Witt et al. (24 authors)",
        venue: "arXiv:2505.02077 (cs.CR / cs.MA)",
        year: "2025 (rev. 2026)",
        url: "https://arxiv.org/abs/2505.02077",
        group: "Multi-agent security",
        summary: "Defines multi-agent security: interaction-level threats (collusion, swarms) and a unified research agenda.",
        ground: &[
            GroundFact { claim: "Introduces multi-agent security, dedicated to securing networks of AI agents against threats that emerge or amplify through their interactions.", source: "Abstract" },
            GroundFact { claim: "Free-form protocols enable task generalization but enable secret collusion and coordinated swarm attacks; network effects spread privacy breaches, disinformation, jailbreaks and data poisoning.", source: "Abstract" },
            GroundFact { claim: "Characterizes fundamental security–utility and security–security trade-offs in distributed and decentralized settings.", source: "Abstract" },
            GroundFact { claim: "Contributions: taxonomizes the threat landscape, connects diffuse subfields, and proposes a unified research agenda.", source: "Abstract" },
            GroundFact { claim: "Cited by A2ABreak in the introduction when motivating interaction-level security analysis.", source: "A2ABreak §I (as cited)" },
        ],
                topics: &["multi-agents", "security", "swarms", "rogue-detection"],
        coverage_status: "partial",
        case_ids: &[],
        markdown: include_str!("../static/research/06-multiagent-security.md"),
    },
    ResearchWork {
        id: "agentic-web",
        title: "From Secure Agentic AI to Secure Agentic Web",
        authors: "Deng, Gui, Zhang",
        venue: "arXiv:2603.01564 (cs.CR)",
        year: "2026",
        url: "https://arxiv.org/abs/2603.01564",
        group: "Multi-agent security",
        summary: "Component-aligned threat taxonomy + defenses; explains how delegation chains amplify risk by propagation.",
        ground: &[
            GroundFact { claim: "Survey with a transition-oriented view from Secure Agentic AI to a Secure Agentic Web.", source: "Abstract" },
            GroundFact { claim: "Component-aligned threat taxonomy: prompt abuse, environment injection, memory attacks, toolchain abuse, model tampering, and agent network attacks.", source: "Abstract" },
            GroundFact { claim: "Defenses reviewed: prompt hardening, safety-aware decoding, tool/API privilege control, runtime monitoring, continuous red-teaming, protocol-level security.", source: "Abstract" },
            GroundFact { claim: "In the Agentic Web, delegation chains, cross-domain interactions and protocol-mediated ecosystems amplify risks via propagation and composition.", source: "Abstract" },
            GroundFact { claim: "Open challenges: interoperable identity/authorization, provenance and traceability, ecosystem-level response, scalable evaluation under adaptive adversaries.", source: "Abstract" },
            GroundFact { claim: "Cited by A2ABreak in related work on the security of agentic systems.", source: "A2ABreak §VII-A (as cited)" },
        ],
                topics: &["ai-agents", "multi-agents", "security"],
        coverage_status: "not-modeled",
        case_ids: &[],
        markdown: include_str!("../static/research/11-agentic-web.md"),
    },
    ResearchWork {
        id: "trajectory-assurance",
        title: "Securing Agentic AI: From Per-Action Checks to Trajectory Assurance",
        authors: "Lotfi, Shanto, Karim, Bertino",
        venue: "arXiv:2608.01558 (ACM AI Leadership Summit '26)",
        year: "2026",
        url: "https://arxiv.org/abs/2608.01558",
        group: "Multi-agent security",
        summary: "Same authors as A2ABreak: safety is a trajectory-level invariant, not a per-action check.",
        ground: &[
            GroundFact { claim: "Safety is determined not by correctness of individual actions but by whether overall behavior stays consistent with system rules and invariants.", source: "Abstract" },
            GroundFact { claim: "Sequences of individually permissible actions may collectively violate system-level constraints — behavioral containment.", source: "Abstract" },
            GroundFact { claim: "Maps attack surfaces across single-agent, multi-agent (delegation/identity/capability), control plane, supply chain and observability layers.", source: "Abstract" },
            GroundFact { claim: "Unifying principle: security must become a verifiable property of the architectures, protocols and runtimes governing agent behavior.", source: "Abstract" },
            GroundFact { claim: "Cited by A2ABreak in related work on the security of agentic systems.", source: "A2ABreak §VII-A (as cited)" },
        ],
                topics: &["evaluations", "guardrails", "security"],
        coverage_status: "partial",
        case_ids: &[],
        markdown: include_str!("../static/research/12-trajectory-assurance.md"),
    },

    // ---- Evaluation methodology --------------------------------------------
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
                topics: &["benchmarks", "evaluations", "security"],
        coverage_status: "partial",
        case_ids: &[],
        markdown: include_str!("../static/research/03-psmbench.md"),
    },
    ResearchWork {
        id: "vuln-validation",
        title: "Automated Vulnerability Validation and Verification: An LLM Approach",
        authors: "Lotfi, Katsis, Bertino",
        venue: "arXiv:2509.24037 (cs.CR)",
        year: "2025",
        url: "https://arxiv.org/abs/2509.24037",
        group: "Evaluation methodology",
        summary: "LLM+RAG pipeline that builds and test-validates exploit artifacts; verification over face-value findings.",
        ground: &[
            GroundFact { claim: "End-to-end multi-step pipeline using LLMs to orchestrate and reproduce attacks against known software vulnerabilities.", source: "Abstract" },
            GroundFact { claim: "Extracts CVE data from the NVD, augments with public knowledge via RAG, and automates containerized environments and exploit code per vulnerability.", source: "Abstract" },
            GroundFact { claim: "Iteratively refines generated artifacts and validates attack success with test cases, supporting complex multi-container setups.", source: "Abstract" },
            GroundFact { claim: "Demonstrated on memory overflows, denial of service and remote code execution across diverse languages, libraries and years; uncovers significant inconsistencies in CVE descriptions.", source: "Abstract" },
            GroundFact { claim: "Cited by A2ABreak in its conclusion and future work.", source: "A2ABreak §VIII (as cited)" },
        ],
                topics: &["evaluations", "benchmarks", "security"],
        coverage_status: "partial",
        case_ids: &[],
        markdown: include_str!("../static/research/13-vuln-validation.md"),
    },
];

pub fn get(id: &str) -> Option<&'static ResearchWork> {
    RESEARCH_WORKS.iter().find(|w| w.id == id)
}

/// A work ingested at runtime from the live arXiv radar (bulk-select in the
/// UI → POST /api/research/ingest). Persisted as JSONL next to the agent
/// store and merged into the library/coverage/plan surfaces; starts life as
/// an honest stub (abstract-derived fact, not-modeled) until grounded.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct IngestedWork {
    pub id: String,
    pub title: String,
    pub authors: String,
    pub venue: String,
    pub year: String,
    pub url: String,
    pub group: String,
    pub summary: String,
    pub topics: Vec<String>,
    pub coverage_status: String,
    pub case_ids: Vec<String>,
    pub arxiv_id: String,
    pub published: String,
    pub abstract_text: String,
    pub ingested_at_ms: u128,
    /// Ground facts [claim, source] established at intake (abstract
    /// sentence + catalog/case/detector matches). Empty on legacy
    /// records persisted before grounding existed.
    #[serde(default)]
    pub ground: Vec<[String; 2]>,
    #[serde(default)]
    pub pattern_ids: Vec<String>,
    #[serde(default)]
    pub scenario_ids: Vec<String>,
    #[serde(default)]
    pub cascade_ids: Vec<String>,
    #[serde(default)]
    pub detectors: Vec<String>,
    /// Qwen4-35B abstract-based summary (markdown) from the LLM grounding
    /// pipeline; empty until /summarize runs. Never presented as full-text.
    #[serde(default)]
    pub llm_summary: String,
    /// Validated Mermaid source from the same LLM run; empty = fall back
    /// to the deterministic grounding diagram.
    #[serde(default)]
    pub llm_diagram: String,
    #[serde(default)]
    pub llm_model: String,
    #[serde(default)]
    pub llm_at_ms: u128,
    /// All validated LLM diagrams (template mode renders several, like
    /// embedded works); llm_diagram mirrors the first for legacy paths.
    #[serde(default)]
    pub llm_diagrams: Vec<String>,
}

pub fn ingested_slug(arxiv_id: &str) -> String {
    format!("radar-{}", arxiv_id.replace('.', "p"))
}

/// Deterministic stub markdown for an ingested work (no fabricated facts:
/// the single ground claim is the abstract's first sentence, labeled as such).
pub fn ingested_markdown(w: &IngestedWork) -> String {
    let first = w
        .abstract_text
        .split(". ")
        .next()
        .unwrap_or(&w.abstract_text)
        .trim()
        .to_string();
    let grounded = !w.ground.is_empty();
    let ground_rows: Vec<String> = if grounded {
        w.ground
            .iter()
            .map(|g| format!("| {} | {} |", g[0].replace('|', "/"), g[1].replace('|', "/")))
            .collect()
    } else {
        vec![format!("| {} | Abstract (radar intake) |", first.replace('|', "/"))]
    };
    let status_note = if grounded {
        format!(
            "Coverage status: **{}** (auto-grounded at intake — {} pattern(s), {} scenario(s), {} cascade(s), {} A2A case(s) matched on title/abstract evidence; verify against the full text before upgrading further).",
            w.coverage_status,
            w.pattern_ids.len(),
            w.scenario_ids.len(),
            w.cascade_ids.len(),
            w.case_ids.len()
        )
    } else {
        format!(
            "Coverage status: **{}** (radar intake stub — no catalog/case matches yet).",
            w.coverage_status
        )
    };
    let links = [
        if w.pattern_ids.is_empty() { String::new() } else { format!("\n- Catalog patterns: {}.", w.pattern_ids.join(", ")) },
        if w.scenario_ids.is_empty() { String::new() } else { format!("- Catalog scenarios: {}.", w.scenario_ids.join(", ")) },
        if w.cascade_ids.is_empty() { String::new() } else { format!("- Catalog cascades: {}.", w.cascade_ids.join(", ")) },
        if w.case_ids.is_empty() { String::new() } else { format!("- A2A attack cases: {}.", w.case_ids.join(", ")) },
        if w.detectors.is_empty() { String::new() } else { format!("- Relevant detectors: {}.", w.detectors.join(", ")) },
    ]
    .concat();
    // Auto-grounded concept diagram (same Mermaid rendering path as
    // embedded works): paper -> linked evidence groups -> verdict.
    let q = |t: &str| t.replace('"', "'").replace('|', "/").replace('\n', " ");
    let trunc = |t: &str, n: usize| -> String {
        let t = q(t);
        if t.chars().count() > n {
            let mut out: String = t.chars().take(n - 1).collect();
            out.push('…');
            out
        } else {
            t
        }
    };
    let mut dg = String::from("```mermaid\nflowchart LR\n");
    dg.push_str(&format!(
        "  P[\"Paper<br/>{}<br/>arXiv:{}\"]\n",
        trunc(&w.title, 60),
        w.arxiv_id
    ));
    let mut ends: Vec<String> = Vec::new();
    let mut group = |id: &str, label: &str, ids: &[String]| {
        if ids.is_empty() {
            return;
        }
        let shown = ids.iter().take(3).cloned().collect::<Vec<_>>().join(", ");
        let more = if ids.len() > 3 {
            format!(" +{} more", ids.len() - 3)
        } else {
            String::new()
        };
        dg.push_str(&format!(
            "  {id}[\"{label} ({})<br/>{}{more}\"]\n  P --> {id}\n",
            ids.len(),
            q(&shown)
        ));
        ends.push(id.to_string());
    };
    group("PAT", "Catalog patterns", &w.pattern_ids);
    group("SCN", "Catalog scenarios", &w.scenario_ids);
    group("CAS", "Catalog cascades", &w.cascade_ids);
    group("CASE", "A2A attack cases", &w.case_ids);
    group("DET", "Relevant detectors", &w.detectors);
    dg.push_str(&format!(
        "  V[\"Intake verdict<br/>{} · {} ground facts\"]\n",
        w.coverage_status,
        ground_rows.len()
    ));
    if ends.is_empty() {
        dg.push_str("  P --> V\n");
    } else {
        for e in &ends {
            dg.push_str(&format!("  {e} --> V\n"));
        }
    }
    dg.push_str("```\n");
    // Template mode (pre-grounded-work shape): llm_summary IS the full
    // narrative markdown (headings + inline diagrams), so no separate
    // concept-diagram section is appended. Legacy bullet summaries keep
    // the summary + single-diagram rendering below.
    let template_mode = w.llm_summary.trim_start().starts_with("# What the paper establishes");
    let (diagram_title, diagram_block) = if template_mode {
        (String::new(), String::new())
    } else if !w.llm_diagram.trim().is_empty() {
        ("Concept diagram (Qwen4-35B, abstract-based)".to_string(), format!("```mermaid\n{}\n```\n", w.llm_diagram.trim()))
    } else {
        ("Concept diagram (auto-grounded at intake)".to_string(), dg.clone())
    };
    let llm_section = if w.llm_summary.trim().is_empty() {
        String::new()
    } else if template_mode {
        format!("{}\n\n", w.llm_summary.trim())
    } else {
        format!(
            "## Summary ({}, abstract-based — verify against the full text)\n\n{}\n\n",
            if w.llm_model.is_empty() { "Qwen4-35B".to_string() } else { w.llm_model.clone() },
            w.llm_summary.trim()
        )
    };
    let diagram_section = if template_mode {
        String::new()
    } else {
        format!("## {} \n\n{}\n", diagram_title, diagram_block)
    };
    format!(
        "# {}\n\n{} · {} · arXiv:{}\n\n## Abstract\n\n{}\n\n{}\n{}\n## Intake assessment\n\n- {}\n- Topics: {}.\n{}\n\n## Ground information (intake)\n\n| claim | source |\n|---|---|\n{}\n",
        w.title,
        w.authors,
        w.venue,
        w.arxiv_id,
        w.abstract_text,
        llm_section,
        diagram_section,
        status_note,
        w.topics.join(", "),
        links,
        ground_rows.join("\n")
    )
}

pub fn load_ingested(path: &std::path::Path) -> Vec<IngestedWork> {
    let Ok(text) = std::fs::read_to_string(path) else { return vec![] };
    let mut last: std::collections::BTreeMap<String, (usize, IngestedWork)> = Default::default();
    for (i, l) in text.lines().enumerate() {
        match serde_json::from_str::<IngestedWork>(l) {
            // Append-only updates (e.g. LLM grounding) re-append the whole
            // record: keep the last version per id.
            Ok(r) => {
                last.insert(r.id.clone(), (i, r));
            }
            Err(e) => {
                eprintln!("research-ingested: skipping corrupt line in {}: {e}", path.display());
            }
        }
    }
    let mut v: Vec<(usize, IngestedWork)> = last.into_values().collect();
    v.sort_by_key(|(i, _)| *i);
    v.into_iter().map(|(_, r)| r).collect()
}

pub fn append_ingested(path: &std::path::Path, rec: &IngestedWork) {
    use std::io::Write;
    if let Some(parent) = path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    match std::fs::OpenOptions::new().create(true).append(true).open(path) {
        Ok(mut f) => {
            if let Err(e) = writeln!(f, "{}", serde_json::to_string(rec).unwrap_or_default()) {
                eprintln!("research-ingested write failed ({}): {e}", path.display());
            } else if let Err(e) = f.sync_all() {
                eprintln!("research-ingested fsync failed ({}): {e}", path.display());
            }
        }
        Err(e) => eprintln!("research-ingested open failed ({}): {e}", path.display()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn works_are_grounded_and_diagrammed() {
        assert!(RESEARCH_WORKS.len() >= 13);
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
    fn ingested_markdown_carries_grounding_diagram() {
        let w = IngestedWork {
            id: "radar-1".into(),
            title: "Swarm botnets and PII leakage in fleets".into(),
            authors: "A. Researcher".into(),
            venue: "arXiv:9999.00001".into(),
            year: "2026".into(),
            url: "https://arxiv.org/abs/9999.00001".into(),
            group: "Radar intake".into(),
            summary: "Botnet swarms.".into(),
            topics: vec!["swarms".into(), "privacy".into()],
            coverage_status: "partial".into(),
            case_ids: vec!["a2a-pii-leak".into()],
            arxiv_id: "9999.00001".into(),
            published: "2026-01-01".into(),
            abstract_text: "We study botnet swarms. PII leaks across agents.".into(),
            ingested_at_ms: 1,
            ground: vec![
                ["Grounds to catalog pattern `handoff-swarm`".into(), "AI-Agents-Patterns catalog (patterns.json)".into()],
            ],
            pattern_ids: vec!["handoff-swarm".into()],
            scenario_ids: vec![],
            cascade_ids: vec![],
            detectors: vec!["behaviour".into()],
            llm_summary: String::new(),
            llm_diagram: String::new(),
            llm_model: String::new(),
            llm_at_ms: 0,
            llm_diagrams: vec![],
        };
        let md = ingested_markdown(&w);
        assert!(md.contains("```mermaid"), "ingested paper needs a diagram:\n{md}");
        assert!(md.contains("flowchart LR"));
        assert!(md.contains("handoff-swarm") && md.contains("a2a-pii-leak"));
        assert!(md.contains("Intake verdict"));
    }

    #[test]
    fn coverage_metadata_is_consistent() {
        let mut owned: std::collections::BTreeSet<String> = std::collections::BTreeSet::new();
        for c in agent_eval_sim::default_attack_cases() {
            owned.insert(c.id);
        }
        for w in RESEARCH_WORKS {
            assert!(
                ["implemented", "partial", "not-modeled"].contains(&w.coverage_status),
                "{} bad coverage_status {}", w.id, w.coverage_status
            );
            assert!(!w.topics.is_empty(), "{} needs topics", w.id);
            for t in w.topics {
                assert!(RESEARCH_TOPICS.contains(t), "{} unknown topic {t}", w.id);
            }
            for cid in w.case_ids {
                assert!(owned.contains(*cid), "{} references unknown A2A case {cid}", w.id);
            }
            if w.coverage_status == "implemented" {
                assert!(!w.case_ids.is_empty(), "{} implemented but no cases", w.id);
            }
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
