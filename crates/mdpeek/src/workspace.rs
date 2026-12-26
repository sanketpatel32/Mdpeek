use std::{
    borrow::Cow,
    collections::HashMap,
    path::{Path, PathBuf},
};

use gpui_kit::component::tree::TreeItem;

use crate::document::{DocumentKind, MarkdownTask, open_markdown_tasks};
use crate::{links::backlink_offsets, settings::file_identity};

const MAX_ENTRIES: usize = 2_000;
const MAX_DEPTH: usize = 8;
const SKIPPED_DIRECTORIES: &[&str] = &[
    ".git",
    "node_modules",
    "target",
    "dist",
    ".vite",
    ".idea",
    ".vscode",
];

pub fn build_file_items(root: &Path) -> Vec<TreeItem> {
    let mut remaining = MAX_ENTRIES;
    build_items_inner(root, root, 0, &mut remaining)
}

fn build_items_inner(
    root: &Path,
    path: &Path,
    depth: usize,
    remaining: &mut usize,
) -> Vec<TreeItem> {
    if depth > MAX_DEPTH || *remaining == 0 {
        return Vec::new();
    }

    let Ok(entries) = std::fs::read_dir(path) else {
        return Vec::new();
    };

    let mut items = entries
        .flatten()
        .filter_map(|entry| {
            if *remaining == 0 {
                return None;
            }

            let kind = entry.file_type().ok()?;
            if !kind.is_file() && !kind.is_dir() {
                return None;
            }
            let path = entry.path();
            let name = path.file_name()?.to_str()?.to_string();
            if name.starts_with('.') && name != ".env" {
                return None;
            }
            if kind.is_dir() && SKIPPED_DIRECTORIES.contains(&name.as_str()) {
                return None;
            }

            *remaining = remaining.saturating_sub(1);
            let id = file_tree_id(root, &path);
            if kind.is_dir() {
                let children = build_items_inner(root, &path, depth + 1, remaining);
                Some(TreeItem::new(id, name).children(children))
            } else {
                Some(TreeItem::new(id, name))
            }
        })
        .collect::<Vec<_>>();

    items.sort_by(|a, b| {
        b.is_folder()
            .cmp(&a.is_folder())
            .then_with(|| a.label.cmp(&b.label))
    });
    items
}

pub fn file_tree_id(root: &Path, path: &Path) -> String {
    path.strip_prefix(root)
        .unwrap_or(path)
        .to_string_lossy()
        .replace('\\', "/")
}

pub fn resolve_tree_path(root: &Path, id: &str) -> PathBuf {
    root.join(id)
}

pub fn collect_files(root: &Path, limit: usize) -> Vec<PathBuf> {
    let mut files = Vec::new();
    collect_files_inner(root, 0, limit, &mut files);
    files.sort();
    files
}

fn collect_files_inner(path: &Path, depth: usize, limit: usize, files: &mut Vec<PathBuf>) {
    if files.len() >= limit || depth > MAX_DEPTH {
        return;
    }
    let Ok(entries) = std::fs::read_dir(path) else {
        return;
    };
    for entry in entries.flatten() {
        if files.len() >= limit {
            return;
        }
        let Ok(kind) = entry.file_type() else {
            continue;
        };
        let name = entry.file_name();
        let name = name.to_string_lossy();
        let path = entry.path();
        if kind.is_dir() {
            if !SKIPPED_DIRECTORIES.contains(&name.as_ref()) {
                collect_files_inner(&path, depth + 1, limit, files);
            }
        } else if kind.is_file() {
            files.push(path);
        }
    }
}

pub(crate) struct WorkspaceTask {
    pub relative_path: PathBuf,
    pub task: MarkdownTask,
}

fn workspace_markdown_files(root: &Path) -> impl Iterator<Item = PathBuf> {
    collect_files(root, 1_000)
        .into_iter()
        .filter(|path| DocumentKind::from_path(path) == DocumentKind::Markdown)
}

fn workspace_markdown_source<'a>(
    path: &Path,
    identity: &Path,
    open_buffers: &'a HashMap<PathBuf, String>,
) -> Option<Cow<'a, str>> {
    if let Some(source) = open_buffers.get(identity) {
        return (source.len() <= 512_000).then_some(Cow::Borrowed(source.as_str()));
    }
    let metadata = std::fs::metadata(path).ok()?;
    if !metadata.is_file() || metadata.len() > 512_000 {
        return None;
    }
    let (source, _) = crate::text_file::read_text(path).ok()?;
    Some(Cow::Owned(source))
}

pub(crate) fn collect_workspace_tasks(
    root: &Path,
    open_buffers: &HashMap<PathBuf, String>,
    limit: usize,
) -> Vec<WorkspaceTask> {
    let mut tasks = Vec::new();
    for path in workspace_markdown_files(root) {
        if tasks.len() == limit {
            break;
        }
        let (Ok(relative_path), Some(source)) = (
            path.strip_prefix(root),
            workspace_markdown_source(&path, &file_identity(&path), open_buffers),
        ) else {
            continue;
        };
        tasks.extend(
            open_markdown_tasks(&source)
                .into_iter()
                .take(limit - tasks.len())
                .map(|task| WorkspaceTask {
                    relative_path: relative_path.to_path_buf(),
                    task,
                }),
        );
    }
    tasks
}

#[derive(Clone, Debug)]
pub struct SearchMatch {
    pub path: PathBuf,
    pub line: usize,
    pub offset: usize,
    pub text: String,
}

pub(crate) fn find_backlinks(
    root: &Path,
    target: &Path,
    open_buffers: &HashMap<PathBuf, String>,
    limit: usize,
) -> Vec<SearchMatch> {
    let target = file_identity(target);
    let mut matches = Vec::new();
    for path in workspace_markdown_files(root) {
        if matches.len() == limit {
            break;
        }
        let identity = file_identity(&path);
        if identity == target {
            continue;
        }
        let Some(directory) = path.parent() else {
            continue;
        };
        let Some(source) = workspace_markdown_source(&path, &identity, open_buffers) else {
            continue;
        };
        if !source.contains('[') {
            continue;
        }
        let mut line = 1;
        let mut previous_offset = 0;
        for offset in backlink_offsets(&source, directory, &target)
            .into_iter()
            .take(limit - matches.len())
        {
            line += source[previous_offset..offset]
                .bytes()
                .filter(|&byte| byte == b'\n')
                .count();
            previous_offset = offset;
            matches.push(SearchMatch {
                path: path.clone(),
                line,
                offset,
                text: source[offset..]
                    .lines()
                    .next()
                    .unwrap_or_default()
                    .chars()
                    .take(120)
                    .collect(),
            });
        }
    }
    matches
}

pub fn search_files(root: &Path, query: &str, limit: usize) -> Vec<SearchMatch> {
    let query = query.trim();
    if query.len() < 2 {
        return Vec::new();
    }
    let Ok(pattern) = regex::RegexBuilder::new(&regex::escape(query))
        .case_insensitive(true)
        .build()
    else {
        return Vec::new();
    };
    let mut matches = Vec::new();
    for path in collect_files(root, 1_000) {
        if !DocumentKind::from_path(&path).is_text_editable() {
            continue;
        }
        if matches.len() >= limit {
            break;
        }
        let Ok(metadata) = std::fs::metadata(&path) else {
            continue;
        };
        if metadata.len() > 512_000 {
            continue;
        }
        let Ok((content, _)) = crate::text_file::read_text(&path) else {
            continue;
        };
        let mut offset = 0;
        for (line_ix, line) in content.split_inclusive('\n').enumerate() {
            if let Some(found) = pattern.find(line) {
                matches.push(SearchMatch {
                    path: path.clone(),
                    line: line_ix + 1,
                    offset: offset + found.start(),
                    text: line.trim().chars().take(120).collect(),
                });
                if matches.len() >= limit {
                    break;
                }
            }
            offset += line.len();
        }
    }
    matches
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReplacementResult {
    pub result: String,
    pub count: usize,
}

pub fn apply_replacements(
    content: &str,
    query: &str,
    replacement: &str,
    case_sensitive: bool,
) -> ReplacementResult {
    if query.is_empty() {
        return ReplacementResult {
            result: content.to_string(),
            count: 0,
        };
    }
    let pattern = regex::escape(query);
    let Ok(regex) = regex::RegexBuilder::new(&pattern)
        .case_insensitive(!case_sensitive)
        .build()
    else {
        return ReplacementResult {
            result: content.to_string(),
            count: 0,
        };
    };

    let mut result = String::with_capacity(content.len());
    let mut cursor = 0;
    let mut count = 0;
    for matched in regex.find_iter(content) {
        result.push_str(&content[cursor..matched.start()]);
        result.push_str(replacement);
        cursor = matched.end();
        count += 1;
    }
    if count == 0 {
        return ReplacementResult {
            result: content.to_string(),
            count: 0,
        };
    }
    result.push_str(&content[cursor..]);
    ReplacementResult { result, count }
}

pub fn write_file_atomically(path: &Path, contents: impl AsRef<[u8]>) -> std::io::Result<()> {
    // Replace the selected file, preserving a symlink used to open it.
    let target;
    let path = if path.is_symlink() {
        target = path.canonicalize()?;
        &target
    } else {
        path
    };
    let file_name = path
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or("document");
    let parent = path.parent().unwrap_or_else(|| Path::new("."));
    let mut temporary = None;
    for counter in 0..100 {
        let candidate = parent.join(format!(
            ".{file_name}.mdpeek-{}-{counter}.tmp",
            std::process::id()
        ));
        match std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&candidate)
        {
            Ok(mut file) => {
                use std::io::Write as _;
                #[cfg(unix)]
                {
                    use std::os::unix::fs::PermissionsExt as _;
                    let _ = std::fs::set_permissions(
                        &candidate,
                        std::fs::Permissions::from_mode(0o600),
                    );
                }
                let result = file
                    .write_all(contents.as_ref())
                    .and_then(|()| file.sync_all());
                drop(file);
                if let Err(error) = result {
                    let _ = std::fs::remove_file(&candidate);
                    return Err(error);
                }
                if let Ok(metadata) = std::fs::metadata(path) {
                    let _ = std::fs::set_permissions(&candidate, metadata.permissions());
                }
                temporary = Some(candidate);
                break;
            }
            Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(error) => return Err(error),
        }
    }
    let Some(temporary) = temporary else {
        return Err(std::io::Error::new(
            std::io::ErrorKind::AlreadyExists,
            "could not allocate temporary replacement file",
        ));
    };
    match std::fs::rename(&temporary, path) {
        Ok(()) => Ok(()),
        Err(error) => {
            let _ = std::fs::remove_file(&temporary);
            Err(error)
        }
    }
}

#[cfg(test)]
mod replacement_tests {
    use super::{apply_replacements, collect_workspace_tasks};

    #[cfg(unix)]
    #[test]
    fn saving_an_explicitly_opened_symlink_preserves_the_link() {
        let root = tempfile::tempdir().unwrap();
        let path = root.path().join("note.md");
        let link = root.path().join("shortcut.md");
        std::fs::write(&path, "old").unwrap();
        std::os::unix::fs::symlink(&path, &link).unwrap();
        super::write_file_atomically(&link, "new").unwrap();
        assert!(link.is_symlink());
        assert_eq!(std::fs::read_to_string(path).unwrap(), "new");
    }

    #[cfg(unix)]
    #[test]
    fn workspace_skips_symlink_loops_and_files_outside_the_root() {
        use std::os::unix::fs::symlink;
        let root = tempfile::tempdir().unwrap();
        let other = tempfile::tempdir().unwrap();
        let file = root.path().join("note.md");
        let outside = other.path().join("other.md");
        std::fs::write(&file, "inside").unwrap();
        std::fs::write(&outside, "outside").unwrap();
        symlink(root.path(), root.path().join("loop")).unwrap();
        symlink(other.path(), root.path().join("linked")).unwrap();
        symlink(outside, root.path().join("file.md")).unwrap();
        assert_eq!(super::collect_files(root.path(), 100), vec![file]);
        assert_eq!(super::build_file_items(root.path()).len(), 1);
    }

    #[test]
    fn workspace_inboxes_use_open_buffer_text_and_offsets_instead_of_disk() {
        let root = tempfile::tempdir().unwrap();
        let target = root.path().join("plan.md");
        let origin = root.path().join("origin.md");
        std::fs::write(&target, "# Plan").unwrap();
        std::fs::write(&origin, "- [ ] Stale task\n\n[Stale link](plan.md)").unwrap();
        let buffer = "New café introduction\n\n- [ ] Live task\n\n[Live link](plan.md)";
        let open_buffers = [(super::file_identity(&origin), buffer.to_owned())].into();

        let tasks = collect_workspace_tasks(root.path(), &open_buffers, 10);
        assert_eq!(tasks.len(), 1);
        assert_eq!(tasks[0].task.text, "Live task");
        assert_eq!(tasks[0].task.line, 3);
        assert_eq!(&buffer[tasks[0].task.source.clone()], "Live task");

        let backlinks = super::find_backlinks(root.path(), &target, &open_buffers, 10);
        assert_eq!(backlinks.len(), 1);
        assert_eq!(backlinks[0].line, 5);
        assert_eq!(backlinks[0].offset, buffer.find("[Live link]").unwrap());
        assert_eq!(backlinks[0].text, "[Live link](plan.md)");
    }

    #[test]
    fn backlinks_resolve_relative_and_wiki_links_without_confusing_basenames() {
        let root = tempfile::tempdir().unwrap();
        let notes = root.path().join("notes");
        std::fs::create_dir(&notes).unwrap();
        std::fs::create_dir(notes.join("plan")).unwrap();
        let target = root.path().join("plan.md");
        let duplicate = notes.join("plan.md");
        let origin = notes.join("origin.markdown");
        std::fs::write(&target, "# Plan").unwrap();
        std::fs::write(&duplicate, "# Another plan").unwrap();
        let source = "Café [relative](../plan.md?view=1#plan)\n\n[[../plan#plan|Wiki]]\n\n[[plan]]\n\n[workspace fallback](notes/plan.md)\n\n`[[../plan]]`\n\n```md\n[code](../plan.md)\n```\n\n[remote](https://example.com/plan.md)\n\n[broken](../missing.md)\n\n[extension fallback](../plan)";
        std::fs::write(&origin, source).unwrap();
        std::fs::write(notes.join("ignored.txt"), "[text](../plan.md)").unwrap();

        let open_buffers = Default::default();
        let matches = super::find_backlinks(root.path(), &target, &open_buffers, 10);
        assert_eq!(matches.len(), 2);
        assert_eq!(matches[0].path, origin);
        assert_eq!(matches[0].line, 1);
        assert_eq!(matches[0].offset, "Café ".len());
        assert_eq!(matches[0].text, "[relative](../plan.md?view=1#plan)");
        assert_eq!(matches[1].path, origin);
        assert_eq!(matches[1].line, 3);
        assert_eq!(matches[1].offset, source.find("[[../plan#plan").unwrap());
        assert_eq!(
            super::find_backlinks(root.path(), &target, &open_buffers, 1).len(),
            1
        );

        let matches = super::find_backlinks(root.path(), &duplicate, &open_buffers, 10);
        assert_eq!(matches.len(), 1);
        assert_eq!(matches[0].line, 5);
    }

    #[test]
    fn backlinks_are_empty_when_no_file_links_to_the_target() {
        let root = tempfile::tempdir().unwrap();
        let target = root.path().join("plan.md");
        std::fs::write(&target, "[Self](plan.md)").unwrap();
        std::fs::write(
            root.path().join("other.md"),
            "Mentions plan.md without a link",
        )
        .unwrap();
        assert!(super::find_backlinks(root.path(), &target, &Default::default(), 10).is_empty());
    }

    #[test]
    fn workspace_tasks_report_relative_files_and_offsets_in_source_order() {
        let root = tempfile::tempdir().unwrap();
        let notes = root.path().join("notes");
        std::fs::create_dir(&notes).unwrap();
        let source = "- [x] Done\n  - [ ] Check *café*\n\n```md\n- [ ] Fenced example\n```\n\n* [ ] Star\n+ [ ] Plus\n1. [ ] Numbered\n";
        std::fs::write(notes.join("plan.md"), source).unwrap();
        std::fs::write(notes.join("ignored.txt"), "- [ ] Not a Markdown file").unwrap();

        let open_buffers = Default::default();
        let tasks = collect_workspace_tasks(root.path(), &open_buffers, 10);
        let expected = [
            ("Check café", 2, "Check *café*"),
            ("Star", 8, "Star"),
            ("Plus", 9, "Plus"),
            ("Numbered", 10, "Numbered"),
        ];
        assert_eq!(tasks.len(), expected.len());
        for (entry, (text, line, original)) in tasks.iter().zip(expected) {
            assert_eq!(
                entry.relative_path,
                std::path::Path::new("notes").join("plan.md")
            );
            assert_eq!(entry.task.text, text);
            assert_eq!(entry.task.line, line);
            assert_eq!(&source[entry.task.source.clone()], original);
        }
        assert_eq!(
            collect_workspace_tasks(root.path(), &open_buffers, 2).len(),
            2
        );
    }

    #[test]
    fn workspace_tasks_are_empty_without_markdown_files() {
        let root = tempfile::tempdir().unwrap();
        assert!(collect_workspace_tasks(root.path(), &Default::default(), 10).is_empty());
    }

    #[test]
    fn workspace_edits_preserve_utf16_and_report_editor_offsets() {
        let root = tempfile::tempdir().unwrap();
        let file = root.path().join("sample.txt");
        let encoded = |text: &str| {
            text.encode_utf16()
                .flat_map(u16::to_le_bytes)
                .collect::<Vec<_>>()
        };
        std::fs::write(&file, encoded("\u{feff}notes\r\nİ · Café\r\n")).unwrap();
        let matches = super::search_files(root.path(), "café", 10);
        assert_eq!(matches.len(), 1);
        assert_eq!(matches[0].offset, "notes\nİ · ".len());
        let (source, format) = crate::text_file::read_text(&file).unwrap();
        let change = apply_replacements(&source, "café", "茶", false);
        super::write_file_atomically(&file, format.encode(&change.result)).unwrap();
        assert_eq!(
            std::fs::read(file).unwrap(),
            encoded("\u{feff}notes\r\nİ · 茶\r\n")
        );
    }

    #[test]
    fn replaces_plain_text_verbatim() {
        let result = apply_replacements("alpha $0 alpha", "alpha", "$0 & beta", true);
        assert_eq!(result.result, "$0 & beta $0 $0 & beta");
        assert_eq!(result.count, 2);
    }

    #[test]
    fn case_insensitive_replacement_preserves_unicode_boundaries() {
        let result = apply_replacements("Café CAFÉ cafe", "café", "coffee", false);
        assert_eq!(result.result, "coffee coffee cafe");
        assert_eq!(result.count, 2);
    }

    #[test]
    fn overlapping_matches_are_not_double_counted() {
        let result = apply_replacements("aaaa", "aa", "b", true);
        assert_eq!(result.result, "bb");
        assert_eq!(result.count, 2);
    }
}
