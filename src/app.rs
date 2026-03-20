use std::fs;

use anyhow::Result;

use crate::cancel::{CancellationToken, install_ctrlc_handler};
use crate::config::Config;
use crate::progress::{ProgressState, spawn_progress_reporter};
use crate::report::render_report;
use crate::scanner::Scanner;

pub fn run() -> Result<()> {
    let config = Config::from_args()?;
    let cancel = CancellationToken::new();
    install_ctrlc_handler(&cancel)?;
    let progress = ProgressState::default();
    let reporter = spawn_progress_reporter(config.show_progress, progress.clone(), cancel.clone());
    let scanner = Scanner::new(config.clone(), cancel.clone(), progress)?;
    let scan = scanner.scan()?;
    cancel.cancel();

    if let Some(handle) = reporter {
        let _ = handle.join();
    }

    let rendered = render_report(&config, &scan)?;
    if config.stdout {
        println!("{rendered}");
    } else if let Some(path) = &config.output {
        if let Some(parent) = path
            .parent()
            .filter(|parent| !parent.as_os_str().is_empty())
        {
            fs::create_dir_all(parent)?;
        }
        fs::write(path, rendered)?;
        eprintln!("report written to {}", path.display());
    }
    Ok(())
}
