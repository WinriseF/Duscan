use std::path::PathBuf;

use anyhow::{Context, Result};
use clap::Parser;

use crate::cli::{CliArgs, OutputFormatArg};
use crate::size::parse_size;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OutputFormat {
    Tree,
    Json,
}

#[derive(Debug, Clone)]
pub struct Config {
    pub paths: Vec<PathBuf>,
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
    pub format: OutputFormat,
    pub output: Option<PathBuf>,
    pub stdout: bool,
}

impl Config {
    pub fn from_args() -> Result<Self> {
        let args = CliArgs::parse();
        let min_size = parse_size(&args.min_size)
            .with_context(|| format!("invalid --min-size value: {}", args.min_size))?;
        let min_file_size = parse_size(&args.min_file_size)
            .with_context(|| format!("invalid --min-file-size value: {}", args.min_file_size))?;
        let threads = args
            .threads
            .unwrap_or_else(|| usize::max(1, num_cpus::get() / 2));
        anyhow::ensure!(threads > 0, "--threads must be greater than 0");
        let format = match args.format {
            OutputFormatArg::Tree => OutputFormat::Tree,
            OutputFormatArg::Json => OutputFormat::Json,
        };
        let output = if args.stdout {
            None
        } else {
            Some(args.output.unwrap_or_else(|| match format {
                OutputFormat::Tree => PathBuf::from("duscan_report.txt"),
                OutputFormat::Json => PathBuf::from("duscan_report.json"),
            }))
        };

        Ok(Self {
            paths: args.paths,
            depth: args.depth,
            scan_depth: args.scan_depth,
            top: args.top,
            top_files: args.top_files,
            min_file_size,
            min_size,
            threads,
            throttle_ms: args.throttle_ms,
            exclude: args.exclude,
            follow_links: args.follow_links,
            include_hidden: args.include_hidden,
            show_progress: !args.no_progress,
            format,
            output,
            stdout: args.stdout,
        })
    }
}
