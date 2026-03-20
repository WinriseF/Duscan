use std::path::PathBuf;

use clap::{ArgAction, Parser, ValueEnum};

#[derive(Debug, Clone, Copy, ValueEnum)]
pub enum OutputFormatArg {
    Tree,
    Json,
}

#[derive(Debug, Parser)]
#[command(name = "duscan", version, about = "Metadata-only disk usage scanner")]
pub struct CliArgs {
    #[arg(required = true, value_name = "PATH")]
    pub paths: Vec<PathBuf>,

    #[arg(
        short = 'd',
        long = "depth",
        default_value_t = 4,
        help = "Report display depth"
    )]
    pub depth: usize,

    #[arg(long = "scan-depth", help = "Real traversal depth limit")]
    pub scan_depth: Option<usize>,

    #[arg(
        short = 't',
        long = "top",
        default_value_t = 15,
        help = "Top child directories per level"
    )]
    pub top: usize,

    #[arg(
        long = "top-files",
        default_value_t = 0,
        help = "Keep the top N largest files"
    )]
    pub top_files: usize,

    #[arg(
        long = "min-size",
        default_value = "0",
        help = "Hide output nodes smaller than this size"
    )]
    pub min_size: String,

    #[arg(long = "threads", help = "Rayon worker thread count")]
    pub threads: Option<usize>,

    #[arg(
        long = "throttle",
        default_value_t = 0,
        help = "Sleep milliseconds after each directory"
    )]
    pub throttle_ms: u64,

    #[arg(long = "exclude", help = "Exclude glob, can be repeated")]
    pub exclude: Vec<String>,

    #[arg(
        long = "follow-links",
        default_value_t = false,
        help = "Follow symbolic links"
    )]
    pub follow_links: bool,

    #[arg(
        long = "include-hidden",
        default_value_t = true,
        action = ArgAction::Set,
        help = "Include hidden files and directories; pass false to hide them"
    )]
    pub include_hidden: bool,

    #[arg(
        long = "no-progress",
        default_value_t = false,
        help = "Disable progress output"
    )]
    pub no_progress: bool,

    #[arg(short = 'f', long = "format", value_enum, default_value_t = OutputFormatArg::Tree, help = "Report format")]
    pub format: OutputFormatArg,

    #[arg(short = 'o', long = "output", help = "Output file path")]
    pub output: Option<PathBuf>,

    #[arg(
        long = "stdout",
        conflicts_with = "output",
        default_value_t = false,
        help = "Write the report to stdout"
    )]
    pub stdout: bool,
}
