use std::path::Path;

use anyhow::Result;
use serde::Serialize;
use time::{OffsetDateTime, format_description::well_known::Rfc3339};

use crate::config::{Config, OutputFormat};
use crate::scanner::{LargestFile, ScanDirectory, ScanErrorEntry, ScanOutcome, ScanStatus};

#[derive(Debug, Serialize)]
pub struct Report {
    pub meta: Meta,
    pub roots: Vec<DirectoryNode>,
    pub largest_directories: Vec<DirectorySummary>,
    pub largest_files: Vec<FileSummary>,
    pub errors: ErrorSummary,
}

#[derive(Debug, Serialize)]
pub struct Meta {
    pub status: &'static str,
    pub generated_at: String,
    pub version: &'static str,
    pub format: &'static str,
    pub platform: &'static str,
    pub parameters: Parameters,
}

#[derive(Debug, Serialize)]
pub struct Parameters {
    pub paths: Vec<String>,
    pub depth: usize,
    pub scan_depth: Option<usize>,
    pub top: usize,
    pub top_files: usize,
    pub min_file_size: u64,
    pub min_size: u64,
    pub threads: usize,
    pub throttle_ms: u64,
    pub exclude: Vec<String>,
    pub follow_links: bool,
    pub include_hidden: bool,
    pub show_progress: bool,
}

#[derive(Debug, Serialize, Clone)]
pub struct DirectoryNode {
    pub path: String,
    pub total_size: u64,
    pub self_size: u64,
    pub file_count: u64,
    pub dir_count: u64,
    pub error_count: u32,
    pub percent_of_parent: f64,
    pub percent_of_total: f64,
    pub children: Vec<DirectoryNode>,
}

#[derive(Debug, Serialize)]
pub struct DirectorySummary {
    pub path: String,
    pub total_size: u64,
    pub file_count: u64,
    pub dir_count: u64,
    pub percent_of_total: f64,
}

#[derive(Debug, Serialize)]
pub struct FileSummary {
    pub path: String,
    pub size: u64,
    pub percent_of_total: f64,
}

#[derive(Debug, Serialize)]
pub struct ErrorSummary {
    pub total: usize,
    pub samples: Vec<ErrorEntry>,
}

#[derive(Debug, Serialize)]
pub struct ErrorEntry {
    pub path: String,
    pub message: String,
}

impl Report {
    pub fn from_scan(config: &Config, scan: &ScanOutcome) -> Result<Self> {
        let generated_at = OffsetDateTime::now_local()
            .unwrap_or_else(|_| OffsetDateTime::now_utc())
            .format(&Rfc3339)?;
        let grand_total = scan.roots.iter().map(|root| root.total_size).sum::<u64>();
        let roots = scan
            .roots
            .iter()
            .map(|root| build_node(root, grand_total, root.total_size))
            .collect::<Vec<_>>();
        let mut largest_directories = Vec::new();
        for root in &scan.roots {
            collect_directories(root, grand_total, &mut largest_directories);
        }
        largest_directories.sort_by(|left, right| {
            right
                .total_size
                .cmp(&left.total_size)
                .then_with(|| left.path.cmp(&right.path))
        });
        largest_directories.truncate(config.top.max(1));

        Ok(Self {
            meta: Meta {
                status: match scan.status {
                    ScanStatus::Complete => "complete",
                    ScanStatus::Partial => "partial",
                },
                generated_at,
                version: env!("CARGO_PKG_VERSION"),
                format: match config.format {
                    OutputFormat::Tree => "tree",
                    OutputFormat::Json => "json",
                },
                platform: std::env::consts::OS,
                parameters: Parameters {
                    paths: config.paths.iter().map(|path| display_path(path)).collect(),
                    depth: config.depth,
                    scan_depth: config.scan_depth,
                    top: config.top,
                    top_files: config.top_files,
                    min_file_size: config.min_file_size,
                    min_size: config.min_size,
                    threads: config.threads,
                    throttle_ms: config.throttle_ms,
                    exclude: config.exclude.clone(),
                    follow_links: config.follow_links,
                    include_hidden: config.include_hidden,
                    show_progress: config.show_progress,
                },
            },
            roots,
            largest_directories,
            largest_files: scan
                .largest_files
                .iter()
                .map(|file| file_summary(file, grand_total))
                .collect(),
            errors: ErrorSummary {
                total: scan.errors.len(),
                samples: scan.errors.iter().take(20).map(error_entry).collect(),
            },
        })
    }
}

fn build_node(dir: &ScanDirectory, total: u64, parent_total: u64) -> DirectoryNode {
    let mut children = dir
        .children
        .iter()
        .map(|child| build_node(child, total, dir.total_size))
        .collect::<Vec<_>>();
    children.sort_by(|left, right| {
        right
            .total_size
            .cmp(&left.total_size)
            .then_with(|| left.path.cmp(&right.path))
    });

    DirectoryNode {
        path: display_path(&dir.path),
        total_size: dir.total_size,
        self_size: dir.self_size,
        file_count: dir.file_count,
        dir_count: dir.dir_count,
        error_count: dir.error_count,
        percent_of_parent: percentage(dir.total_size, parent_total),
        percent_of_total: percentage(dir.total_size, total),
        children,
    }
}

fn collect_directories(dir: &ScanDirectory, total: u64, target: &mut Vec<DirectorySummary>) {
    target.push(DirectorySummary {
        path: display_path(&dir.path),
        total_size: dir.total_size,
        file_count: dir.file_count,
        dir_count: dir.dir_count,
        percent_of_total: percentage(dir.total_size, total),
    });
    for child in &dir.children {
        collect_directories(child, total, target);
    }
}

fn file_summary(file: &LargestFile, total: u64) -> FileSummary {
    FileSummary {
        path: display_path(&file.path),
        size: file.size,
        percent_of_total: percentage(file.size, total),
    }
}

fn error_entry(error: &ScanErrorEntry) -> ErrorEntry {
    ErrorEntry {
        path: display_path(&error.path),
        message: error.message.clone(),
    }
}

fn percentage(value: u64, total: u64) -> f64 {
    if total == 0 {
        0.0
    } else {
        (value as f64 / total as f64) * 100.0
    }
}

fn display_path(path: &Path) -> String {
    path.display().to_string()
}
