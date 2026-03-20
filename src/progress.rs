use std::path::Path;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

use crate::cancel::CancellationToken;

#[derive(Clone, Default)]
pub struct ProgressSnapshot {
    pub scanned_dirs: u64,
    pub scanned_files: u64,
    pub scanned_bytes: u64,
    pub current_path: String,
}

#[derive(Clone, Default)]
pub struct ProgressState {
    scanned_dirs: Arc<AtomicU64>,
    scanned_files: Arc<AtomicU64>,
    scanned_bytes: Arc<AtomicU64>,
    current_path: Arc<Mutex<String>>,
}

impl ProgressState {
    pub fn inc_dirs(&self, count: u64) {
        self.scanned_dirs.fetch_add(count, Ordering::Relaxed);
    }

    pub fn inc_files(&self, count: u64) {
        self.scanned_files.fetch_add(count, Ordering::Relaxed);
    }

    pub fn inc_bytes(&self, count: u64) {
        self.scanned_bytes.fetch_add(count, Ordering::Relaxed);
    }

    pub fn set_current_path(&self, path: &Path) {
        if let Ok(mut slot) = self.current_path.lock() {
            *slot = path.display().to_string();
        }
    }

    pub fn snapshot(&self) -> ProgressSnapshot {
        let current_path = self
            .current_path
            .lock()
            .map(|value| value.clone())
            .unwrap_or_default();
        ProgressSnapshot {
            scanned_dirs: self.scanned_dirs.load(Ordering::Relaxed),
            scanned_files: self.scanned_files.load(Ordering::Relaxed),
            scanned_bytes: self.scanned_bytes.load(Ordering::Relaxed),
            current_path,
        }
    }
}

pub fn spawn_progress_reporter(
    enabled: bool,
    progress: ProgressState,
    cancel: CancellationToken,
) -> Option<thread::JoinHandle<()>> {
    if !enabled {
        return None;
    }

    Some(thread::spawn(move || {
        let started = Instant::now();
        while !cancel.is_cancelled() {
            let snapshot = progress.snapshot();
            let elapsed = started.elapsed().as_secs_f64().max(0.001);
            let dirs_per_sec = snapshot.scanned_dirs as f64 / elapsed;
            eprint!(
                "\rdirs={} files={} bytes={} elapsed={:.1}s rate={:.1} dirs/s current={}",
                snapshot.scanned_dirs,
                snapshot.scanned_files,
                snapshot.scanned_bytes,
                elapsed,
                dirs_per_sec,
                truncate_line(&snapshot.current_path, 60),
            );
            thread::sleep(Duration::from_millis(250));
        }
        let elapsed = started.elapsed().as_secs_f64();
        let snapshot = progress.snapshot();
        eprintln!(
            "\rdirs={} files={} bytes={} elapsed={:.1}s current={}",
            snapshot.scanned_dirs,
            snapshot.scanned_files,
            snapshot.scanned_bytes,
            elapsed,
            truncate_line(&snapshot.current_path, 60),
        );
    }))
}

fn truncate_line(value: &str, limit: usize) -> String {
    let chars: Vec<char> = value.chars().collect();
    if chars.len() <= limit {
        return value.to_string();
    }
    let suffix: String = chars[chars.len().saturating_sub(limit - 3)..]
        .iter()
        .collect();
    format!("...{suffix}")
}
