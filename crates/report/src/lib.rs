//! Aggregation + Markdown / JSON / HTML reporting.
mod aggregate;
mod render;

pub use aggregate::{aggregate, DimStat, Summary};
pub use render::{render_html, render_json, render_markdown};
