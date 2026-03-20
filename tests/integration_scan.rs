use std::fs;
use std::path::Path;
use std::process::{Command, Output};

use tempfile::tempdir;

fn run_duscan(root: &Path, args: &[&str]) -> Output {
    let mut command = Command::new(env!("CARGO_BIN_EXE_duscan"));
    command.arg(root);
    for arg in args {
        command.arg(arg);
    }
    command.output().unwrap()
}

fn run_duscan_paths(paths: &[&Path], args: &[&str]) -> Output {
    let mut command = Command::new(env!("CARGO_BIN_EXE_duscan"));
    for path in paths {
        command.arg(path);
    }
    for arg in args {
        command.arg(arg);
    }
    command.output().unwrap()
}

#[test]
fn scans_directory_and_emits_tree_report() {
    let dir = tempdir().unwrap();
    let root = dir.path();
    fs::create_dir(root.join("a")).unwrap();
    fs::write(root.join("a").join("one.txt"), vec![0_u8; 32]).unwrap();
    fs::write(root.join("two.bin"), vec![0_u8; 64]).unwrap();

    let output = run_duscan(root, &["--stdout", "--no-progress"]);

    assert!(output.status.success());
    let stdout = String::from_utf8(output.stdout).unwrap();
    assert!(stdout.contains("status: complete"));
    assert!(stdout.contains("largest_files:"));
    assert!(stdout.contains("threads:"));
    assert!(stdout.contains("include_hidden: true"));
}

#[test]
fn emits_json_report() {
    let dir = tempdir().unwrap();
    let root = dir.path();
    fs::write(root.join("file.txt"), vec![0_u8; 16]).unwrap();

    let output = run_duscan(root, &["--stdout", "--no-progress", "--format", "json"]);

    assert!(output.status.success());
    let stdout = String::from_utf8(output.stdout).unwrap();
    assert!(stdout.contains("\"meta\""));
    assert!(stdout.contains("\"largest_files\""));
}

#[test]
fn scan_depth_limits_traversal() {
    let dir = tempdir().unwrap();
    let root = dir.path();
    fs::create_dir_all(root.join("a").join("b")).unwrap();
    fs::write(root.join("root.bin"), vec![0_u8; 8]).unwrap();
    fs::write(root.join("a").join("nested.bin"), vec![0_u8; 16]).unwrap();
    fs::write(root.join("a").join("b").join("deep.bin"), vec![0_u8; 32]).unwrap();

    let output = run_duscan(
        root,
        &[
            "--stdout",
            "--no-progress",
            "--format",
            "json",
            "--scan-depth",
            "0",
        ],
    );

    assert!(output.status.success());
    let stdout = String::from_utf8(output.stdout).unwrap();
    let report: serde_json::Value = serde_json::from_str(&stdout).unwrap();
    let root_node = &report["roots"][0];

    assert_eq!(root_node["total_size"].as_u64(), Some(8));
    assert_eq!(root_node["children"].as_array().unwrap().len(), 0);
    assert_eq!(root_node["dir_count"].as_u64(), Some(1));
}

#[test]
fn exclude_glob_skips_matching_paths() {
    let dir = tempdir().unwrap();
    let root = dir.path();
    fs::create_dir_all(root.join("keep")).unwrap();
    fs::create_dir_all(root.join("skip")).unwrap();
    fs::write(root.join("keep").join("keep.bin"), vec![0_u8; 8]).unwrap();
    fs::write(root.join("skip").join("skip.bin"), vec![0_u8; 32]).unwrap();

    let output = run_duscan(
        root,
        &[
            "--stdout",
            "--no-progress",
            "--format",
            "json",
            "--exclude",
            "**/skip/**",
        ],
    );

    assert!(output.status.success());
    let stdout = String::from_utf8(output.stdout).unwrap();
    let report: serde_json::Value = serde_json::from_str(&stdout).unwrap();
    let root_node = &report["roots"][0];

    assert_eq!(root_node["total_size"].as_u64(), Some(8));
    assert_eq!(root_node["children"].as_array().unwrap().len(), 1);
}

#[test]
fn writes_report_to_output_file() {
    let dir = tempdir().unwrap();
    let root = dir.path();
    let output_path = root.join("custom-report.txt");
    fs::write(root.join("file.txt"), vec![0_u8; 16]).unwrap();

    let output = run_duscan(
        root,
        &["--no-progress", "--output", output_path.to_str().unwrap()],
    );

    assert!(output.status.success());
    assert!(output.stdout.is_empty());
    let report = fs::read_to_string(output_path).unwrap();
    assert!(report.contains("status: complete"));
}

#[test]
fn scans_multiple_roots() {
    let dir = tempdir().unwrap();
    let left = dir.path().join("left");
    let right = dir.path().join("right");
    fs::create_dir_all(&left).unwrap();
    fs::create_dir_all(&right).unwrap();
    fs::write(left.join("left.bin"), vec![0_u8; 8]).unwrap();
    fs::write(right.join("right.bin"), vec![0_u8; 16]).unwrap();

    let output = run_duscan_paths(
        &[left.as_path(), right.as_path()],
        &["--stdout", "--no-progress", "--format", "json"],
    );

    assert!(output.status.success());
    let stdout = String::from_utf8(output.stdout).unwrap();
    let report: serde_json::Value = serde_json::from_str(&stdout).unwrap();
    let roots = report["roots"].as_array().unwrap();

    assert_eq!(roots.len(), 2);
}

#[test]
fn limits_largest_files_with_top_files() {
    let dir = tempdir().unwrap();
    let root = dir.path();
    fs::write(root.join("small.bin"), vec![0_u8; 8]).unwrap();
    fs::write(root.join("large.bin"), vec![0_u8; 32]).unwrap();

    let output = run_duscan(
        root,
        &[
            "--stdout",
            "--no-progress",
            "--format",
            "json",
            "--top-files",
            "1",
        ],
    );

    assert!(output.status.success());
    let stdout = String::from_utf8(output.stdout).unwrap();
    let report: serde_json::Value = serde_json::from_str(&stdout).unwrap();
    let files = report["largest_files"].as_array().unwrap();

    assert_eq!(files.len(), 1);
    assert!(files[0]["path"].as_str().unwrap().ends_with("large.bin"));
}

#[test]
fn filters_largest_files_by_min_file_size() {
    let dir = tempdir().unwrap();
    let root = dir.path();
    fs::write(root.join("small.bin"), vec![0_u8; 8]).unwrap();
    fs::write(root.join("large.bin"), vec![0_u8; 32]).unwrap();

    let output = run_duscan(
        root,
        &[
            "--stdout",
            "--no-progress",
            "--format",
            "json",
            "--top-files",
            "10",
            "--min-file-size",
            "16",
        ],
    );

    assert!(output.status.success());
    let stdout = String::from_utf8(output.stdout).unwrap();
    let report: serde_json::Value = serde_json::from_str(&stdout).unwrap();
    let files = report["largest_files"].as_array().unwrap();

    assert_eq!(files.len(), 1);
    assert!(files[0]["path"].as_str().unwrap().ends_with("large.bin"));
}

#[test]
fn can_disable_hidden_entries() {
    let dir = tempdir().unwrap();
    let root = dir.path();
    fs::write(root.join("visible.bin"), vec![0_u8; 8]).unwrap();
    fs::write(root.join(".hidden.bin"), vec![0_u8; 32]).unwrap();

    let output = run_duscan(
        root,
        &[
            "--stdout",
            "--no-progress",
            "--format",
            "json",
            "--include-hidden",
            "false",
        ],
    );

    assert!(output.status.success());
    let stdout = String::from_utf8(output.stdout).unwrap();
    let report: serde_json::Value = serde_json::from_str(&stdout).unwrap();
    let root_node = &report["roots"][0];

    assert_eq!(root_node["total_size"].as_u64(), Some(8));
}

#[test]
fn rejects_zero_threads() {
    let dir = tempdir().unwrap();
    let root = dir.path();
    fs::write(root.join("file.bin"), vec![0_u8; 8]).unwrap();

    let output = run_duscan(root, &["--stdout", "--no-progress", "--threads", "0"]);

    assert!(!output.status.success());
    let stderr = String::from_utf8(output.stderr).unwrap();
    assert!(stderr.contains("--threads must be greater than 0"));
}
