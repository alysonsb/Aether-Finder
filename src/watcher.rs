use notify::{Event, RecommendedWatcher, RecursiveMode, Watcher};
use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, Receiver};
use std::time::{Duration, Instant};

/// Real-time filesystem watcher for the currently open folder (debounced).
pub struct DirWatcher {
    watcher: Option<RecommendedWatcher>,
    watched_dir: Option<PathBuf>,
    rx: Receiver<()>,
    tx: mpsc::Sender<()>,
    last_trigger: Instant,
    pending_reload: bool,
}

impl DirWatcher {
    pub fn new() -> Self {
        let (tx, rx) = mpsc::channel();
        Self {
            watcher: None,
            watched_dir: None,
            rx,
            tx,
            last_trigger: Instant::now() - Duration::from_secs(10),
            pending_reload: false,
        }
    }

    pub fn watch(&mut self, dir: &Path, ctx: egui::Context) {
        if self.watched_dir.as_deref() == Some(dir) {
            return;
        }
        // Drop previous watcher cleanly
        self.watcher = None;
        self.watched_dir = Some(dir.to_path_buf());

        let tx = self.tx.clone();
        let watcher_res = notify::recommended_watcher(move |res: notify::Result<Event>| {
            if let Ok(ev) = res {
                // Ignore pure access events to avoid unnecessary reloads
                if !matches!(ev.kind, notify::EventKind::Access(_)) {
                    let _ = tx.send(());
                    ctx.request_repaint();
                }
            }
        });

        if let Ok(mut w) = watcher_res {
            if w.watch(dir, RecursiveMode::NonRecursive).is_ok() {
                self.watcher = Some(w);
            }
        }
    }

    /// Returns true when the active folder should be reloaded (debounced ~250ms).
    pub fn poll_changed(&mut self) -> bool {
        let mut saw_event = false;
        while self.rx.try_recv().is_ok() {
            saw_event = true;
        }
        if saw_event {
            self.pending_reload = true;
            self.last_trigger = Instant::now();
        }
        if self.pending_reload && self.last_trigger.elapsed() >= Duration::from_millis(250) {
            self.pending_reload = false;
            return true;
        }
        false
    }
}
