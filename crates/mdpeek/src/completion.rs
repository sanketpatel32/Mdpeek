use std::rc::Rc;

use gpui_kit::component::input::{CompletionProvider, Rope, RopeExt};
use gpui_kit::{App, Task, Window};
use lsp_types::{
    CompletionContext, CompletionItem, CompletionItemKind, CompletionResponse, CompletionTextEdit,
    CompletionTriggerKind, Position, Range, TextEdit,
};

pub struct MarkdownCompletions;

const SNIPPETS: &[(&str, &str, &str)] = &[
    ("Heading 1", "# Heading", "# "),
    ("Heading 2", "## Heading", "## "),
    ("Heading 3", "### Heading", "### "),
    ("Bold", "**bold text**", "**"),
    ("Italic", "*italic text*", "*"),
    ("Strikethrough", "~~strikethrough~~", "~~"),
    ("Inline code", "`code`", "`"),
    ("Code block", "```\ncode\n```\n", "```"),
    ("Quote", "> Quote", "> "),
    ("Bulleted list", "- Item", "- "),
    ("Numbered list", "1. Item", "1."),
    ("Task", "- [ ] Task", "- ["),
    ("Link", "[link text](https://example.com)", "["),
    ("Image", "![alt text](image.png)", "!"),
    (
        "Table",
        "| Column | Value |\n| --- | --- |\n| Item | Text |\n",
        "|",
    ),
    ("Note callout", "> [!NOTE]\nUseful information.\n", "!note"),
    (
        "Warning callout",
        "> [!WARNING]\nImportant caution.\n",
        "!warning",
    ),
    ("Inline math", "$E = mc^2$", "$"),
    ("Block math", "$$\nE = mc^2\n$$\n", "$$"),
    (
        "Mermaid diagram",
        "```mermaid\nflowchart TD\n  A[Start] --> B[Done]\n```\n",
        "mermaid",
    ),
];

fn slash_allowed(prefix: &str) -> bool {
    let line = prefix.rsplit('\n').next().unwrap_or_default();
    line.len() <= 3
        && line.bytes().all(|b| b == b' ')
        && !crate::markdown_editing::in_fenced_code(prefix, prefix.len())
}

impl MarkdownCompletions {
    pub fn provider() -> Rc<dyn CompletionProvider> {
        Rc::new(Self)
    }

    fn offset_position(text: &Rope, offset: usize) -> Option<Position> {
        (offset <= text.len()).then(|| text.offset_to_position(offset))
    }

    fn completion_item(label: &str, insert: &str, detail: &str, range: Range) -> CompletionItem {
        CompletionItem {
            label: label.to_string(),
            kind: Some(CompletionItemKind::SNIPPET),
            detail: Some(detail.to_string()),
            filter_text: Some(format!("{label} {detail}")),
            text_edit: Some(CompletionTextEdit::Edit(TextEdit {
                range,
                new_text: insert.to_string(),
            })),
            ..Default::default()
        }
    }
}

impl CompletionProvider for MarkdownCompletions {
    fn completions(
        &self,
        text: &Rope,
        offset: usize,
        trigger: CompletionContext,
        _window: &mut Window,
        _cx: &mut App,
    ) -> Task<anyhow::Result<CompletionResponse>> {
        let query = if trigger.trigger_kind == CompletionTriggerKind::TRIGGER_CHARACTER {
            trigger.trigger_character.unwrap_or_default()
        } else {
            let mut start = offset;
            while start > 0 {
                let char_index = text.byte_to_char_idx(start);
                if char_index == 0 {
                    break;
                }
                let ch = text.char(char_index - 1);
                if !(ch.is_alphanumeric()
                    || matches!(
                        ch,
                        '#' | '-' | '!' | '[' | '*' | '_' | '`' | '|' | '$' | '>' | '~'
                    ))
                {
                    break;
                }
                start -= ch.len_utf8();
            }
            text.slice(start..offset).to_string()
        };
        let start = offset.saturating_sub(query.len());
        let slash = query.starts_with('/');
        // Keep ordinary prose free of popups. Explicit completion still searches all snippets.
        if trigger.trigger_kind == CompletionTriggerKind::TRIGGER_CHARACTER
            && !slash
            && query.starts_with(char::is_alphanumeric)
        {
            return Task::ready(Ok(CompletionResponse::Array(vec![])));
        }
        if slash
            && (!query[1..].chars().all(char::is_alphanumeric)
                || !slash_allowed(&text.slice(0..start).to_string()))
        {
            return Task::ready(Ok(CompletionResponse::Array(vec![])));
        }
        let normalized = query
            .strip_prefix('/')
            .unwrap_or(&query)
            .trim()
            .to_lowercase();
        let (Some(start_position), Some(end_position)) = (
            Self::offset_position(text, start),
            Self::offset_position(text, offset),
        ) else {
            return Task::ready(Ok(CompletionResponse::Array(vec![])));
        };
        let range = Range::new(start_position, end_position);
        let items = SNIPPETS
            .iter()
            .filter(|(label, insert, detail)| {
                normalized.is_empty()
                    || label.to_lowercase().contains(&normalized)
                    || insert.to_lowercase().contains(&normalized)
                    || detail.to_lowercase().contains(&normalized)
            })
            .map(|(label, insert, detail)| {
                let mut item = Self::completion_item(label, insert, detail, range);
                if slash {
                    item.filter_text = Some(format!("/{label} {detail}"));
                }
                item
            })
            .collect();
        Task::ready(Ok(CompletionResponse::Array(items)))
    }

    fn is_completion_trigger(&self, _offset: usize, new_text: &str, _cx: &mut App) -> bool {
        new_text.len() == 1
            && (new_text == "/"
                || new_text.as_bytes()[0].is_ascii_alphanumeric()
                || "#-![*_`|$>~".contains(new_text))
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn slash_is_for_block_starts_outside_code() {
        for valid in ["", "  ", "café\n", "~~~\nexample\n~~~\n"] {
            assert!(super::slash_allowed(valid));
        }
        for invalid in ["https:", "folder", "    ", "```rs\n", "~~~\n  "] {
            assert!(!super::slash_allowed(invalid));
        }
    }
}
