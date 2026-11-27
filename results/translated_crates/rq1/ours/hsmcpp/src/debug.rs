use std::io::{BufWriter, Write};
use std::fs::{File, OpenOptions};
use std::time::{SystemTime, UNIX_EPOCH};

pub struct DebugManager {
    writer: Option<BufWriter<File>>,
}

impl DebugManager {
    pub fn new() -> Self {
        DebugManager { writer: None }
    }

    /// Enable debugging. `path` is an optional custom path; if None, uses env var
    /// `HSMDEBUG_LOG` or default "hsmdebug.log". Returns true if logging is active after the call.
    pub fn enable(&mut self, path: Option<&str>) -> bool {
        if self.writer.is_some() {
            return true;
        }
        let resolved_path: String = match path {
            Some(p) => p.to_string(),
            None => std::env::var("HSMCPP_DUMP_PATH").unwrap_or_else(|_| "./dump.hsmlog".to_string()),
        };
        let exists = std::fs::metadata(&resolved_path).is_ok();
        match OpenOptions::new().create(true).append(true).open(&resolved_path) {
            Ok(file) => {
                let mut buf_writer = BufWriter::new(file);
                if !exists {
                    if buf_writer.write_all(b"---\n").is_err() {
                        return false;
                    }
                    if buf_writer.flush().is_err() {
                        return false;
                    }
                }
                self.writer = Some(buf_writer);
                true
            }
            Err(_) => false,
        }
    }

    /// Disable debugging, closing the log file.
    pub fn disable(&mut self) {
        if let Some(writer) = self.writer.take() {
            drop(writer); // this flushes and closes
        }
    }

    /// Write a message to the log file and flush it.
    /// The message should already include context (states, event, timestamp).
    pub fn log_event(&mut self, msg: &str) {
        if let Some(ref mut writer) = self.writer {
            let ts = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap_or_default()
                .as_millis();
            let _ = writeln!(writer, "timestamp: {ts} msg: {msg}");
            let _ = writer.flush();
        }
    }
}
