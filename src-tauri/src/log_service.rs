use crate::models::LogEntry;
use chrono::Local;
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use tauri::{AppHandle, Emitter};

#[derive(Clone)]
pub struct LogService {
    log_dir: PathBuf,
    entries: Arc<Mutex<Vec<LogEntry>>>,
    file_lock: Arc<Mutex<()>>,
    app_handle: Arc<Mutex<Option<AppHandle>>>,
}

impl LogService {
    pub fn new(base_dir: &Path) -> Self {
        let log_dir = base_dir.join("logs");
        let _ = fs::create_dir_all(&log_dir);
        Self {
            log_dir,
            entries: Arc::new(Mutex::new(Vec::new())),
            file_lock: Arc::new(Mutex::new(())),
            app_handle: Arc::new(Mutex::new(None)),
        }
    }

    pub fn set_app_handle(&self, handle: AppHandle) {
        if let Ok(mut guard) = self.app_handle.lock() {
            *guard = Some(handle);
        }
    }

    pub fn log_directory(&self) -> &Path {
        &self.log_dir
    }

    pub fn info(&self, source: &str, message: impl AsRef<str>) {
        self.write("Info", source, message.as_ref());
    }

    pub fn success(&self, source: &str, message: impl AsRef<str>) {
        self.write("Success", source, message.as_ref());
    }

    pub fn warn(&self, source: &str, message: impl AsRef<str>) {
        self.write("Warning", source, message.as_ref());
    }

    pub fn error(&self, source: &str, message: impl AsRef<str>) {
        self.write("Error", source, message.as_ref());
    }

    pub fn emit_status(&self, text: impl AsRef<str>) {
        if let Ok(guard) = self.app_handle.lock() {
            if let Some(handle) = guard.as_ref() {
                let _ = handle.emit("status-update", text.as_ref());
            }
        }
    }

    pub fn write(&self, level: &str, source: &str, message: &str) {
        let now = Local::now();
        let ts = now.format("%H:%M:%S").to_string();
        let tag = match level {
            "Success" => "OK",
            "Warning" => "WARN",
            "Error" => "ERR",
            _ => "INFO",
        };
        let formatted = format!("[{ts}] [{tag}] [{source}] {message}");
        let entry = LogEntry {
            timestamp: ts,
            level: level.to_string(),
            source: source.to_string(),
            message: message.to_string(),
            formatted: formatted.clone(),
        };

        // Append to daily UTF-8 (no BOM) log file
        {
            let _guard = self.file_lock.lock();
            let file_path = self
                .log_dir
                .join(format!("wocow-{}.log", now.format("%Y%m%d")));
            if let Ok(mut file) = OpenOptions::new().create(true).append(true).open(file_path) {
                let _ = writeln!(file, "{formatted}");
            }
        }

        if let Ok(mut list) = self.entries.lock() {
            list.push(entry.clone());
            const MAX_ENTRIES: usize = 2000;
            if list.len() > MAX_ENTRIES {
                let drain_count = list.len() - MAX_ENTRIES;
                list.drain(0..drain_count);
            }
        }

        if let Ok(guard) = self.app_handle.lock() {
            if let Some(handle) = guard.as_ref() {
                let _ = handle.emit("log-entry", &entry);
            }
        }
    }

    pub fn get_entries(&self) -> Vec<LogEntry> {
        self.entries
            .lock()
            .map(|g| g.clone())
            .unwrap_or_default()
    }

    pub fn clear(&self) {
        if let Ok(mut list) = self.entries.lock() {
            list.clear();
        }
    }
}
