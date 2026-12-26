use std::{
    path::{Path, PathBuf},
    sync::atomic::{AtomicU32, Ordering},
    time::{SystemTime, UNIX_EPOCH},
};

use crate::{settings::file_identity, workspace::write_file_atomically};

pub const MAX_VERSIONS: usize = 20;
const MIN_INTERVAL_MS: u64 = 300_000;
const MAX_SNAPSHOT_BYTES: usize = 4 * 1024 * 1024;
static SUFFIX_COUNTER: AtomicU32 = AtomicU32::new(0);

#[derive(Clone, Debug)]
pub struct DocumentVersion {
    pub name: String,
    pub timestamp_ms: u64,
    pub size: u64,
    pub path: PathBuf,
    pub source_path: PathBuf,
}

pub fn record_previous_version(
    source_path: &Path,
    replacement: &str,
    force: bool,
) -> std::io::Result<bool> {
    if std::fs::metadata(source_path)
        .is_ok_and(|metadata| metadata.len() > MAX_SNAPSHOT_BYTES as u64)
    {
        return Ok(false);
    }
    let previous = match crate::text_file::read_text(source_path) {
        Ok((previous, _)) => previous,
        Err(error)
            if error
                .downcast_ref::<std::io::Error>()
                .is_some_and(|e| e.kind() == std::io::ErrorKind::NotFound) =>
        {
            return Ok(false);
        }
        Err(error) => return Err(std::io::Error::other(error)),
    };
    if previous == replacement {
        return Ok(false);
    }
    snapshot_in_root(&history_root(), source_path, &previous, force, now_ms())
}

pub fn record_restore_point(source_path: &Path, current: &str) -> std::io::Result<bool> {
    snapshot_in_root(&history_root(), source_path, current, true, now_ms())
}

pub fn list_versions(source_path: &Path) -> Vec<DocumentVersion> {
    list_versions_in(&history_root(), source_path)
}

pub fn read_version(version: &DocumentVersion) -> std::io::Result<String> {
    std::fs::read_to_string(&version.path)
}

pub fn version_label(version: &DocumentVersion) -> String {
    let time = chrono::DateTime::from_timestamp_millis(version.timestamp_ms as i64)
        .map(|time| {
            time.with_timezone(&chrono::Local)
                .format("%Y-%m-%d %H:%M:%S")
                .to_string()
        })
        .unwrap_or_else(|| version.timestamp_ms.to_string());
    format!("{time}  ·  {}", format_size(version.size))
}

fn history_root() -> PathBuf {
    crate::settings::config_dir().join("history")
}

fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis() as u64
}

fn snapshot_in_root(
    root: &Path,
    source_path: &Path,
    previous: &str,
    force: bool,
    mut ms: u64,
) -> std::io::Result<bool> {
    if previous.is_empty() || previous.len() > MAX_SNAPSHOT_BYTES {
        return Ok(false);
    }
    let mut versions = list_versions_in(root, source_path);
    if let Some(latest) = versions.first() {
        if std::fs::read(&latest.path).is_ok_and(|bytes| bytes == previous.as_bytes()) {
            return Ok(false);
        }
        if !force && ms.saturating_sub(latest.timestamp_ms) < MIN_INTERVAL_MS {
            return Ok(false);
        }
        ms = ms.max(latest.timestamp_ms.saturating_add(1));
    }

    let directory = version_dir_in(root, source_path);
    std::fs::create_dir_all(&directory)?;
    let extension = snapshot_extension(source_path);
    let name = format!("{ms:013}-{}.{extension}", unique_suffix());
    let path = directory.join(&name);
    write_file_atomically(&path, previous)?;

    versions.insert(
        0,
        DocumentVersion {
            name,
            timestamp_ms: ms,
            size: previous.len() as u64,
            path,
            source_path: source_path.to_path_buf(),
        },
    );
    for version in versions.drain(MAX_VERSIONS.min(versions.len())..) {
        let _ = std::fs::remove_file(version.path);
    }
    Ok(true)
}

fn list_versions_in(root: &Path, source_path: &Path) -> Vec<DocumentVersion> {
    let directory = version_dir_in(root, source_path);
    let Ok(entries) = std::fs::read_dir(&directory) else {
        return Vec::new();
    };
    let mut versions = entries
        .flatten()
        .filter_map(|entry| {
            let name = entry.file_name().to_string_lossy().into_owned();
            let timestamp_ms = timestamp_of(&name)?;
            let size = entry.metadata().map_or(0, |metadata| metadata.len());
            Some(DocumentVersion {
                name,
                timestamp_ms,
                size,
                path: entry.path(),
                source_path: source_path.to_path_buf(),
            })
        })
        .collect::<Vec<_>>();
    versions.sort_by(|a, b| b.name.cmp(&a.name));
    versions
}

fn timestamp_of(name: &str) -> Option<u64> {
    name.split_once('-')?.0.parse().ok()
}

fn snapshot_extension(source_path: &Path) -> String {
    source_path
        .extension()
        .and_then(|extension| extension.to_str())
        .filter(|extension| {
            !extension.is_empty()
                && extension.len() <= 10
                && extension.bytes().all(|byte| byte.is_ascii_alphanumeric())
        })
        .map(|extension| extension.to_ascii_lowercase())
        .unwrap_or_else(|| "txt".to_string())
}

fn version_dir_in(root: &Path, source_path: &Path) -> PathBuf {
    root.join(source_key(source_path))
}

fn source_key(path: &Path) -> String {
    let identity = file_identity(path);
    let normalized = identity.to_string_lossy().replace('\\', "/");
    #[cfg(windows)]
    let normalized = normalized.to_lowercase();
    let mut hash = 0xcbf2_9ce4_8422_2325_u64;
    for byte in normalized.as_bytes() {
        hash ^= u64::from(*byte);
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
    format!("{hash:016x}")
}

fn unique_suffix() -> String {
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default();
    let counter = SUFFIX_COUNTER.fetch_add(1, Ordering::Relaxed);
    let value = (now.subsec_nanos() as u64) << 32
        | u64::from(counter) << 8
        | u64::from(std::process::id() & 0xff);
    format!("{value:08x}")
}

fn format_size(size: u64) -> String {
    if size < 1024 {
        format!("{size} B")
    } else if size < 1024 * 1024 {
        format!("{:.1} KB", size as f64 / 1024.)
    } else {
        format!("{:.1} MB", size as f64 / (1024. * 1024.))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn test_root(name: &str) -> PathBuf {
        let root =
            std::env::temp_dir().join(format!("mdpeek-history-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).unwrap();
        root
    }

    #[test]
    fn snapshots_skip_identical_content_and_throttle_automatic_saves() {
        let root = test_root("throttle");
        let source = Path::new("note.md");
        assert!(snapshot_in_root(&root, source, "first", false, 1_000_000).unwrap());
        assert!(!snapshot_in_root(&root, source, "first", true, 1_000_001).unwrap());
        assert!(!snapshot_in_root(&root, source, "second", false, 1_000_002).unwrap());
        assert!(snapshot_in_root(&root, source, "second", true, 1_000_003).unwrap());
        assert_eq!(list_versions_in(&root, source).len(), 2);
        let _ = std::fs::remove_dir_all(root);
    }

    #[test]
    fn automatic_snapshot_resumes_after_the_interval() {
        let root = test_root("interval");
        let source = Path::new("note.md");
        assert!(snapshot_in_root(&root, source, "first", false, 1_000_000).unwrap());
        assert!(snapshot_in_root(&root, source, "second", false, 1_300_000).unwrap());
        assert_eq!(list_versions_in(&root, source).len(), 2);
        let _ = std::fs::remove_dir_all(root);
    }

    #[test]
    fn keeps_the_newest_twenty_versions() {
        let root = test_root("retention");
        let source = Path::new("note.md");
        for index in 0..25 {
            let ms = 1_000_000 + index * MIN_INTERVAL_MS;
            assert!(
                snapshot_in_root(&root, source, &format!("version {index}"), false, ms).unwrap()
            );
        }
        let versions = list_versions_in(&root, source);
        assert_eq!(versions.len(), MAX_VERSIONS);
        assert_eq!(
            std::fs::read_to_string(&versions[0].path).unwrap(),
            "version 24"
        );
        assert_eq!(
            std::fs::read_to_string(&versions[MAX_VERSIONS - 1].path).unwrap(),
            "version 5"
        );
        let _ = std::fs::remove_dir_all(root);
    }

    #[test]
    fn timestamped_names_sort_newest_first() {
        let root = test_root("ordering");
        let source = Path::new("note.md");
        assert!(snapshot_in_root(&root, source, "first", false, 1_000_000).unwrap());
        assert!(snapshot_in_root(&root, source, "second", true, 1_000_001).unwrap());
        let versions = list_versions_in(&root, source);
        assert_eq!(versions[0].timestamp_ms, 1_000_001);
        assert_eq!(versions[1].timestamp_ms, 1_000_000);
        let _ = std::fs::remove_dir_all(root);
    }

    #[test]
    fn reads_snapshot_contents_for_comparison_and_reports_a_removed_snapshot() {
        let root = tempfile::tempdir().unwrap();
        let source = root.path().join("note.md");
        let current = "Current document text";
        std::fs::write(&source, current).unwrap();
        let previous = "# Saved café\n\n- [ ] Task\n";
        assert!(snapshot_in_root(root.path(), &source, previous, true, 1_000_000).unwrap());
        let versions = list_versions_in(root.path(), &source);
        assert_eq!(read_version(&versions[0]).unwrap(), previous);
        std::fs::write(&versions[0].path, "").unwrap();
        assert_eq!(read_version(&versions[0]).unwrap(), "");
        std::fs::remove_file(&versions[0].path).unwrap();
        assert_eq!(
            read_version(&versions[0]).unwrap_err().kind(),
            std::io::ErrorKind::NotFound
        );
        assert_eq!(std::fs::read_to_string(source).unwrap(), current);
    }
}
