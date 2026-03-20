use anyhow::Result;
use humansize::{BINARY, format_size};

use super::model::{DirectoryNode, ErrorEntry, FileSummary, Report};

pub fn render(report: &Report) -> Result<String> {
    let mut out = String::new();
    out.push_str(&format!("status: {}\n", report.meta.status));
    out.push_str(&format!("generated_at: {}\n", report.meta.generated_at));
    out.push_str(&format!("version: {}\n", report.meta.version));
    out.push_str(&format!("format: {}\n", report.meta.format));
    out.push_str(&format!("platform: {}\n", report.meta.platform));
    out.push_str("parameters:\n");
    out.push_str(&format!(
        "  paths: {}\n",
        report.meta.parameters.paths.join(", ")
    ));
    out.push_str(&format!("  depth: {}\n", report.meta.parameters.depth));
    out.push_str(&format!(
        "  scan_depth: {}\n",
        report
            .meta
            .parameters
            .scan_depth
            .map(|value| value.to_string())
            .unwrap_or_else(|| "none".to_string())
    ));
    out.push_str(&format!("  top: {}\n", report.meta.parameters.top));
    out.push_str(&format!(
        "  top_files: {}\n",
        report.meta.parameters.top_files
    ));
    out.push_str(&format!(
        "  min_file_size: {}\n",
        report.meta.parameters.min_file_size
    ));
    out.push_str(&format!(
        "  min_size: {}\n",
        report.meta.parameters.min_size
    ));
    out.push_str(&format!("  threads: {}\n", report.meta.parameters.threads));
    out.push_str(&format!(
        "  throttle_ms: {}\n",
        report.meta.parameters.throttle_ms
    ));
    out.push_str(&format!(
        "  exclude: {}\n",
        if report.meta.parameters.exclude.is_empty() {
            "none".to_string()
        } else {
            report.meta.parameters.exclude.join(", ")
        }
    ));
    out.push_str(&format!(
        "  follow_links: {}\n",
        report.meta.parameters.follow_links
    ));
    out.push_str(&format!(
        "  include_hidden: {}\n",
        report.meta.parameters.include_hidden
    ));
    out.push_str(&format!(
        "  show_progress: {}\n",
        report.meta.parameters.show_progress
    ));
    out.push_str("roots:\n");
    for root in &report.roots {
        out.push_str(&format!(
            "  {} | files={} dirs={} | {}\n",
            format_size(root.total_size, BINARY),
            root.file_count,
            root.dir_count,
            root.path
        ));
    }
    out.push_str("\n");
    out.push_str("SIZE | %PARENT | %TOTAL | FILES | DIRS | PATH\n");
    for root in &report.roots {
        render_node(
            root,
            0,
            report.meta.parameters.depth,
            report.meta.parameters.top,
            report.meta.parameters.min_size,
            &mut out,
        );
    }
    out.push_str("\nlargest_directories:\n");
    for item in &report.largest_directories {
        out.push_str(&format!(
            "{} | {:>6.2}% | files={} dirs={} | {}\n",
            format_size(item.total_size, BINARY),
            item.percent_of_total,
            item.file_count,
            item.dir_count,
            item.path
        ));
    }
    out.push_str("\nlargest_files:\n");
    for item in &report.largest_files {
        render_file(item, &mut out);
    }
    out.push_str(&format!("\nerrors: total={}\n", report.errors.total));
    for sample in &report.errors.samples {
        render_error(sample, &mut out);
    }
    Ok(out)
}

fn render_node(
    node: &DirectoryNode,
    level: usize,
    max_depth: usize,
    top: usize,
    min_size: u64,
    out: &mut String,
) {
    if node.total_size < min_size || level > max_depth {
        return;
    }

    let indent = "  ".repeat(level);
    out.push_str(&format!(
        "{} | {:>7.2}% | {:>6.2}% | {:>5} | {:>4} | {}{}\n",
        format_size(node.total_size, BINARY),
        node.percent_of_parent,
        node.percent_of_total,
        node.file_count,
        node.dir_count,
        indent,
        node.path
    ));

    let visible = node
        .children
        .iter()
        .filter(|child| child.total_size >= min_size)
        .collect::<Vec<_>>();
    for child in visible.iter().take(top) {
        render_node(child, level + 1, max_depth, top, min_size, out);
    }
    if visible.len() > top {
        let indent = "  ".repeat(level + 1);
        out.push_str(&format!("{indent}[{} more...]\n", visible.len() - top));
    }
}

fn render_file(file: &FileSummary, out: &mut String) {
    out.push_str(&format!(
        "{} | {:>6.2}% | {}\n",
        format_size(file.size, BINARY),
        file.percent_of_total,
        file.path
    ));
}

fn render_error(error: &ErrorEntry, out: &mut String) {
    out.push_str(&format!("  {}: {}\n", error.path, error.message));
}
