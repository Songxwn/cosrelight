use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};

use chrono::Local;
use tauri::{AppHandle, Emitter};
use uuid::Uuid;

use crate::models::{LogEntry, Photo};

/// Event name used to stream log entries to the webview in real time.
pub const LOG_EVENT: &str = "cosrelight-log";
const LOG_FILE: &str = "interaction.log.jsonl";
const MAX_LOG_FILE_BYTES: u64 = 700_000;

pub fn log_path(data_dir: &Path) -> PathBuf {
    data_dir.join(LOG_FILE)
}

/// Redact URLs / API keys from arbitrary text and bound its length. This is a
/// last line of defence: callers already avoid passing addresses and secrets.
pub fn sanitize_log_text(raw: &str, max_chars: usize) -> String {
    let mut out = String::with_capacity(raw.len());
    let mut rest = raw;
    loop {
        let mut next: Option<(usize, &str, &str)> = None;
        for (marker, replacement) in [
            ("https://", "[地址已隐藏]"),
            ("http://", "[地址已隐藏]"),
            ("sk-", "[Key已隐藏]"),
        ] {
            if let Some(pos) = rest.find(marker) {
                if next.map_or(true, |(best, _, _)| pos < best) {
                    next = Some((pos, marker, replacement));
                }
            }
        }
        let Some((pos, marker, replacement)) = next else {
            out.push_str(rest);
            break;
        };
        out.push_str(&rest[..pos]);
        out.push_str(replacement);
        let after = &rest[pos + marker.len()..];
        let end = after
            .char_indices()
            .find(|(_, ch)| ch.is_whitespace() || "\"'<>)]}，。；、）】".contains(*ch))
            .map(|(idx, _)| idx)
            .unwrap_or(after.len());
        rest = &after[end..];
    }

    let chars: Vec<char> = out.chars().collect();
    if chars.len() <= max_chars {
        return out;
    }
    let mut truncated: String = chars.into_iter().take(max_chars).collect();
    truncated.push('…');
    truncated
}

fn rotate_if_needed(path: &Path) {
    let Ok(meta) = fs::metadata(path) else {
        return;
    };
    if meta.len() <= MAX_LOG_FILE_BYTES {
        return;
    }
    let Ok(text) = fs::read_to_string(path) else {
        return;
    };
    let lines: Vec<&str> = text.lines().collect();
    let keep_from = lines.len().saturating_sub(200);
    let mut kept = lines[keep_from..].join("\n");
    if !kept.is_empty() {
        kept.push('\n');
    }
    let _ = fs::write(path, kept);
}

pub fn append_log(data_dir: &Path, entry: &LogEntry) {
    if fs::create_dir_all(data_dir).is_err() {
        return;
    }
    let path = log_path(data_dir);
    rotate_if_needed(&path);
    if let Ok(mut file) = OpenOptions::new().create(true).append(true).open(&path) {
        if let Ok(line) = serde_json::to_string(entry) {
            let _ = writeln!(file, "{line}");
        }
    }
}

/// Read the persisted log history in chronological order (last `max` entries).
pub fn tail_logs(data_dir: &Path, max: usize) -> Vec<LogEntry> {
    let Ok(text) = fs::read_to_string(log_path(data_dir)) else {
        return Vec::new();
    };
    let mut logs: Vec<LogEntry> = text
        .lines()
        .filter(|line| !line.trim().is_empty())
        .filter_map(|line| serde_json::from_str::<LogEntry>(line).ok())
        .collect();
    if logs.len() > max {
        logs = logs.split_off(logs.len() - max);
    }
    logs
}

pub fn clear_logs(data_dir: &Path) -> Result<(), String> {
    let path = log_path(data_dir);
    if path.is_file() {
        fs::remove_file(&path).map_err(|e| format!("无法清空交互日志: {e}"))?;
    }
    Ok(())
}

/// Build, persist and broadcast one interaction-log entry.
#[allow(clippy::too_many_arguments)]
pub fn emit(
    app: &AppHandle,
    data_dir: &Path,
    level: &str,
    stage: &str,
    photo: Option<&Photo>,
    message: impl Into<String>,
    detail: Option<String>,
) -> LogEntry {
    let entry = LogEntry {
        id: Uuid::new_v4().to_string(),
        ts: Local::now().format("%Y-%m-%d %H:%M:%S").to_string(),
        level: level.to_string(),
        stage: stage.to_string(),
        photo_id: photo.map(|p| p.id.clone()),
        photo_name: photo.map(|p| p.name.clone()),
        message: sanitize_log_text(&message.into(), 400),
        detail: detail.map(|d| sanitize_log_text(&d, 1400)),
    };
    append_log(data_dir, &entry);
    let _ = app.emit(LOG_EVENT, &entry);
    entry
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sanitizer_redacts_urls_and_keys_and_truncates() {
        let raw = "request to https://secret.example.com/v1/images/edits failed; key sk-abc123XYZ, retry http://10.0.0.2:3000/v1";
        let clean = sanitize_log_text(raw, 400);
        assert!(!clean.contains("secret.example.com"));
        assert!(!clean.contains("sk-abc123XYZ"));
        assert!(!clean.contains("10.0.0.2"));
        assert!(clean.contains("[地址已隐藏]"));
        assert!(clean.contains("[Key已隐藏]"));
        assert!(clean.contains("failed"));
        let long = "光".repeat(30);
        let cut = sanitize_log_text(&long, 10);
        assert_eq!(cut.chars().count(), 11);
        assert!(cut.ends_with('…'));
    }

    #[test]
    fn logs_append_tail_rotate_and_clear() {
        let dir = std::env::temp_dir().join(format!("cosrelight-log-test-{}", Uuid::new_v4()));
        fs::create_dir_all(&dir).unwrap();
        for i in 0..5 {
            let entry = LogEntry {
                id: format!("id-{i}"),
                ts: "2026-12-24 10:00:00".into(),
                level: "info".into(),
                stage: "request".into(),
                photo_id: None,
                photo_name: None,
                message: format!("msg-{i}"),
                detail: None,
            };
            append_log(&dir, &entry);
        }
        let tail = tail_logs(&dir, 3);
        assert_eq!(tail.len(), 3);
        assert_eq!(tail.first().unwrap().message, "msg-2");
        assert_eq!(tail.last().unwrap().message, "msg-4");
        clear_logs(&dir).unwrap();
        assert!(tail_logs(&dir, 10).is_empty());
        let _ = fs::remove_dir_all(&dir);
    }
}
