use std::cmp::Ordering;
use std::fs;
use std::path::{Path, PathBuf};
use std::thread;
use std::time::Duration;

use anyhow::Result;
use rayon::ThreadPoolBuilder;
use rayon::prelude::*;

use crate::cancel::CancellationToken;
use crate::config::Config;
use crate::progress::ProgressState;

use super::filters::Filters;
use super::topk::TopK;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ScanStatus {
    Complete,
    Partial,
}

#[derive(Debug, Clone)]
pub struct ScanErrorEntry {
    pub path: PathBuf,
    pub message: String,
}

#[derive(Debug, Clone, Eq, PartialEq)]
pub struct LargestFile {
    pub path: PathBuf,
    pub size: u64,
}

impl Ord for LargestFile {
    fn cmp(&self, other: &Self) -> Ordering {
        self.size
            .cmp(&other.size)
            .then_with(|| self.path.cmp(&other.path))
    }
}

impl PartialOrd for LargestFile {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

#[derive(Debug, Clone)]
pub struct ScanDirectory {
    pub path: PathBuf,
    pub total_size: u64,
    pub self_size: u64,
    pub file_count: u64,
    pub dir_count: u64,
    pub error_count: u32,
    pub children: Vec<ScanDirectory>,
}

#[derive(Debug, Clone)]
pub struct ScanOutcome {
    pub status: ScanStatus,
    pub roots: Vec<ScanDirectory>,
    pub largest_files: Vec<LargestFile>,
    pub errors: Vec<ScanErrorEntry>,
}

pub struct Scanner {
    config: Config,
    filters: Filters,
    cancel: CancellationToken,
    progress: ProgressState,
}

impl Scanner {
    pub fn new(config: Config, cancel: CancellationToken, progress: ProgressState) -> Result<Self> {
        let filters = Filters::new(&config.exclude, config.include_hidden)?;
        Ok(Self {
            config,
            filters,
            cancel,
            progress,
        })
    }

    pub fn scan(&self) -> Result<ScanOutcome> {
        let pool = ThreadPoolBuilder::new()
            .num_threads(self.config.threads)
            .build()?;

        let roots = pool.install(|| {
            self.config
                .paths
                .par_iter()
                .map(|path| self.scan_path(path))
                .collect::<Vec<_>>()
        });

        let mut all_roots = Vec::with_capacity(roots.len());
        let mut all_errors = Vec::new();
        let mut top_files = TopK::new(self.config.top_files);
        let mut partial = self.cancel.is_cancelled();

        for result in roots {
            let mut root = result?;
            partial |= root.partial;
            all_errors.append(&mut root.errors);
            for file in root.largest_files.drain(..) {
                top_files.push(file);
            }
            all_roots.push(root.tree);
        }

        Ok(ScanOutcome {
            status: if partial {
                ScanStatus::Partial
            } else {
                ScanStatus::Complete
            },
            roots: all_roots,
            largest_files: top_files.into_sorted_vec(),
            errors: all_errors,
        })
    }

    fn scan_path(&self, path: &Path) -> Result<RootScanResult> {
        match fs::symlink_metadata(path) {
            Ok(metadata) if metadata.is_file() => {
                self.progress.inc_files(1);
                self.progress.inc_bytes(metadata.len());
                Ok(RootScanResult {
                    tree: ScanDirectory {
                        path: path.to_path_buf(),
                        total_size: metadata.len(),
                        self_size: metadata.len(),
                        file_count: 1,
                        dir_count: 0,
                        error_count: 0,
                        children: Vec::new(),
                    },
                    largest_files: self
                        .largest_file_entry(path.to_path_buf(), metadata.len())
                        .into_iter()
                        .collect(),
                    errors: Vec::new(),
                    partial: false,
                })
            }
            Ok(_) => self.scan_directory(path, 0),
            Err(error) => Ok(RootScanResult {
                tree: ScanDirectory::empty(path.to_path_buf()),
                largest_files: Vec::new(),
                errors: vec![ScanErrorEntry {
                    path: path.to_path_buf(),
                    message: error.to_string(),
                }],
                partial: false,
            }),
        }
    }

    fn scan_directory(&self, path: &Path, depth: usize) -> Result<RootScanResult> {
        self.progress.inc_dirs(1);
        self.progress.set_current_path(path);

        if self.cancel.is_cancelled() {
            return Ok(RootScanResult {
                tree: ScanDirectory::empty(path.to_path_buf()),
                largest_files: Vec::new(),
                errors: Vec::new(),
                partial: true,
            });
        }

        let mut node = ScanDirectory::empty(path.to_path_buf());
        let mut errors = Vec::new();
        let mut top_files = TopK::new(self.config.top_files);
        let mut partial = false;

        let entries = match fs::read_dir(path) {
            Ok(entries) => entries.collect::<std::result::Result<Vec<_>, _>>(),
            Err(error) => {
                errors.push(ScanErrorEntry {
                    path: path.to_path_buf(),
                    message: error.to_string(),
                });
                node.error_count += 1;
                return Ok(RootScanResult {
                    tree: node,
                    largest_files: Vec::new(),
                    errors,
                    partial,
                });
            }
        };

        let entries = match entries {
            Ok(entries) => entries,
            Err(error) => {
                errors.push(ScanErrorEntry {
                    path: path.to_path_buf(),
                    message: error.to_string(),
                });
                node.error_count += 1;
                return Ok(RootScanResult {
                    tree: node,
                    largest_files: Vec::new(),
                    errors,
                    partial,
                });
            }
        };

        for entry in entries {
            if self.cancel.is_cancelled() {
                partial = true;
                break;
            }

            let child_path = entry.path();
            if self.filters.is_excluded(&child_path) {
                continue;
            }

            let metadata = if self.config.follow_links {
                fs::metadata(&child_path)
            } else {
                fs::symlink_metadata(&child_path)
            };
            let metadata = match metadata {
                Ok(metadata) => metadata,
                Err(error) => {
                    errors.push(ScanErrorEntry {
                        path: child_path,
                        message: error.to_string(),
                    });
                    node.error_count += 1;
                    continue;
                }
            };

            if metadata.file_type().is_symlink() && !self.config.follow_links {
                continue;
            }

            if metadata.is_file() {
                let size = metadata.len();
                node.self_size += size;
                node.total_size += size;
                node.file_count += 1;
                self.progress.inc_files(1);
                self.progress.inc_bytes(size);
                if let Some(file) = self.largest_file_entry(child_path, size) {
                    top_files.push(file);
                }
                continue;
            }

            if metadata.is_dir() {
                if self
                    .config
                    .scan_depth
                    .map(|limit| depth >= limit)
                    .unwrap_or(false)
                {
                    node.dir_count += 1;
                    continue;
                }

                let mut child = self.scan_directory(&child_path, depth + 1)?;
                partial |= child.partial;
                node.dir_count += 1 + child.tree.dir_count;
                node.file_count += child.tree.file_count;
                node.total_size += child.tree.total_size;
                node.error_count += child.tree.error_count;
                errors.append(&mut child.errors);
                for file in child.largest_files.drain(..) {
                    top_files.push(file);
                }
                node.children.push(child.tree);
            }
        }

        if self.config.throttle_ms > 0 {
            thread::sleep(Duration::from_millis(self.config.throttle_ms));
        }

        Ok(RootScanResult {
            tree: node,
            largest_files: top_files.into_sorted_vec(),
            errors,
            partial,
        })
    }

    fn largest_file_entry(&self, path: PathBuf, size: u64) -> Option<LargestFile> {
        if self.config.top_files == 0 || size < self.config.min_file_size {
            return None;
        }

        Some(LargestFile { path, size })
    }
}

impl ScanDirectory {
    pub fn empty(path: PathBuf) -> Self {
        Self {
            path,
            total_size: 0,
            self_size: 0,
            file_count: 0,
            dir_count: 0,
            error_count: 0,
            children: Vec::new(),
        }
    }
}

struct RootScanResult {
    tree: ScanDirectory,
    largest_files: Vec<LargestFile>,
    errors: Vec<ScanErrorEntry>,
    partial: bool,
}
