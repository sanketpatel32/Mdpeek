use crate::{document::DocumentKind, text_file, workspace};
use anyhow::{Context, Result, ensure};
use serde_json::{Value, json};
use std::{
    collections::HashMap,
    io::Write,
    path::{Component, Path, PathBuf},
};

pub fn create(root: &Path, name: &str, directory: bool) -> Result<PathBuf> {
    ensure!(
        matches!(
            Path::new(name).components().collect::<Vec<_>>().as_slice(),
            [Component::Normal(_)]
        ) && !name.contains(['/', '\\', ':'])
            && !name.starts_with('.')
            && name.trim() == name
            && !name.ends_with('.'),
        "Choose a file name within this folder"
    );
    let dest = root.join(name);
    if directory {
        std::fs::create_dir(&dest)?;
    } else {
        ensure!(
            DocumentKind::from_path(&dest).is_text_editable(),
            "Choose a text file"
        );
        std::fs::File::create_new(&dest)?;
    }
    Ok(dest)
}

pub fn daily(root: &Path, date: Option<&str>, carry: bool) -> Result<PathBuf> {
    let date = match date {
        Some(value) => chrono::NaiveDate::parse_from_str(value, "%Y-%m-%d")?,
        None => chrono::Local::now().date_naive(),
    };
    let dir = root.join("daily");
    std::fs::create_dir_all(&dir)?;
    ensure!(
        !dir.is_symlink() && dir.canonicalize()?.starts_with(root.canonicalize()?),
        "Daily folder outside workspace"
    );
    let file = dir.join(format!("{date}.md"));
    ensure!(!file.is_symlink(), "Linked daily note");
    if !file.exists() {
        let mut tasks = Vec::new();
        if carry && let Some(previous) = date.pred_opt() {
            let path = dir.join(format!("{previous}.md"));
            if path.is_file() && !path.is_symlink() {
                let (text, _) = text_file::read_text(&path)?;
                tasks = crate::document::open_markdown_tasks(&text)
                    .into_iter()
                    .map(|task| format!("- [ ] {}", task.text))
                    .collect();
            }
        }
        if tasks.is_empty() {
            tasks.push("- [ ] ".into());
        }
        let mut output = std::fs::File::create_new(&file)?;
        writeln!(
            output,
            "# {date}\n\n## Notes\n\n## Tasks\n\n{}",
            tasks.join("\n")
        )?;
    }
    Ok(file)
}

pub fn inbox(root: &Path, buffers: &Value) -> Vec<Value> {
    let mut open = HashMap::new();
    if let Some(rows) = buffers.as_array() {
        for row in rows {
            if let (Some(path), Some(text)) = (row["path"].as_str(), row["text"].as_str())
                && Path::new(path).starts_with(root)
            {
                open.insert(
                    crate::settings::file_identity(Path::new(path)),
                    text.to_owned(),
                );
            }
        }
    }
    workspace::collect_workspace_tasks(root,&open,1000).into_iter().map(|entry|json!({"path":root.join(entry.relative_path),"line":entry.task.line,"text":entry.task.text})).collect()
}

pub fn git_diff(root: &Path, path: &Path) -> Result<String> {
    let relative = path.strip_prefix(root).context("File outside folder")?;
    ensure!(
        relative
            .components()
            .all(|c| matches!(c, Component::Normal(_))),
        "Invalid file"
    );
    let mut command = std::process::Command::new("git");
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        command.creation_flags(0x08000000);
    }
    let output = command
        .current_dir(root)
        .args([
            "--no-pager",
            "--literal-pathspecs",
            "-c",
            "core.fsmonitor=false",
            "diff",
            "--no-ext-diff",
            "--no-textconv",
            "--no-color",
            "HEAD",
            "--",
        ])
        .arg(relative)
        .output()
        .context("Install Git to compare revisions")?;
    ensure!(
        output.status.success(),
        "Open a folder with a Git commit first"
    );
    ensure!(output.stdout.len() < 4 * 1024 * 1024, "Diff exceeds 4 MiB");
    Ok(String::from_utf8_lossy(&output.stdout).into_owned())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn create_only_new_children() {
        let tmp = tempfile::tempdir().unwrap();
        for name in ["../escape.md", "folder/a.md", ".git", "C:\\outside.md", ""] {
            assert!(create(tmp.path(), name, false).is_err())
        }
        let file = create(tmp.path(), "draft.md", false).unwrap();
        std::fs::write(&file, "hello").unwrap();
        assert!(create(tmp.path(), "draft.md", false).is_err());
        assert_eq!(std::fs::read_to_string(file).unwrap(), "hello");
    }
    #[test]
    fn daily_carries_only_open_tasks_on_creation() {
        let tmp = tempfile::tempdir().unwrap();
        let yesterday = daily(tmp.path(), Some("2026-12-31"), false).unwrap();
        std::fs::write(yesterday, "- [ ] Pending\n- [x] Done").unwrap();
        let next = daily(tmp.path(), Some("2027-01-01"), true).unwrap();
        let value = std::fs::read_to_string(&next).unwrap();
        assert!(value.contains("Pending") && !value.contains("Done"));
        std::fs::write(next, "keep").unwrap();
        assert_eq!(
            std::fs::read_to_string(daily(tmp.path(), Some("2027-01-01"), true).unwrap()).unwrap(),
            "keep"
        );
        assert!(daily(tmp.path(), Some("2027-02-30"), true).is_err());
    }
}
