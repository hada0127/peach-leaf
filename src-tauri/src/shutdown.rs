use std::collections::HashSet;
use std::sync::{Mutex, atomic::{AtomicBool, Ordering}};
use tauri::{Emitter, Manager};

#[derive(Default)]
struct QuitRequest {
    generation: u64,
    pending: HashSet<String>,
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
        request.generation += 1;
        request.pending = windows.keys().filter(|label| label.as_str() != "color-picker")
            .cloned().collect();
        request.generation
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
        if generation != request.generation || !request.pending.remove(window.label()) {
            return Ok(());
        }
        saved && request.pending.is_empty()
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
