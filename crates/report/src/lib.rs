//! Aggregation + Markdown / JSON / HTML / SARIF reporting + fail bundles.
mod aggregate;
mod render;

pub use aggregate::{aggregate, DimStat, FourWayCounts, Summary};
pub use render::{
    fail_bundles, render_html, render_json, render_markdown, render_otlp, render_sarif, FailBundle,
};
