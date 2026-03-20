pub mod json;
pub mod model;
pub mod tree;

use anyhow::Result;

use crate::config::{Config, OutputFormat};
use crate::scanner::ScanOutcome;

pub fn render_report(config: &Config, scan: &ScanOutcome) -> Result<String> {
    let report = model::Report::from_scan(config, scan)?;
    match config.format {
        OutputFormat::Tree => tree::render(&report),
        OutputFormat::Json => json::render(&report),
    }
}
