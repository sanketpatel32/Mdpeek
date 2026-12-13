//! User templates, kept as plain files in `<config>/templates`.
//!
//! A template is any Markdown or text file in that folder. Making a new
//! document from one fills its placeholders the way Quiet does:
//! `{{date}}`, `{{time}}`, `{{weekday}}`, `{{title}}`, and
//! `{{date:FORMAT}}` / `{{time:FORMAT}}` with `YYYY YY MM DD HH mm ss` codes
//! (`[text]` stays as written). Anything else in braces is left alone.

use std::path::{Path, PathBuf};

use chrono::{DateTime, Local};

use crate::settings::config_dir;

const EXTENSIONS: [&str; 3] = ["md", "markdown", "txt"];

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Template {
    pub path: Option<PathBuf>,
    pub name: String,
    pub source: String,
}

pub fn templates_dir() -> PathBuf {
    config_dir().join("templates")
}

pub fn list_templates() -> Vec<Template> {
    let mut templates = list_templates_in(&templates_dir());
    let custom_names = templates
        .iter()
        .map(|template| template.name.to_lowercase())
        .collect::<Vec<_>>();
    templates.extend(starter_templates().filter(|starter| {
        !custom_names
            .iter()
            .any(|name| name == &starter.name.to_lowercase())
    }));
    templates.sort_by_key(|template| template.name.to_lowercase());
    templates
}

fn starter_templates() -> impl Iterator<Item = Template> {
    [
        (
            "Daily note",
            "# {{date:YYYY-MM-DD}}\n\n## Focus\n- [ ] \n\n## Notes\n\n\n## Tomorrow\n- [ ] \n",
        ),
        (
            "Meeting notes",
            "# {{title}}\n\n**Date:** {{date}}  \n**Time:** {{time}}\n\n## Attendees\n- \n\n## Notes\n\n\n## Actions\n- [ ] \n",
        ),
        (
            "Project plan",
            "# {{title}}\n\n## Goal\n\n\n## Milestones\n- [ ] \n\n## Risks\n\n\n## Next step\n\n",
        ),
    ]
    .into_iter()
    .map(|(name, source)| Template {
        path: None,
        name: name.into(),
        source: source.into(),
    })
}

fn list_templates_in(dir: &Path) -> Vec<Template> {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return Vec::new();
    };
    let mut templates = entries
        .flatten()
        .filter_map(|entry| {
            let path = entry.path();
            if !path.is_file() {
                return None;
            }
            let extension = path.extension()?.to_str()?.to_ascii_lowercase();
            if !EXTENSIONS.contains(&extension.as_str()) {
                return None;
            }
            let name = path.file_stem()?.to_string_lossy().into_owned();
            let source = std::fs::read_to_string(&path).ok()?;
            Some(Template {
                path: Some(path),
                name,
                source,
            })
        })
        .collect::<Vec<_>>();
    templates.sort_by_key(|template| template.name.to_lowercase());
    templates
}

/// Save `content` as template `name`, replacing an existing template with the
/// same name. Returns the template file path.
pub fn save_template(name: &str, content: &str) -> std::io::Result<PathBuf> {
    let dir = templates_dir();
    std::fs::create_dir_all(&dir)?;
    let path = dir.join(template_file_name(name));
    crate::workspace::write_file_atomically(&path, content)?;
    Ok(path)
}

fn template_file_name(name: &str) -> String {
    let trimmed = name.trim();
    let base = trimmed
        .rsplit_once('.')
        .filter(|(_, extension)| EXTENSIONS.contains(&extension.to_ascii_lowercase().as_str()))
        .map(|(base, _)| base)
        .unwrap_or(trimmed);
    let mut clean = String::new();
    for ch in base.chars() {
        if ch.is_control() || matches!(ch, '<' | '>' | ':' | '"' | '/' | '\\' | '|' | '?' | '*') {
            clean.push('-');
        } else {
            clean.push(ch);
        }
    }
    let clean = clean.trim_matches([' ', '.']).trim();
    let clean = if clean.is_empty() { "Template" } else { clean };
    format!("{clean}.md")
}

/// Fill the placeholders in `source`. `title` is what `{{title}}` becomes.
pub fn fill_placeholders(source: &str, title: &str, now: DateTime<Local>) -> String {
    let mut out = String::with_capacity(source.len());
    let mut rest = source;
    while let Some(start) = rest.find("{{") {
        out.push_str(&rest[..start]);
        let after = &rest[start + 2..];
        let Some(end) = after.find("}}") else {
            out.push_str(&rest[start..]);
            return out;
        };
        let inner = &after[..end];
        match value(inner, title, &now) {
            Some(value) => out.push_str(&value),
            None => {
                out.push_str("{{");
                out.push_str(inner);
                out.push_str("}}");
            }
        }
        rest = &after[end + 2..];
    }
    out.push_str(rest);
    out
}

fn value(inner: &str, title: &str, now: &DateTime<Local>) -> Option<String> {
    let inner = inner.trim();
    if inner.contains('{') || inner.contains('\n') || inner.len() > 64 {
        return None;
    }
    let (name, format) = match inner.split_once(':') {
        Some((name, format)) => (name.trim(), Some(format.trim())),
        None => (inner, None),
    };
    match (name.to_ascii_lowercase().as_str(), format) {
        ("date", None) => Some(now.format("%Y-%m-%d").to_string()),
        ("time", None) => Some(now.format("%H:%M").to_string()),
        ("weekday", None) => Some(now.format("%A").to_string()),
        ("title", None) => Some(title.to_string()),
        ("date" | "time", Some(format)) if !format.is_empty() => Some(expand_format(format, now)),
        _ => None,
    }
}

fn expand_format(format: &str, now: &DateTime<Local>) -> String {
    const CODES: [(&str, &str); 7] = [
        ("YYYY", "%Y"),
        ("YY", "%y"),
        ("MM", "%m"),
        ("DD", "%d"),
        ("HH", "%H"),
        ("mm", "%M"),
        ("ss", "%S"),
    ];
    let mut out = String::new();
    let mut rest = format;
    while !rest.is_empty() {
        if let Some(after_open) = rest.strip_prefix('[')
            && let Some(close) = after_open.find(']')
        {
            out.push_str(&after_open[..close]);
            rest = &after_open[close + 1..];
            continue;
        }
        if let Some((code, chrono_code)) = CODES.iter().find(|(code, _)| rest.starts_with(*code)) {
            out.push_str(&now.format(chrono_code).to_string());
            rest = &rest[code.len()..];
            continue;
        }
        let ch = rest.chars().next().expect("non-empty");
        out.push(ch);
        rest = &rest[ch.len_utf8()..];
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::TimeZone as _;

    fn at() -> DateTime<Local> {
        Local.with_ymd_and_hms(2026, 12, 11, 9, 5, 7).unwrap()
    }

    #[test]
    fn fills_known_placeholders_and_leaves_the_rest() {
        let source = "# {{title}}\n{{date}} {{time}} {{weekday}} {{unknown}} {{date}";
        assert_eq!(
            fill_placeholders(source, "Meeting", at()),
            "# Meeting\n2026-12-11 09:05 Friday {{unknown}} {{date}"
        );
    }

    #[test]
    fn formats_dates_with_codes_and_literal_brackets() {
        assert_eq!(
            fill_placeholders("{{date:YYYY/MM/DD}} at {{time:HH.mm.ss}}", "", at()),
            "2026/12/11 at 09.05.07"
        );
        assert_eq!(
            fill_placeholders("{{date:[Week of ]YYYY-MM-DD}}", "", at()),
            "Week of 2026-12-11"
        );
    }

    #[test]
    fn template_names_become_safe_markdown_file_names() {
        assert_eq!(template_file_name("Meeting notes"), "Meeting notes.md");
        assert_eq!(template_file_name("daily.md"), "daily.md");
        assert_eq!(template_file_name(" a/b:c "), "a-b-c.md");
        assert_eq!(template_file_name("..."), "Template.md");
    }

    #[test]
    fn starter_templates_are_ready_to_use() {
        let templates = starter_templates().collect::<Vec<_>>();
        assert_eq!(
            templates
                .iter()
                .map(|template| template.name.as_str())
                .collect::<Vec<_>>(),
            ["Daily note", "Meeting notes", "Project plan"]
        );
        assert!(templates.iter().all(|template| template.path.is_none()));
        assert!(
            templates
                .iter()
                .all(|template| template.source.contains("{{"))
        );
    }

    #[test]
    fn lists_only_text_templates_sorted_by_name() {
        let dir = std::env::temp_dir().join(format!("mdpeek-templates-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("zeta.md"), "z").unwrap();
        std::fs::write(dir.join("Alpha.txt"), "a").unwrap();
        std::fs::write(dir.join("image.png"), "not a template").unwrap();
        let names = list_templates_in(&dir)
            .into_iter()
            .map(|template| template.name)
            .collect::<Vec<_>>();
        assert_eq!(names, ["Alpha", "zeta"]);
        let _ = std::fs::remove_dir_all(dir);
    }
}
