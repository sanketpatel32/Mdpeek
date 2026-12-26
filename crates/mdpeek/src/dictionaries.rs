use anyhow::{Context, Result, ensure};
use base64::{Engine as _, engine::general_purpose::STANDARD};
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::{collections::HashMap, fs, path::Path, time::Duration};

fn catalog() -> HashMap<String, [String; 3]> {
    serde_json::from_str(include_str!("dictionaries.json")).expect("pack catalog")
}
fn valid(bytes: &[u8], sum: &str) -> bool {
    format!("{:x}", Sha256::digest(bytes)) == sum
}

pub fn load(lang: &str, remove: bool) -> Result<Value> {
    let [pack, aff, dic] = catalog()
        .remove(lang)
        .context("No pack for this language")?;
    let dir = crate::settings::config_dir().join("dictionaries");
    fs::create_dir_all(&dir)?;
    let mut data = Vec::new();
    for (ext, sum) in [("aff", aff), ("dic", dic)] {
        let path = dir.join(format!("{lang}.{ext}"));
        ensure!(!path.is_symlink(), "Unexpected dictionary link");
        if remove {
            if path.exists() {
                fs::remove_file(path)?;
            }
            continue;
        }
        let bytes = if let Some(found) = fs::metadata(&path)
            .ok()
            .filter(|m| m.len() < 8_388_608)
            .and_then(|_| fs::read(&path).ok())
            .filter(|buf| valid(buf, &sum))
        {
            found
        } else {
            let url = if lang == "hi" {
                format!(
                    "https://raw.githubusercontent.com/LibreOffice/dictionaries/master/hi_IN/hi_IN.{ext}"
                )
            } else {
                format!("https://cdn.jsdelivr.net/npm/{pack}/index.{ext}")
            };
            let bytes = ureq::Agent::config_builder()
                .max_redirects(0)
                .timeout_global(Some(Duration::from_secs(40)))
                .build()
                .new_agent()
                .get(url)
                .call()?
                .body_mut()
                .with_config()
                .limit(8_388_608)
                .read_to_vec()?;
            ensure!(valid(&bytes, &sum), "Dictionary checksum mismatch");
            crate::workspace::write_file_atomically(&path, &bytes)?;
            bytes
        };
        data.push(STANDARD.encode(&bytes));
    }
    Ok(serde_json::json!(data))
}

pub fn cleanup(dir: &Path) {
    if dir.is_symlink() {
        return;
    }
    for lang in catalog().keys() {
        for ext in ["aff", "dic"] {
            let path = dir.join(format!("{lang}.{ext}"));
            if fs::symlink_metadata(&path).is_ok_and(|m| {
                m.is_file()
                    && m.modified().is_ok_and(|t| {
                        t.elapsed()
                            .is_ok_and(|a| a > Duration::from_secs(90 * 86400))
                    })
            }) {
                let _ = fs::remove_file(path);
            }
        }
    }
}
#[test]
fn rejects_unknown_packs() {
    assert!(load("../bad", false).is_err());
    assert!(!valid(b"bad", &catalog()["en"][1]));
}
