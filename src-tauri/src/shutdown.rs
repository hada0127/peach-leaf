use std::collections::HashSet;
use std::sync::{Mutex, atomic::{AtomicBool, Ordering}};
use tauri::{Emitter, Manager};

#[derive(Default)]
struct QuitRequest {
    generation: u64,
    pending: HashSet<String>,
}

impl QuitRequest {
    fn begin(&mut self, labels: impl Iterator<Item = String>) -> u64 {
        self.generation += 1;
        self.pending = labels.filter(|label| label != "color-picker").collect();
        self.generation
    }

    fn acknowledge(&mut self, label: &str, generation: u64, saved: bool) -> Option<bool> {
        if generation != self.generation || !self.pending.remove(label) { return None; }
        if !saved { self.pending.clear(); }
        Some(saved && self.pending.is_empty())
    }
}

static REQUEST: once_cell::sync::Lazy<Mutex<QuitRequest>> =
    once_cell::sync::Lazy::new(|| Mutex::new(QuitRequest::default()));
static EXITING: AtomicBool = AtomicBool::new(false);

pub fn is_exiting() -> bool {
    EXITING.load(Ordering::SeqCst)
}

pub fn is_pending() -> bool {
    !REQUEST.lock().unwrap().pending.is_empty()
}

pub fn request_quit(app: &tauri::AppHandle) {
    let windows = app.webview_windows();
    let generation = {
        let mut request = REQUEST.lock().unwrap();
        // An explicit retry refreshes waiters after a window initializes or closes.
        if is_exiting() { return; }
        let generation = request.begin(windows.keys().cloned());
        generation
    };
    if windows.keys().all(|label| label == "color-picker") {
        if let Err(error) = finish_quit(app) {
            eprintln!("Could not quit: {}", error);
        }
        return;
    }
    for (label, window) in windows {
        if label != "color-picker" {
            if let Err(error) = window.emit("prepare-quit", generation) {
                cancel_quit(app);
                eprintln!("Could not request note save: {}", error);
                return;
            }
        }
    }
}

fn cancel_quit(app: &tauri::AppHandle) {
    REQUEST.lock().unwrap().pending.clear();
    let _ = app.emit("cancel-quit", ());
}

fn finish_quit(app: &tauri::AppHandle) -> Result<(), String> {
    crate::commands::window::save_window_state_impl(app)?;
    EXITING.store(true, Ordering::SeqCst);
    app.exit(0);
    Ok(())
}

#[tauri::command]
pub fn note_ready_to_quit(
    app: tauri::AppHandle,
    window: tauri::WebviewWindow,
    generation: u64,
    saved: bool,
) -> Result<(), String> {
    let complete = {
        let mut request = REQUEST.lock().unwrap();
        let Some(complete) = request.acknowledge(window.label(), generation, saved) else {
            return Ok(());
        };
        complete
    };
    if !saved {
        cancel_quit(&app);
    } else if complete {
        if let Err(error) = finish_quit(&app) {
            cancel_quit(&app);
            return Err(error);
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn overlapping_native_and_menu_quit_ignore_old_success_and_failure() {
        let mut request = QuitRequest::default();
        let old = request.begin(["first", "second"].into_iter().map(str::to_owned));
        let generation = request.begin(["first", "second", "color-picker"].into_iter().map(str::to_owned));
        assert_ne!(old, generation);
        assert_eq!(request.acknowledge("first", old, true), None);
        assert_eq!(request.acknowledge("second", old, false), None);
        assert_eq!(request.acknowledge("first", generation, true), Some(false));
        assert_eq!(request.acknowledge("first", generation, true), None);
        assert_eq!(request.acknowledge("color-picker", generation, true), None);
        assert_eq!(request.acknowledge("second", generation, true), Some(true));
    }

    #[test]
    fn failed_save_cancels_all_replies_and_retry_uses_new_generation() {
        let mut request = QuitRequest::default();
        let first = request.begin(["one", "two"].into_iter().map(str::to_owned));
        assert_eq!(request.acknowledge("one", first, false), Some(false));
        assert!(request.pending.is_empty());
        assert_eq!(request.acknowledge("two", first, true), None);
        let retry = request.begin(["one", "two"].into_iter().map(str::to_owned));
        assert_ne!(first, retry);
        assert_eq!(request.acknowledge("two", first, true), None);
        assert_eq!(request.acknowledge("one", retry, true), Some(false));
        assert_eq!(request.acknowledge("two", retry, true), Some(true));
    }

    #[test]
    fn no_notes_or_only_color_picker_has_no_save_waiters() {
        let mut request = QuitRequest::default();
        request.begin(["color-picker".to_owned()].into_iter());
        assert!(request.pending.is_empty());
        request.begin(std::iter::empty());
        assert!(request.pending.is_empty());
    }
    #[test]
    fn retry_recovers_missed_delivery_and_destroyed_window() {
        let mut request = QuitRequest::default();
        let missed = request.begin(["initializing", "closing"].into_iter().map(str::to_owned));
        // Neither window replied. On retry, the first is ready and the second is gone.
        let retry = request.begin(["initializing".to_owned()].into_iter());
        assert_eq!(request.acknowledge("closing", missed, true), None);
        assert_eq!(request.acknowledge("initializing", retry, true), Some(true));
        // A retry after the last window disappeared must not retain an abandoned waiter.
        request.begin(["last".to_owned()].into_iter());
        request.begin(std::iter::empty());
        assert!(request.pending.is_empty());
    }

}
