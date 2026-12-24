//! Embedded design & architecture docs (offline-safe: no disk dependency,
//! so the Docker image works unchanged). Mirrors the sibling tab's shape:
//! grouped docs with what-each-answers, Mermaid diagrams in fenced blocks.

pub struct DesignDoc {
    pub id: &'static str,
    pub title: &'static str,
    pub group: &'static str,
    pub answers: &'static str,
    pub markdown: &'static str,
}

pub const DESIGN_DOCS: &[DesignDoc] = &[
    DesignDoc {
        id: "01-system-context",
        title: "System Context",
        group: "Architecture",
        answers: "What the suite is, its actors, crates, and the sibling on :5175",
        markdown: include_str!("../static/design/01-system-context.md"),
    },
    DesignDoc {
        id: "02-runtime-and-control-flow",
        title: "Runtime & Control Flow",
        group: "Dynamics",
        answers: "Simulate, SSE monitor, campaign, and LLM failover flows",
        markdown: include_str!("../static/design/02-runtime-and-control-flow.md"),
    },
    DesignDoc {
        id: "03-data-model",
        title: "Data Model",
        group: "Architecture",
        answers: "AgentSpec → Experiment → SimOutcome, the scenario axis, dims",
        markdown: include_str!("../static/design/03-data-model.md"),
    },
    DesignDoc {
        id: "04-threat-model",
        title: "Threat Model",
        group: "Safety",
        answers: "What is simulated vs guaranteed, STRIDE-lite, trust boundaries",
        markdown: include_str!("../static/design/04-threat-model.md"),
    },
    DesignDoc {
        id: "05-matrix-and-reporting",
        title: "Matrix & Reporting",
        group: "Evaluation",
        answers: "Strategies, worst-case merge, aggregation, coverage math",
        markdown: include_str!("../static/design/05-matrix-and-reporting.md"),
    },
    DesignDoc {
        id: "06-validation-schemes",
        title: "Validation Schemes",
        group: "Evaluation",
        answers: "Every scheme: guardrail→swarm→planner→DICQE→alignment→epistemic→reporting",
        markdown: include_str!("../static/design/06-validation-schemes.md"),
    },
];

pub fn get(id: &str) -> Option<&'static DesignDoc> {
    DESIGN_DOCS.iter().find(|d| d.id == id)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn docs_have_diagrams_and_answers() {
        assert_eq!(DESIGN_DOCS.len(), 6);
        for d in DESIGN_DOCS {
            assert!(!d.title.is_empty() && !d.answers.is_empty());
            assert!(
                d.markdown.contains("```mermaid"),
                "doc {} should carry a diagram",
                d.id
            );
        }
    }
}
