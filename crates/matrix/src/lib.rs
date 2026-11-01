//! Combinatorial matrix: enumerate every combination of topology ×
//! deployment × swarm × isolation, with exhaustive / sampled / pairwise
//! strategies and coverage tracking.

mod dims;
mod expand;
mod runner;

pub use dims::{dimension_names, CampaignDims};
pub use expand::{expand, Coverage, Strategy};
pub use runner::{merge_outcomes, run_campaign, CampaignResult, RunnerConfig};
