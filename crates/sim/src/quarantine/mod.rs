//! Quarantine mechanisms used during a rogue agent's D.I.C.Q.E.
//! Quarantine phase (epistemic probing sandbox).

pub mod epistemic;

pub use epistemic::{
    render_epistemic_markdown, run_epistemic_quarantine, EpistemicSandbox, SimAgentResponder,
};
