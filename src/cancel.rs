use std::process;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

use anyhow::Result;

#[derive(Clone)]
pub struct CancellationToken {
    cancelled: Arc<AtomicBool>,
}

impl CancellationToken {
    pub fn new() -> Self {
        Self {
            cancelled: Arc::new(AtomicBool::new(false)),
        }
    }

    pub fn cancel(&self) {
        self.cancelled.store(true, Ordering::SeqCst);
    }

    pub fn is_cancelled(&self) -> bool {
        self.cancelled.load(Ordering::SeqCst)
    }
}

pub fn install_ctrlc_handler(token: &CancellationToken) -> Result<()> {
    let presses = Arc::new(AtomicUsize::new(0));
    let token = token.clone();
    let presses_ref = Arc::clone(&presses);
    ctrlc::set_handler(move || {
        let seen = presses_ref.fetch_add(1, Ordering::SeqCst) + 1;
        if seen == 1 {
            token.cancel();
            eprintln!("received Ctrl+C, stopping after current work and writing partial report...");
        } else {
            eprintln!("received second Ctrl+C, exiting immediately");
            process::exit(130);
        }
    })?;
    Ok(())
}
