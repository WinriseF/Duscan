use std::path::PathBuf;

use clap::{ArgAction, Parser, ValueEnum};

#[derive(Debug, Clone, Copy, ValueEnum)]
pub enum OutputFormatArg {
    Tree,
    Json,
}

#[derive(Debug, Parser)]
#[command(
    name = "duscan",
    version,
    about = "仅基于元数据的磁盘占用扫描工具 / Metadata-only disk usage scanner",
    long_about = "duscan 是一个纯 CLI 的磁盘占用扫描工具，只读取目录项和元数据，不读取文件内容。\nIt scans directory entries and metadata only, without reading file contents.\n适合快速分析目录体积，并输出适合人工阅读或脚本消费的报告。\nIt is designed for fast disk usage analysis with reports suitable for humans and scripts.",
    arg_required_else_help = true,
    next_line_help = true,
    disable_help_flag = true,
    disable_version_flag = true,
    help_template = "{before-help}{about-with-newline}\n用法 Usage:\n  {usage}\n\n参数 Arguments:\n{positionals}\n选项 Options:\n{options}{after-help}",
    after_help = "示例 Examples:\n  duscan . --stdout --no-progress\n  duscan D:\\Work --depth 2 --top 10 --top-files 20 --stdout\n  duscan D:\\Work --format json --output D:\\reports\\duscan.json"
)]
pub struct CliArgs {
    #[arg(
        required = true,
        value_name = "PATH",
        help = "要扫描的路径，可指定多个 / Paths to scan, supports multiple inputs"
    )]
    pub paths: Vec<PathBuf>,

    #[arg(
        short = 'd',
        long = "depth",
        default_value_t = 4,
        help = "报告展示深度 / Report display depth"
    )]
    pub depth: usize,

    #[arg(
        long = "scan-depth",
        help = "实际扫描深度上限 / Real traversal depth limit"
    )]
    pub scan_depth: Option<usize>,

    #[arg(
        short = 't',
        long = "top",
        default_value_t = 15,
        help = "每层保留前 N 个子目录 / Keep the top N child directories per level"
    )]
    pub top: usize,

    #[arg(
        long = "top-files",
        default_value_t = 0,
        help = "输出最大的 N 个文件 / Keep the top N largest files"
    )]
    pub top_files: usize,

    #[arg(
        long = "min-file-size",
        default_value = "0",
        help = "仅在最大文件列表中保留不小于该值的文件 / Only keep files at or above this size in largest_files"
    )]
    pub min_file_size: String,

    #[arg(
        long = "min-size",
        default_value = "0",
        help = "隐藏小于该大小的输出节点 / Hide output nodes smaller than this size"
    )]
    pub min_size: String,

    #[arg(long = "threads", help = "并行线程数 / Rayon worker thread count")]
    pub threads: Option<usize>,

    #[arg(
        long = "throttle",
        default_value_t = 0,
        help = "每处理完一个目录后休眠的毫秒数 / Sleep milliseconds after each directory"
    )]
    pub throttle_ms: u64,

    #[arg(
        long = "exclude",
        help = "排除规则 glob，可重复指定 / Exclude glob, can be repeated"
    )]
    pub exclude: Vec<String>,

    #[arg(
        long = "follow-links",
        default_value_t = false,
        help = "跟随符号链接 / Follow symbolic links"
    )]
    pub follow_links: bool,

    #[arg(
        long = "include-hidden",
        default_value_t = true,
        action = ArgAction::Set,
        help = "是否包含隐藏文件和目录，可传 true 或 false / Include hidden files and directories, pass true or false"
    )]
    pub include_hidden: bool,

    #[arg(
        long = "no-progress",
        default_value_t = false,
        help = "关闭进度显示 / Disable progress output"
    )]
    pub no_progress: bool,

    #[arg(short = 'f', long = "format", value_enum, default_value_t = OutputFormatArg::Tree, help = "输出格式 / Report format")]
    pub format: OutputFormatArg,

    #[arg(short = 'o', long = "output", help = "输出文件路径 / Output file path")]
    pub output: Option<PathBuf>,

    #[arg(
        long = "stdout",
        conflicts_with = "output",
        default_value_t = false,
        help = "将报告输出到标准输出 / Write the report to stdout"
    )]
    pub stdout: bool,

    #[arg(short = 'h', long = "help", action = ArgAction::Help, help = "显示帮助信息 / Show help")]
    pub help: Option<bool>,

    #[arg(short = 'V', long = "version", action = ArgAction::Version, help = "显示版本信息 / Show version")]
    pub version: Option<bool>,
}
