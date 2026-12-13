use std::ops::Range;

use gpui_kit::component::input::{EditorState, Enter};
use gpui_kit::{App, Entity, Window};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum MarkdownEnterEdit {
    Continue {
        insertion: String,
    },
    Exit {
        range: Range<usize>,
        replacement: String,
    },
}

pub fn continue_markdown_list(
    editor: &Entity<EditorState>,
    action: &Enter,
    window: &mut Window,
    cx: &mut App,
) -> bool {
    if action.secondary || action.shift {
        return false;
    }
    editor.update(cx, |editor, cx| {
        if !editor.is_editable()
            || !editor.is_multi_line()
            || editor.completion_menu_state().open
            || editor.code_action_menu_state().open
        {
            return false;
        }
        let selection = editor.selected_range();
        if selection.start != selection.end {
            return false;
        }
        let value = editor.value().to_string();
        match enter_edit(&value, selection.start) {
            Some(MarkdownEnterEdit::Continue { insertion }) => {
                editor.insert(insertion, window, cx);
                true
            }
            Some(MarkdownEnterEdit::Exit { range, replacement }) => {
                editor.set_selected_range(range, cx);
                editor.replace(replacement, window, cx);
                true
            }
            None => false,
        }
    })
}

pub fn enter_edit(text: &str, cursor: usize) -> Option<MarkdownEnterEdit> {
    if cursor > text.len() || !text.is_char_boundary(cursor) {
        return None;
    }
    let (line_start, line_end) = line_bounds(text, cursor);
    if in_fenced_code(text, line_start) {
        return None;
    }
    let raw_line = &text[line_start..line_end];
    let line = raw_line.strip_suffix('\r').unwrap_or(raw_line);
    let parsed = parse_line(line)?;
    if cursor - line_start < parsed.prefix_end {
        return None;
    }
    if line[parsed.prefix_end..].trim().is_empty() {
        let mut replacement = parsed.exit_replacement;
        if raw_line.ends_with('\r') {
            replacement.push('\r');
        }
        Some(MarkdownEnterEdit::Exit {
            range: line_start..line_end,
            replacement,
        })
    } else {
        Some(MarkdownEnterEdit::Continue {
            insertion: format!("\n{}", parsed.continuation),
        })
    }
}

fn line_bounds(text: &str, cursor: usize) -> (usize, usize) {
    let start = text[..cursor].rfind('\n').map_or(0, |index| index + 1);
    let end = text[cursor..]
        .find('\n')
        .map_or(text.len(), |index| cursor + index);
    (start, end)
}

struct ParsedLine {
    prefix_end: usize,
    continuation: String,
    exit_replacement: String,
}

fn parse_line(line: &str) -> Option<ParsedLine> {
    let indent_len = line.len() - line.trim_start_matches([' ', '\t']).len();
    let indent = &line[..indent_len];
    let mut pos = indent_len;
    let mut container = indent.to_string();
    let mut quote_starts = Vec::new();

    while line[pos..].starts_with('>') {
        quote_starts.push(container.len());
        container.push('>');
        pos += 1;
        if line[pos..].starts_with(' ') || line[pos..].starts_with('\t') {
            let whitespace = line[pos..].chars().next()?;
            container.push(whitespace);
            pos += whitespace.len_utf8();
        }
    }

    let rest = &line[pos..];
    if let Some((marker_len, marker)) = parse_list_marker(rest) {
        let prefix_end = pos + marker_len;
        let continuation = format!("{container}{marker}");
        let quote_part = &container[indent.len()..];
        let exit_replacement = if quote_starts.is_empty() {
            outdented(indent).to_string()
        } else {
            format!("{}{quote_part}", outdented(indent))
        };
        return Some(ParsedLine {
            prefix_end,
            continuation,
            exit_replacement,
        });
    }

    if quote_starts.is_empty() {
        return None;
    }
    let exit_replacement = match quote_starts.last() {
        Some(&start) if quote_starts.len() > 1 => container[..start].to_string(),
        _ => String::new(),
    };
    Some(ParsedLine {
        prefix_end: pos,
        continuation: container,
        exit_replacement,
    })
}

fn parse_list_marker(rest: &str) -> Option<(usize, String)> {
    let bytes = rest.as_bytes();
    if bytes.len() >= 2
        && matches!(bytes[0], b'-' | b'+' | b'*')
        && matches!(bytes[1], b' ' | b'\t')
    {
        let mut len = 2;
        let mut continuation = format!("{} ", bytes[0] as char);
        if let Some(task_len) = task_marker_len(&rest[len..]) {
            len += task_len;
            continuation.push_str("[ ] ");
        }
        return Some((len, continuation));
    }

    let mut digits = 0;
    while digits < bytes.len() && bytes[digits].is_ascii_digit() {
        digits += 1;
    }
    if digits == 0
        || digits > 9
        || digits + 2 > bytes.len()
        || !matches!(bytes[digits], b'.' | b')')
        || !matches!(bytes[digits + 1], b' ' | b'\t')
    {
        return None;
    }
    let number = rest[..digits].parse::<u64>().ok()?.checked_add(1)?;
    let delimiter = bytes[digits] as char;
    let mut len = digits + 2;
    let mut continuation = format!("{number}{delimiter} ");
    if let Some(task_len) = task_marker_len(&rest[len..]) {
        len += task_len;
        continuation.push_str("[ ] ");
    }
    Some((len, continuation))
}

fn task_marker_len(rest: &str) -> Option<usize> {
    let bytes = rest.as_bytes();
    (bytes.len() >= 4
        && bytes[0] == b'['
        && matches!(bytes[1], b' ' | b'x' | b'X')
        && bytes[2] == b']'
        && matches!(bytes[3], b' ' | b'\t'))
    .then_some(4)
}

fn outdented(indent: &str) -> &str {
    if let Some(stripped) = indent.strip_suffix('\t') {
        return stripped;
    }
    let spaces = indent
        .bytes()
        .rev()
        .take_while(|byte| *byte == b' ')
        .count();
    &indent[..indent.len() - spaces.min(2)]
}

pub(crate) fn in_fenced_code(text: &str, end: usize) -> bool {
    let mut fence: Option<(u8, usize)> = None;
    for raw_line in text[..end].split('\n') {
        let line = raw_line.strip_suffix('\r').unwrap_or(raw_line);
        let indent = line.bytes().take_while(|byte| *byte == b' ').count();
        if indent > 3 {
            continue;
        }
        let bytes = line.as_bytes();
        if indent >= bytes.len() || !matches!(bytes[indent], b'`' | b'~') {
            continue;
        }
        let marker = bytes[indent];
        let count = bytes[indent..]
            .iter()
            .take_while(|byte| **byte == marker)
            .count();
        if count < 3 {
            continue;
        }
        match fence {
            None => fence = Some((marker, count)),
            Some((open_marker, open_count))
                if open_marker == marker
                    && count >= open_count
                    && line[indent + count..].trim().is_empty() =>
            {
                fence = None;
            }
            _ => {}
        }
    }
    fence.is_some()
}

#[cfg(test)]
mod tests {
    use super::{MarkdownEnterEdit, enter_edit};

    fn continuation(text: &str) -> String {
        let cursor = text.len();
        match enter_edit(text, cursor) {
            Some(MarkdownEnterEdit::Continue { insertion }) => insertion,
            other => panic!("expected continuation for {text:?}, got {other:?}"),
        }
    }

    fn exit(text: &str) -> (std::ops::Range<usize>, String) {
        let cursor = text.len();
        match enter_edit(text, cursor) {
            Some(MarkdownEnterEdit::Exit { range, replacement }) => (range, replacement),
            other => panic!("expected list exit for {text:?}, got {other:?}"),
        }
    }

    #[test]
    fn continues_unordered_ordered_and_task_lists() {
        assert_eq!(continuation("- alpha"), "\n- ");
        assert_eq!(continuation("+ alpha"), "\n+ ");
        assert_eq!(continuation("12) alpha"), "\n13) ");
        assert_eq!(continuation("- [x] done"), "\n- [ ] ");
        assert_eq!(continuation("  1. [ ] nested"), "\n  2. [ ] ");
    }

    #[test]
    fn continues_lists_inside_blockquotes() {
        assert_eq!(continuation("> - alpha"), "\n> - ");
        assert_eq!(continuation("> > 4. alpha"), "\n> > 5. ");
    }

    #[test]
    fn empty_list_item_exits_one_indentation_level() {
        assert_eq!(exit("- "), (0..2, String::new()));
        assert_eq!(exit("  - "), (0..4, String::new()));
        assert_eq!(exit("    - "), (0..6, "  ".to_string()));
        assert_eq!(exit("> - [ ] "), (0..8, "> ".to_string()));
        assert_eq!(exit("- \r"), (0..3, "\r".to_string()));
    }

    #[test]
    fn continues_and_exits_plain_blockquotes() {
        assert_eq!(continuation("> note"), "\n> ");
        assert_eq!(exit("> "), (0..2, String::new()));
        assert_eq!(exit("> > "), (0..4, "> ".to_string()));
    }

    #[test]
    fn ignores_markers_inside_fenced_code() {
        let text = "```\n- not a list";
        assert_eq!(enter_edit(text, text.len()), None);
        let text = "~~~rust\n1. not a list";
        assert_eq!(enter_edit(text, text.len()), None);
        let text = "```\n```not-a-close\n- still code";
        assert_eq!(enter_edit(text, text.len()), None);
        let text = "```\n- code\n```\n- item";
        assert_eq!(continuation(text), "\n- ");
    }

    #[test]
    fn ignores_carets_before_the_marker_end() {
        let text = "- alpha";
        assert_eq!(enter_edit(text, 1), None);
    }
}
