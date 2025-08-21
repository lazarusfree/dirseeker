use indicatif::{ProgressBar, ProgressStyle};
use std::sync::Arc;
use tokio::sync::Mutex;

#[derive(Clone)]
pub struct ProgressTracker {
    progress_bar: Option<Arc<ProgressBar>>,
    scanned: Arc<Mutex<usize>>,
    total: usize,
    quiet: bool,
}

impl ProgressTracker {
    pub fn new(total: usize, quiet: bool) -> Self {
        let progress_bar = if !quiet {
            let pb = ProgressBar::new(total as u64);
            let style = ProgressStyle::default_bar()
                .template("{spinner:.green} [{elapsed_precise}] [{bar:40.cyan/blue}] {pos}/{len} ({eta})")
                .unwrap()
                .tick_chars("⠋⠙⠹⠸⠼⠴⠦⠧⠇⠏");
            pb.set_style(style);
            Some(Arc::new(pb))
        } else {
            None
        };

        Self {
            progress_bar,
            scanned: Arc::new(Mutex::new(0)),
            total,
            quiet,
        }
    }

    pub async fn increment(&self) {
        let mut scanned = self.scanned.lock().await;
        *scanned += 1;
        
        if let Some(pb) = &self.progress_bar {
            pb.set_position(*scanned as u64);
        }
    }

    pub async fn finish(&self) {
        if let Some(pb) = &self.progress_bar {
            pb.finish_with_message("Scan completed!");
        }
    }

    pub async fn get_scanned(&self) -> usize {
        *self.scanned.lock().await
    }

    pub fn get_total(&self) -> usize {
        self.total
    }

    pub fn is_quiet(&self) -> bool {
        self.quiet
    }
}
