//! A negative filter, never a source of results. Do not retain document text.
use crate::{document::DocumentKind, workspace};
use serde::{Deserialize, Serialize};
use std::{
    collections::HashMap,
    fs,
    hash::{DefaultHasher, Hash, Hasher},
    path::{Path, PathBuf},
    time::{Duration, SystemTime},
};

#[derive(Serialize, Deserialize)]
struct Entry {
    modified: SystemTime,
    size: u64,
    bits: [u64; 32],
}
type Index = HashMap<PathBuf, Entry>;

fn grams(text: &str) -> impl Iterator<Item = usize> + '_ {
    text.as_bytes().windows(3).map(|w| {
        w.iter()
            .fold(0usize, |v, c| v * 131 + usize::from(c.to_ascii_lowercase()))
            % 2048
    })
}
fn fingerprint(text: &str) -> [u64; 32] {
    let mut bits = [0; 32];
    // Unicode case folding can match ASCII. Always scan those documents.
    if !text.is_ascii() {
        return [u64::MAX; 32];
    }
    for i in grams(text) {
        bits[i / 64] |= 1 << (i % 64);
    }
    bits
}

fn path_for(dir: &Path, root: &Path) -> PathBuf {
    let mut h = DefaultHasher::new();
    root.hash(&mut h);
    dir.join(format!("search-{:016x}.json", h.finish()))
}

fn candidates_in(dir: &Path, root: &Path, files: &[PathBuf], query: &str) -> Vec<PathBuf> {
    let path = path_for(dir, root);
    let mut previous: Index = fs::metadata(&path)
        .ok()
        .filter(|m| m.len() <= 16 * 1024 * 1024)
        .and_then(|_| fs::read(&path).ok())
        .and_then(|data| serde_json::from_slice(&data).ok())
        .unwrap_or_default();
    let mut next = Index::new();
    let mut results = Vec::new();
    let mut changed = false;
    let mask = fingerprint(query);
    for file in files {
        if !DocumentKind::from_path(file).is_text_editable() {
            continue;
        }
        let Ok(meta) = fs::symlink_metadata(file) else {
            continue;
        };
        if !meta.is_file() || meta.len() > 512_000 {
            continue;
        }
        let Ok(modified) = meta.modified() else {
            results.push(file.clone());
            continue;
        };
        let size = meta.len();
        let entry = if let Some(e) = previous
            .remove(file)
            .filter(|e| e.modified == modified && e.size == size)
        {
            e
        } else {
            changed = true;
            let Ok((text, _)) = crate::text_file::read_text(file) else {
                continue;
            };
            Entry {
                modified,
                size,
                bits: fingerprint(&text),
            }
        };
        if !query.is_ascii()
            || mask
                .iter()
                .zip(entry.bits)
                .all(|(&need, have)| need & have == need)
        {
            results.push(file.clone());
        }
        next.insert(file.clone(), entry);
    }
    if (changed || !previous.is_empty())
        && !path.is_symlink()
        && fs::create_dir_all(dir).is_ok()
        && let Ok(data) = serde_json::to_vec(&next)
    {
        let _ = workspace::write_file_atomically(&path, data);
    }
    results
}

pub fn candidates(root: &Path, files: &[PathBuf], query: &str) -> Vec<PathBuf> {
    candidates_in(
        &crate::settings::config_dir().join("cache"),
        root,
        files,
        query,
    )
}
pub fn cleanup(dir: &Path) {
    if dir.is_symlink() {
        return;
    }
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    let mut caches = Vec::new();
    for entry in entries.flatten() {
        let name = entry.file_name();
        let Some(key) = name
            .to_str()
            .and_then(|n| n.strip_prefix("search-"))
            .and_then(|n| n.strip_suffix(".json"))
        else {
            continue;
        };
        if key.len() != 16
            || !key.bytes().all(|c| c.is_ascii_hexdigit())
            || !entry.file_type().is_ok_and(|t| t.is_file())
        {
            continue;
        }
        if let Ok(time) = entry.metadata().and_then(|m| m.modified()) {
            caches.push((time, entry.path()));
        }
    }
    caches.sort_unstable();
    for (i, (time, path)) in caches.into_iter().rev().enumerate() {
        if i >= 8
            || time
                .elapsed()
                .is_ok_and(|age| age > Duration::from_secs(30 * 86400))
        {
            let _ = fs::remove_file(path);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn invalidates_changes_and_only_prunes_owned_indexes() {
        let tmp = tempfile::tempdir().unwrap();
        let dir = tmp.path();
        let file = dir.join("note.md");
        let files = std::slice::from_ref(&file);
        fs::write(&file, "first").unwrap();
        assert!(candidates_in(dir, dir, files, "second").is_empty());
        assert_eq!(candidates_in(dir, dir, files, "FIRST"), files);
        fs::write(&file, "second").unwrap();
        assert_eq!(candidates_in(dir, dir, files, "second"), files);
        fs::remove_file(&file).unwrap();
        assert!(candidates_in(dir, dir, files, "second").is_empty());
        for i in 0..12 {
            fs::write(dir.join(format!("search-{i:016x}.json")), "").unwrap();
        }
        fs::write(dir.join("search-user.json"), "mine").unwrap();
        cleanup(dir);
        assert!(dir.join("search-user.json").exists());
        assert_eq!(fs::read_dir(dir).unwrap().count(), 9);
    }
}
