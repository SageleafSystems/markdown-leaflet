// SPDX-License-Identifier: GPL-3.0-or-later
//! A hand-written parser for the [x]it! plain-text task format (Specification v1.1,
//! <https://github.com/jotaen/xit/blob/main/Specification.md>), producing a `ParsedDocument`
//! for the host to render. No crate dependency beyond `chrono` (already used elsewhere in the
//! app) is needed; the format is small and line-oriented enough for a direct scanner, matching
//! the spec's own normative structure section by section.
//!
//! Anything the spec leaves unspecified (how to handle a malformed checkbox, an invalid date, a
//! line that is neither a valid item nor a valid title) is preserved verbatim as `Invalid`-styled
//! text plus a `Diagnostic`, per task #69 §3 ("Preserve and display unrecognized or invalid
//! text... avoid silently interpreting invalid syntax as valid task structures").

use crate::plugin::document::{
    Diagnostic, ParsedDocument, PluginElement, SemanticStyle, Severity, StatusKind,
};
use std::ops::Range;

pub fn parse(source: &str) -> ParsedDocument {
    let mut doc = ParsedDocument::default();
    let lines = split_lines(source);
    let mut index = 0;
    let mut first_block = true;
    while index < lines.len() {
        if is_blank(lines[index].1) {
            index += 1;
            continue;
        }
        let start = index;
        while index < lines.len() && !is_blank(lines[index].1) {
            index += 1;
        }
        let block = &lines[start..index];
        if !first_block {
            doc.elements.push(PluginElement::LineBreak);
        }
        first_block = false;
        parse_block(block, &mut doc);
    }
    doc
}

type Line<'a> = (Range<usize>, &'a str);

/// Splits `source` into lines with their byte range in `source` (the line's own text, not
/// including its line terminator), accepting both `\n` and `\r\n` per the spec.
fn split_lines(source: &str) -> Vec<Line<'_>> {
    let mut lines = Vec::new();
    let mut offset = 0;
    for raw in source.split('\n') {
        let trimmed = raw.strip_suffix('\r').unwrap_or(raw);
        lines.push((offset..offset + trimmed.len(), trimmed));
        offset += raw.len() + 1;
    }
    lines
}

/// A blank line per the spec: empty, or made up only of Unicode space-separator characters.
/// `char::is_whitespace` is a close superset of that category and good enough here — the one
/// difference is characters like U+00A0 NBSP, which `is_whitespace` also treats as blank and the
/// spec's Zs category agrees on anyway.
fn is_blank(line: &str) -> bool {
    line.chars().all(char::is_whitespace)
}

fn parse_block(block: &[Line<'_>], doc: &mut ParsedDocument) {
    let first = &block[0];
    let has_heading = checkbox(first.1).is_none() && !first.1.starts_with(char::is_whitespace);
    let items: &[Line<'_>] = if has_heading {
        doc.elements.push(PluginElement::GroupHeading {
            text: first.1.to_string(),
            range: first.0.clone(),
        });
        doc.elements.push(PluginElement::LineBreak);
        &block[1..]
    } else {
        block
    };
    let mut i = 0;
    while i < items.len() {
        let (range, text) = &items[i];
        if i > 0 {
            doc.elements.push(PluginElement::LineBreak);
        }
        match checkbox(text) {
            Some((status, rest_offset)) => {
                parse_item(range, text, status, rest_offset, doc);
                i += 1;
                // Continuation lines: each indented by exactly four spaces (task #69 §3
                // "multiline task descriptions and their prescribed indentation").
                while i < items.len() {
                    let (cont_range, cont_text) = &items[i];
                    let Some(body) = cont_text.strip_prefix("    ") else {
                        break;
                    };
                    doc.elements.push(PluginElement::LineBreak);
                    let body_start = cont_range.start + (cont_text.len() - body.len());
                    scan_description(body, body_start, doc);
                    i += 1;
                }
            }
            None => {
                doc.elements.push(PluginElement::Run {
                    text: (*text).to_string(),
                    style: SemanticStyle::Invalid,
                    range: range.clone(),
                });
                doc.diagnostics.push(Diagnostic {
                    range: range.clone(),
                    message: "not a recognized [x]it! item".to_string(),
                    severity: Severity::Warning,
                });
                i += 1;
            }
        }
    }
}

/// Recognizes a checkbox at the start of `line`: `[` + one status character + `]`, per spec
/// exactly three characters wide. Returns the status and the byte offset (within `line`) the
/// item's priority/description starts at — `line.len()` when the checkbox is the whole line.
fn checkbox(line: &str) -> Option<(StatusKind, usize)> {
    let bytes = line.as_bytes();
    if bytes.len() < 3 || bytes[0] != b'[' || bytes[2] != b']' {
        return None;
    }
    let status = status_of_char(bytes[1] as char)?;
    if bytes.len() == 3 {
        return Some((status, 3));
    }
    // Checkbox, priority and description are separated by exactly one space (extra spaces are
    // allowed beyond that mandatory one).
    if bytes[3] != b' ' {
        return None;
    }
    Some((status, 3))
}

/// The one checkbox character each status is spelled with — the single source both parsing
/// (`checkbox`) and editing (`cycle_status`/`set_status`) read from, so the two can never drift.
fn status_char(status: StatusKind) -> char {
    match status {
        StatusKind::Open => ' ',
        StatusKind::Checked => 'x',
        StatusKind::Ongoing => '@',
        StatusKind::Obsolete => '~',
        StatusKind::InQuestion => '?',
    }
}

fn status_of_char(c: char) -> Option<StatusKind> {
    match c {
        ' ' => Some(StatusKind::Open),
        'x' => Some(StatusKind::Checked),
        '@' => Some(StatusKind::Ongoing),
        '~' => Some(StatusKind::Obsolete),
        '?' => Some(StatusKind::InQuestion),
        _ => None,
    }
}

/// The order a click cycles through: every status reachable, Open last so cycling never gets
/// stuck away from where a new task usually starts.
pub(super) fn next_status(status: StatusKind) -> StatusKind {
    match status {
        StatusKind::Open => StatusKind::Ongoing,
        StatusKind::Ongoing => StatusKind::Checked,
        StatusKind::Checked => StatusKind::Obsolete,
        StatusKind::Obsolete => StatusKind::InQuestion,
        StatusKind::InQuestion => StatusKind::Open,
    }
}

/// Replaces the status character inside a `[c]` checkbox range with `status`'s character,
/// returning the range to replace in `source` (always `range` itself) and its replacement text.
/// `None` if `range` is not a well-formed checkbox in `source` (e.g. stale after an edit the
/// caller raced).
fn with_status(
    source: &str,
    range: Range<usize>,
    status: StatusKind,
) -> Option<(Range<usize>, String)> {
    let text = source.get(range.clone())?;
    let bytes = text.as_bytes();
    if bytes.len() != 3 || bytes[0] != b'[' || bytes[2] != b']' {
        return None;
    }
    Some((range, format!("[{}]", status_char(status))))
}

pub(super) fn cycle_status(source: &str, range: Range<usize>) -> Option<(Range<usize>, String)> {
    let current = status_of_char(*source.get(range.clone())?.as_bytes().get(1)? as char)?;
    with_status(source, range, next_status(current))
}

pub(super) fn set_status(
    source: &str,
    range: Range<usize>,
    status: StatusKind,
) -> Option<(Range<usize>, String)> {
    with_status(source, range, status)
}

fn parse_item(
    range: &Range<usize>,
    text: &str,
    status: StatusKind,
    rest_offset: usize,
    doc: &mut ParsedDocument,
) {
    let checkbox_end = range.start + rest_offset.min(text.len());
    doc.elements.push(PluginElement::Run {
        text: text[..rest_offset.min(text.len())].to_string(),
        style: SemanticStyle::Status(status),
        range: range.start..checkbox_end,
    });
    if rest_offset >= text.len() {
        return;
    }
    // Position right after the checkbox's own mandatory separating space.
    let mut pos = checkbox_end;
    pos += skip_spaces(&text[pos - range.start..]);

    let after_pos = &text[pos - range.start..];
    let priority_token = take_token(after_pos);
    let priority_level = priority_token.and_then(parse_priority);
    if let (Some(token), Some(level)) = (priority_token, priority_level) {
        let priority_range = pos..pos + token.len();
        doc.elements.push(PluginElement::Run {
            text: token.to_string(),
            style: SemanticStyle::Priority(level),
            range: priority_range.clone(),
        });
        pos = priority_range.end;
        pos += skip_spaces(&text[pos - range.start..]);
    }

    let desc = &text[pos - range.start..];
    scan_description(desc, pos, doc);
}

/// How many leading ASCII space characters `s` starts with.
fn skip_spaces(s: &str) -> usize {
    s.len() - s.trim_start_matches(' ').len()
}

fn take_token(s: &str) -> Option<&str> {
    let end = s.find(' ').unwrap_or(s.len());
    if end == 0 { None } else { Some(&s[..end]) }
}

/// Validates a priority token: only `.` and `!`, at least one `!`, and any `.` padding only
/// before or only after the run of `!` — never between `!`s, never on both sides (spec §2).
fn parse_priority(token: &str) -> Option<u8> {
    if token.is_empty() || !token.chars().all(|c| c == '.' || c == '!') {
        return None;
    }
    let bangs = token.chars().filter(|&c| c == '!').count();
    if bangs == 0 {
        return None;
    }
    let first = token.find('!')?;
    let last = token.rfind('!')?;
    if token[first..=last].contains('.') {
        return None; // a dot between bangs
    }
    if token[..first].contains('.') && token[last + 1..].contains('.') {
        return None; // dots on both sides of the bang run
    }
    Some(bangs.min(u8::MAX as usize) as u8)
}

/// Scans a task or continuation line's description text for tags and a due date, emitting
/// `Body`/`TagName`/`TagValue`/`DueDate`/`Muted` runs for recognized spans and leaving everything
/// else as plain `Body` text — never dropped, never recolored as invalid (an unrecognized `#` or
/// `->` here is just punctuation, not a parse error).
fn scan_description(desc: &str, abs_start: usize, doc: &mut ParsedDocument) {
    if desc.is_empty() {
        return;
    }
    let mut plain_start = 0;
    let mut i = 0;
    let push_plain = |doc: &mut ParsedDocument, from: usize, to: usize| {
        if to > from {
            doc.elements.push(PluginElement::Run {
                text: desc[from..to].to_string(),
                style: SemanticStyle::Body,
                range: abs_start + from..abs_start + to,
            });
        }
    };
    while i < desc.len() {
        let rest = &desc[i..];
        if rest.starts_with('#') {
            if let Some(tag) = parse_tag(rest) {
                push_plain(doc, plain_start, i);
                doc.elements.push(PluginElement::Run {
                    text: rest[tag.name.clone()].to_string(),
                    style: SemanticStyle::TagName,
                    range: abs_start + i + tag.name.start..abs_start + i + tag.name.end,
                });
                if let Some(value) = &tag.value {
                    doc.elements.push(PluginElement::Run {
                        text: rest[value.clone()].to_string(),
                        style: SemanticStyle::TagValue,
                        range: abs_start + i + value.start..abs_start + i + value.end,
                    });
                }
                i += tag.total_len;
                plain_start = i;
                continue;
            }
        } else if let Some(after_arrow) = rest.strip_prefix("-> ")
            && let Some(date_len) = parse_due_date(after_arrow)
        {
            push_plain(doc, plain_start, i);
            doc.elements.push(PluginElement::Run {
                text: "-> ".to_string(),
                style: SemanticStyle::Muted,
                range: abs_start + i..abs_start + i + 3,
            });
            doc.elements.push(PluginElement::Run {
                text: after_arrow[..date_len].to_string(),
                style: SemanticStyle::DueDate,
                range: abs_start + i + 3..abs_start + i + 3 + date_len,
            });
            i += 3 + date_len;
            plain_start = i;
            continue;
        }
        i += rest.chars().next().map_or(1, char::len_utf8);
    }
    push_plain(doc, plain_start, desc.len());
}

struct ParsedTag {
    total_len: usize,
    name: Range<usize>,
    value: Option<Range<usize>>,
}

/// Parses one `#tag`/`#tag=value`/`#tag="quoted value"` token starting at byte 0 of `s` (which
/// starts with `#`). Name characters are Unicode letters, ASCII digits, `_` or `-` (spec §3's
/// glossary: "Letter" = Unicode category L, "Digit" = ASCII 0-9 only).
fn parse_tag(s: &str) -> Option<ParsedTag> {
    let mut chars = s.char_indices().skip(1); // skip '#'
    let mut name_end = 1;
    for (byte_index, ch) in chars.by_ref() {
        if is_tag_char(ch) {
            name_end = byte_index + ch.len_utf8();
        } else {
            break;
        }
    }
    if name_end <= 1 {
        return None; // "#" with no name is not a tag.
    }
    let name = 0..name_end;
    if s.as_bytes().get(name_end) != Some(&b'=') {
        return Some(ParsedTag {
            total_len: name_end,
            name,
            value: None,
        });
    }
    let after_equals = name_end + 1;
    match s.as_bytes().get(after_equals) {
        Some(b'"') | Some(b'\'') => {
            let quote = s.as_bytes()[after_equals];
            let body_start = after_equals + 1;
            match s[body_start..].find(|c: char| c as u32 == quote as u32) {
                Some(len) if !s[body_start..body_start + len].contains('\n') => {
                    let value_end = body_start + len;
                    let value = if len == 0 {
                        None
                    } else {
                        Some(body_start..value_end)
                    };
                    Some(ParsedTag {
                        total_len: value_end + 1,
                        name,
                        value,
                    })
                }
                // No matching closing quote on the same line: the value is absent, not invalid
                // (spec §3) — the tag is just its name.
                _ => Some(ParsedTag {
                    total_len: name_end,
                    name,
                    value: None,
                }),
            }
        }
        _ => {
            let value_start = after_equals;
            let mut value_end = value_start;
            for ch in s[value_start..].chars() {
                if is_tag_char(ch) {
                    value_end += ch.len_utf8();
                } else {
                    break;
                }
            }
            let value = if value_end > value_start {
                Some(value_start..value_end)
            } else {
                None
            };
            Some(ParsedTag {
                total_len: value_end,
                name,
                value,
            })
        }
    }
}

fn is_tag_char(c: char) -> bool {
    c.is_alphabetic() || c.is_ascii_digit() || c == '_' || c == '-'
}

/// Parses a due-date token right after `"-> "`, returning its byte length if it matches one of
/// the spec's five patterns and names a date that exists in the Gregorian calendar.
fn parse_due_date(s: &str) -> Option<usize> {
    let sep = s
        .as_bytes()
        .get(4)
        .copied()
        .filter(|&b| b == b'-' || b == b'/');
    // Calendar day: yyyy-mm-dd / yyyy/mm/dd (tried first: the longest pattern).
    if let Some(sep) = sep
        && let Some((y, m, d, len)) = try_ymd(s, sep as char)
        && chrono::NaiveDate::from_ymd_opt(y, m, d).is_some()
    {
        return Some(len);
    }
    // ISO week: yyyy-Www / yyyy/Www.
    if digits(s, 0) == Some(4)
        && let Some(sep) = s
            .as_bytes()
            .get(4)
            .copied()
            .filter(|&b| b == b'-' || b == b'/')
        && s.as_bytes().get(5) == Some(&b'W')
        && digits(s, 6) == Some(2)
        && !boundary_continues(s, 8)
    {
        let y: i32 = s[0..4].parse().ok()?;
        let w: u32 = s[6..8].parse().ok()?;
        let _ = sep;
        if (1..=53).contains(&w)
            && chrono::NaiveDate::from_isoywd_opt(y, w, chrono::Weekday::Mon).is_some()
        {
            return Some(8);
        }
        return None;
    }
    // Quarter: yyyy-Qq / yyyy/Qq.
    if digits(s, 0) == Some(4)
        && s.as_bytes().get(4).is_some_and(|&b| b == b'-' || b == b'/')
        && s.as_bytes().get(5) == Some(&b'Q')
        && digits(s, 6) == Some(1)
        && !boundary_continues(s, 7)
    {
        let q: u32 = s[6..7].parse().ok()?;
        if (1..=4).contains(&q) {
            return Some(7);
        }
        return None;
    }
    // Month: yyyy-mm / yyyy/mm.
    if let Some(sep) = s
        .as_bytes()
        .get(4)
        .copied()
        .filter(|&b| b == b'-' || b == b'/')
        && digits(s, 0) == Some(4)
        && digits(s, 5) == Some(2)
        && !boundary_continues(s, 7)
    {
        let y: i32 = s[0..4].parse().ok()?;
        let m: u32 = s[5..7].parse().ok()?;
        let _ = sep;
        if chrono::NaiveDate::from_ymd_opt(y, m, 1).is_some() {
            return Some(7);
        }
        return None;
    }
    // Year alone: yyyy, not immediately continuing into a longer pattern (those are tried above
    // and already return when they match).
    if digits(s, 0) == Some(4) && !s.as_bytes().get(4).is_some_and(|&b| b == b'-' || b == b'/') {
        let y: i32 = s[0..4].parse().ok()?;
        if (1..=9999).contains(&y) {
            return Some(4);
        }
    }
    None
}

fn try_ymd(s: &str, sep: char) -> Option<(i32, u32, u32, usize)> {
    if digits(s, 0) != Some(4) {
        return None;
    }
    if s.as_bytes().get(4) != Some(&(sep as u8)) {
        return None;
    }
    if digits(s, 5) != Some(2) {
        return None;
    }
    if s.as_bytes().get(7) != Some(&(sep as u8)) {
        return None;
    }
    if digits(s, 8) != Some(2) {
        return None;
    }
    let y: i32 = s[0..4].parse().ok()?;
    let m: u32 = s[5..7].parse().ok()?;
    let d: u32 = s[8..10].parse().ok()?;
    Some((y, m, d, 10))
}

/// Whether `s[at..]` continues with another digit, `-` or `/` — used to avoid downgrading a
/// structurally-longer-but-invalid date (e.g. an invalid calendar day `2022-02-30`) into a
/// shorter pattern it happens to share a prefix with (that `2022-02` reads as a valid month).
fn boundary_continues(s: &str, at: usize) -> bool {
    s.as_bytes()
        .get(at)
        .is_some_and(|&b| b == b'-' || b == b'/' || b.is_ascii_digit())
}

/// How many consecutive ASCII digits `s` has starting at byte `at`, or `None` if `at` is out of
/// range — used to pick apart fixed-width date fields without a regex dependency.
fn digits(s: &str, at: usize) -> Option<usize> {
    let bytes = s.as_bytes().get(at..)?;
    Some(bytes.iter().take_while(|b| b.is_ascii_digit()).count())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn status_range(source: &str) -> Range<usize> {
        let doc = parse(source);
        doc.elements
            .iter()
            .find_map(|e| match e {
                PluginElement::Run {
                    style: SemanticStyle::Status(_),
                    range,
                    ..
                } => Some(range.clone()),
                _ => None,
            })
            .expect("a status run")
    }

    #[test]
    fn cycling_goes_through_every_status_and_back_to_open() {
        let source = "[ ] a\n";
        let mut current = source.to_string();
        let expected = ["@", "x", "~", "?", " "];
        for want in expected {
            let range = status_range(&current);
            let (edit_range, replacement) = cycle_status(&current, range).unwrap();
            current.replace_range(edit_range, &replacement);
            assert_eq!(&current[1..2], want);
        }
        assert_eq!(current, source, "a full cycle returns to the start");
    }

    #[test]
    fn set_status_writes_the_requested_status_directly() {
        let source = "[ ] a\n";
        let range = status_range(source);
        let (edit_range, replacement) = set_status(source, range, StatusKind::Obsolete).unwrap();
        let mut edited = source.to_string();
        edited.replace_range(edit_range, &replacement);
        assert_eq!(edited, "[~] a\n");
    }

    #[test]
    fn a_stale_range_is_refused_rather_than_corrupting_the_source() {
        // A range that no longer points at a checkbox (e.g. the document changed underneath).
        assert!(cycle_status("not a checkbox", 0..3).is_none());
        assert!(set_status("not a checkbox", 0..3, StatusKind::Open).is_none());
    }

    fn runs(doc: &ParsedDocument) -> Vec<(&str, SemanticStyle)> {
        doc.elements
            .iter()
            .filter_map(|e| match e {
                PluginElement::Run { text, style, .. } => Some((text.as_str(), *style)),
                _ => None,
            })
            .collect()
    }

    #[test]
    fn all_five_statuses_are_recognized() {
        let doc = parse("[ ] a\n[@] b\n[x] c\n[~] d\n[?] e\n");
        let statuses: Vec<_> = runs(&doc)
            .into_iter()
            .filter_map(|(_, s)| match s {
                SemanticStyle::Status(k) => Some(k),
                _ => None,
            })
            .collect();
        assert_eq!(
            statuses,
            vec![
                StatusKind::Open,
                StatusKind::Ongoing,
                StatusKind::Checked,
                StatusKind::Obsolete,
                StatusKind::InQuestion,
            ]
        );
        assert!(doc.diagnostics.is_empty());
    }

    #[test]
    fn priority_levels_and_dot_padding_both_sides() {
        let doc = parse("[ ] ! a\n[ ] !! b\n[ ] ..! c\n[ ] !!. d\n");
        let priorities: Vec<_> = runs(&doc)
            .into_iter()
            .filter_map(|(text, s)| match s {
                SemanticStyle::Priority(level) => Some((text, level)),
                _ => None,
            })
            .collect();
        assert_eq!(
            priorities,
            vec![("!", 1), ("!!", 2), ("..!", 1), ("!!.", 2)]
        );
    }

    #[test]
    fn dots_on_both_sides_or_between_bangs_are_not_a_priority() {
        let doc = parse("[ ] .!. a\n[ ] !.! b\n");
        assert!(
            runs(&doc)
                .iter()
                .all(|(_, s)| !matches!(s, SemanticStyle::Priority(_))),
            "neither line has a valid priority token"
        );
    }

    #[test]
    fn tags_with_and_without_values_are_recognized() {
        let doc = parse("[ ] a #work #context=home\n");
        let tags: Vec<_> = runs(&doc)
            .into_iter()
            .filter(|(_, s)| matches!(s, SemanticStyle::TagName | SemanticStyle::TagValue))
            .collect();
        assert_eq!(
            tags,
            vec![
                ("#work", SemanticStyle::TagName),
                ("#context", SemanticStyle::TagName),
                ("home", SemanticStyle::TagValue),
            ]
        );
    }

    #[test]
    fn a_quoted_tag_value_may_contain_spaces() {
        let doc = parse("[ ] a #can=\"be quoted\" tail\n");
        let value = runs(&doc)
            .into_iter()
            .find(|(_, s)| *s == SemanticStyle::TagValue)
            .map(|(t, _)| t);
        assert_eq!(value, Some("be quoted"));
        let body: String = doc
            .elements
            .iter()
            .filter_map(|e| match e {
                PluginElement::Run {
                    text,
                    style: SemanticStyle::Body,
                    ..
                } => Some(text.clone()),
                _ => None,
            })
            .collect();
        assert!(body.ends_with(" tail"));
    }

    #[test]
    fn an_unterminated_quoted_value_is_absent_not_invalid() {
        let doc = parse("[ ] a #tag=\"unterminated\n");
        assert!(doc.diagnostics.is_empty());
        assert!(
            runs(&doc)
                .iter()
                .any(|(t, s)| *t == "#tag" && *s == SemanticStyle::TagName)
        );
        assert!(
            !runs(&doc)
                .iter()
                .any(|(_, s)| *s == SemanticStyle::TagValue)
        );
    }

    #[test]
    fn due_dates_support_day_month_quarter_and_year() {
        let doc = parse(
            "[ ] a -> 2022-03-31\n[ ] b -> 2022-03\n[ ] c -> 2022-Q2\n[ ] d -> 2022\n[ ] e -> 2022-W05\n",
        );
        let dates: Vec<_> = runs(&doc)
            .into_iter()
            .filter_map(|(t, s)| matches!(s, SemanticStyle::DueDate).then_some(t))
            .collect();
        assert_eq!(
            dates,
            vec!["2022-03-31", "2022-03", "2022-Q2", "2022", "2022-W05"]
        );
    }

    #[test]
    fn an_invalid_date_is_not_recognized_as_a_due_date() {
        let doc = parse("[ ] a -> 2022-13-01\n[ ] b -> 2022-02-30\n");
        assert!(
            runs(&doc)
                .iter()
                .all(|(_, s)| !matches!(s, SemanticStyle::DueDate))
        );
    }

    #[test]
    fn groups_separated_by_blank_lines_get_a_heading() {
        let doc = parse("My TODO list\n[ ] Item 1\n[ ] Item 2\n\n[ ] Ungrouped\n");
        let headings: Vec<_> = doc
            .elements
            .iter()
            .filter_map(|e| match e {
                PluginElement::GroupHeading { text, .. } => Some(text.as_str()),
                _ => None,
            })
            .collect();
        assert_eq!(headings, vec!["My TODO list"]);
    }

    #[test]
    fn a_multiline_description_keeps_its_continuation_text() {
        let doc = parse("[ ] This description continues ...\n    ... on the next line\n");
        let body: Vec<_> = runs(&doc)
            .into_iter()
            .filter(|(_, s)| *s == SemanticStyle::Body)
            .map(|(t, _)| t)
            .collect();
        assert_eq!(
            body,
            vec!["This description continues ...", "... on the next line"]
        );
    }

    #[test]
    fn a_line_that_is_not_a_valid_item_is_preserved_and_flagged() {
        let doc = parse("[ ] a\n[zz] not a checkbox\n");
        assert_eq!(doc.diagnostics.len(), 1);
        assert!(
            runs(&doc)
                .iter()
                .any(|(t, s)| *t == "[zz] not a checkbox" && *s == SemanticStyle::Invalid)
        );
    }

    #[test]
    fn utf8_descriptions_and_tag_names_are_preserved() {
        let doc = parse("[ ] 日本語のタスク #café\n");
        let body = runs(&doc)
            .into_iter()
            .find(|(_, s)| *s == SemanticStyle::Body)
            .map(|(t, _)| t.to_string());
        assert_eq!(body, Some("日本語のタスク ".to_string()));
        assert!(
            runs(&doc)
                .iter()
                .any(|(t, s)| *t == "#café" && *s == SemanticStyle::TagName)
        );
    }

    #[test]
    fn byte_ranges_map_back_into_the_source() {
        let source = "[x] done #tag\n";
        let doc = parse(source);
        for element in &doc.elements {
            if let PluginElement::Run { text, range, .. } = element {
                assert_eq!(&source[range.clone()], text);
            }
        }
    }
}
