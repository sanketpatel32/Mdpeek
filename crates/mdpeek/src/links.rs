use std::{
    collections::HashMap,
    path::{Path, PathBuf},
    sync::OnceLock,
};

use markdown::mdast::Node;

use crate::{
    document::{parse_markdown_root, percent_decode},
    settings::file_identity,
};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BrokenLink {
    pub line: usize,
    pub target: String,
}

pub fn broken_links(source: &str, document_dir: &Path, root: Option<&Path>) -> Vec<BrokenLink> {
    let mut broken = Vec::new();
    let mut in_fence = false;
    for (index, line) in source.lines().enumerate() {
        let trimmed = line.trim_start();
        if trimmed.starts_with("```") || trimmed.starts_with("~~~") {
            in_fence = !in_fence;
            continue;
        }
        if in_fence {
            continue;
        }
        for target in markdown_targets(line)
            .into_iter()
            .chain(wiki_targets(line).map(|(_, target)| target.to_owned()))
        {
            if local_target(&target)
                .is_some_and(|path| resolve_local_path(&path, document_dir, root).is_none())
            {
                broken.push(BrokenLink {
                    line: index + 1,
                    target,
                });
            }
        }
    }
    broken
}

fn markdown_targets(line: &str) -> Vec<String> {
    static RE: OnceLock<regex::Regex> = OnceLock::new();
    let regex = RE.get_or_init(|| {
        regex::Regex::new(r"(?:!)?\[[^\]]*\]\(([^)\s]+)(?:\s+[^)]*)?\)")
            .expect("markdown link regex")
    });
    regex
        .captures_iter(line)
        .map(|captures| {
            captures[1]
                .trim_matches(|ch| ch == '<' || ch == '>')
                .to_string()
        })
        .collect()
}

fn wiki_regex() -> &'static regex::Regex {
    static RE: OnceLock<regex::Regex> = OnceLock::new();
    RE.get_or_init(|| {
        regex::Regex::new(r"\[\[([^\]|\r\n]+)(?:\|([^\]\r\n]+))?\]]").expect("wiki link regex")
    })
}

fn wiki_targets(text: &str) -> impl Iterator<Item = (usize, &str)> {
    wiki_regex()
        .captures_iter(text)
        .filter_map(|captures| Some((captures.get(0)?.start(), captures.get(1)?.as_str().trim())))
}

fn local_target(target: &str) -> Option<PathBuf> {
    let target = target
        .split('#')
        .next()
        .unwrap_or(target)
        .split('?')
        .next()
        .unwrap_or(target);
    if target.is_empty()
        || target.starts_with("http://")
        || target.starts_with("https://")
        || target.starts_with("mailto:")
        || target.starts_with("data:")
        || target.starts_with("file://")
    {
        return None;
    }
    Some(PathBuf::from(percent_decode(target)))
}

fn resolve_local_path(path: &Path, document_dir: &Path, root: Option<&Path>) -> Option<PathBuf> {
    fn existing_path(path: PathBuf) -> Option<PathBuf> {
        if path.exists() {
            return Some(path);
        }
        if path.extension().is_some() {
            return None;
        }
        ["md", "markdown"]
            .into_iter()
            .map(|extension| path.with_extension(extension))
            .find(|candidate| candidate.exists())
    }

    existing_path(document_dir.join(path)).or_else(|| {
        root.filter(|_| !path.is_absolute())
            .and_then(|root| existing_path(root.join(path)))
    })
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum LinkKind {
    Markdown,
    Wiki,
}

pub(crate) fn preview_link_path(
    target: &str,
    document_dir: Option<&Path>,
    kind: LinkKind,
) -> Option<PathBuf> {
    let mut path = local_target(target)?;
    if kind == LinkKind::Wiki && path.extension().is_none() {
        path.set_extension("md");
    }
    Some(if let Some(directory) = document_dir {
        directory.join(path)
    } else {
        path
    })
}

pub(crate) fn backlink_offsets(
    source: &str,
    document_dir: &Path,
    target_identity: &Path,
) -> Vec<usize> {
    let Some(tree) = parse_markdown_root(source) else {
        return Vec::new();
    };
    let mut definitions = HashMap::new();
    for node in &tree.children {
        collect_link_definitions(node, &mut definitions);
    }
    let mut offsets = Vec::new();
    for node in &tree.children {
        visit_links(node, source, &definitions, &mut |target, offset, kind| {
            if preview_link_path(target, Some(document_dir), kind)
                .is_some_and(|path| path.is_file() && file_identity(&path) == target_identity)
            {
                offsets.push(offset);
            }
        });
    }
    offsets
}

pub(crate) fn wiki_links(source: &str) -> Vec<regex::Captures<'_>> {
    let mut result = Vec::new();
    if !source.contains("[[") {
        return result;
    }
    if let Some(tree) = parse_markdown_root(source) {
        let definitions = HashMap::new();
        for node in &tree.children {
            visit_links(node, source, &definitions, &mut |_, offset, kind| {
                if kind == LinkKind::Wiki
                    && let Some(link) = wiki_regex().captures_at(source, offset)
                {
                    result.push(link);
                }
            });
        }
    }
    result
}

fn collect_link_definitions<'a>(node: &'a Node, definitions: &mut HashMap<&'a str, &'a str>) {
    if let Node::Definition(definition) = node {
        definitions
            .entry(definition.identifier.as_str())
            .or_insert(definition.url.as_str());
    } else if let Some(children) = node.children() {
        for child in children {
            collect_link_definitions(child, definitions);
        }
    }
}

fn visit_links(
    node: &Node,
    source: &str,
    definitions: &HashMap<&str, &str>,
    visit: &mut impl FnMut(&str, usize, LinkKind),
) {
    match node {
        Node::Link(link) => {
            if let Some(position) = &link.position {
                visit(&link.url, position.start.offset, LinkKind::Markdown);
            }
        }
        Node::LinkReference(link) => {
            if let Some(position) = &link.position
                && let Some(target) = definitions.get(link.identifier.as_str())
            {
                visit(target, position.start.offset, LinkKind::Markdown);
            }
        }
        Node::Text(text) => {
            if let Some(position) = &text.position
                && let Some(raw) = source.get(position.start.offset..position.end.offset)
            {
                for (offset, target) in wiki_targets(raw) {
                    // The parser can put an escape in the preceding text node.
                    let start = position.start.offset + offset;
                    let escapes = source[..start]
                        .bytes()
                        .rev()
                        .take_while(|&ch| ch == b'\\')
                        .count();
                    if escapes.is_multiple_of(2) {
                        visit(target, start, LinkKind::Wiki);
                    }
                }
            }
        }
        _ => {
            if let Some(children) = node.children() {
                for child in children {
                    visit_links(child, source, definitions, visit);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn backlinks_follow_reference_links_to_the_first_matching_definition() {
        let root = tempfile::tempdir().unwrap();
        let target = root.path().join("plan.md");
        std::fs::write(&target, "# Plan").unwrap();
        let source = "Café [label][Plan Ref]\n\n[plan ref][] and [PLAN REF]\n\n![image][plan ref]\n\n[unresolved][missing]\n\n[PLAN   REF]: plan.md#plan\n[plan ref]: elsewhere.md";
        assert_eq!(
            backlink_offsets(source, root.path(), &file_identity(&target)),
            [
                source.find("[label]").unwrap(),
                source.find("[plan ref][]").unwrap(),
                source.find("[PLAN REF]").unwrap(),
            ]
        );
    }

    #[test]
    fn malformed_hex_escapes_stay_literal() {
        assert_eq!(percent_decode("%+1%zz%2%"), "%+1%zz%2%");
    }

    #[test]
    fn percent_decode_preserves_unescaped_unicode() {
        assert_eq!(percent_decode("caf%C3%A9%20notes.md"), "café notes.md");
        assert_eq!(percent_decode("100%茶.md"), "100%茶.md");
    }

    #[test]
    fn reports_only_missing_links() {
        let temp = std::env::temp_dir().join(format!("mdpeek-links-{}", std::process::id()));
        std::fs::create_dir_all(&temp).unwrap();
        std::fs::write(temp.join("exists.md"), "# Exists").unwrap();
        let broken = broken_links(
            "[ok](exists.md) [missing](gone.md) [[exists]] [[gone]] [web](https://example.com)",
            &temp,
            Some(&temp),
        );
        assert_eq!(broken.len(), 2);
        assert_eq!(broken[0].target, "gone.md");
        assert_eq!(broken[1].target, "gone");
        let _ = std::fs::remove_dir_all(temp);
    }
}
