// SPDX-License-Identifier: GPL-3.0-or-later
//! Parses `domain::git::diff`'s raw unified-diff text into line-level data for the preview
//! pane's read-only Diff view (STORY-078). Pure: no I/O, no `iced` dependency -- built once per
//! Diff-view entry/refresh (S7), mirroring `nav_git_status.rs`'s shape.

/// One rendered row of the Diff view. The collapsed-context gap between hunks is its own variant
/// (S10), not an empty or zero-length `Context` line.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DiffLine {
    Context(String),
    Added(String),
    Removed(String),
    /// A gap git left out of the diff (outside every hunk's context radius): how many lines,
    /// not their text.
    CollapsedContext(usize),
}

/// Builds the Diff view's line list from `diff_output` (`domain::git::diff`'s result) and
/// `current_content` (the open document's own `raw`, already in memory). `diff_output` is empty
/// both for a clean file and for a purely untracked one -- `git diff HEAD` has nothing to compare
/// a path against that exists in neither `HEAD` nor the index -- so an empty `diff_output` here
/// renders the whole file as one block of additions instead of an empty Diff view; the caller
/// only reaches this function once a change is already known (`State::diff_gutter_status`), so
/// an empty result for a path with no changes at all isn't a case this needs to tell apart from
/// "untracked."
pub fn lines_for(diff_output: &str, current_content: &str) -> Vec<DiffLine> {
    if diff_output.trim().is_empty() {
        return current_content
            .lines()
            .map(|line| DiffLine::Added(line.to_string()))
            .collect();
    }
    parse_unified(diff_output)
}

/// Parses everything from the first `@@` hunk header onward, skipping the `diff --git`/`index`/
/// `---`/`+++` preamble. Tracks the new-file line number across hunks (not shown -- v1 has no
/// line-number gutter, see the spec doc's Out of scope) purely to size the gap between one
/// hunk's end and the next one's start into a `CollapsedContext` count.
fn parse_unified(diff_output: &str) -> Vec<DiffLine> {
    let mut out = Vec::new();
    let mut lines = diff_output.lines().peekable();
    while lines.peek().is_some_and(|line| !line.starts_with("@@")) {
        lines.next();
    }
    let mut next_new_line: Option<usize> = None;
    while let Some(header) = lines.next() {
        let Some(new_start) = new_hunk_start(header) else {
            continue;
        };
        if let Some(expected) = next_new_line
            && new_start > expected
        {
            out.push(DiffLine::CollapsedContext(new_start - expected));
        }
        let mut new_line = new_start;
        while lines.peek().is_some_and(|line| !line.starts_with("@@")) {
            let body = lines.next().unwrap_or_default();
            match body.as_bytes().first() {
                Some(b'+') => {
                    out.push(DiffLine::Added(body[1..].to_string()));
                    new_line += 1;
                }
                Some(b'-') => out.push(DiffLine::Removed(body[1..].to_string())),
                Some(b' ') => {
                    out.push(DiffLine::Context(body[1..].to_string()));
                    new_line += 1;
                }
                // `\ No newline at end of file` or a stray line git's preamble didn't carry --
                // neither a side nor context, so it contributes no row.
                _ => {}
            }
        }
        next_new_line = Some(new_line);
    }
    out
}

/// The new-file starting line from a hunk header (`@@ -a,b +c,d @@ ...`), or `None` for a line
/// that merely starts with `@@` without the rest of the shape (defensive; `git diff` always
/// emits the full form).
fn new_hunk_start(header: &str) -> Option<usize> {
    let plus_field = header
        .split_whitespace()
        .find(|field| field.starts_with('+'))?;
    plus_field
        .trim_start_matches('+')
        .split(',')
        .next()?
        .parse()
        .ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_empty_diff_with_file_content_renders_the_whole_file_as_additions() {
        let lines = lines_for("", "one\ntwo\n");
        assert_eq!(
            lines,
            vec![
                DiffLine::Added("one".to_string()),
                DiffLine::Added("two".to_string()),
            ]
        );
    }

    #[test]
    fn a_single_hunk_yields_context_added_and_removed_in_order() {
        // One literal per line: a `\`-continued string would strip each line's leading
        // whitespace, silently eating the space that marks a context line.
        let diff = [
            "diff --git a/a.md b/a.md",
            "index 111..222 100644",
            "--- a/a.md",
            "+++ b/a.md",
            "@@ -1,3 +1,3 @@",
            " one",
            "-two",
            "+TWO",
            " three",
        ]
        .join("\n");
        let lines = lines_for(&diff, "unused");
        assert_eq!(
            lines,
            vec![
                DiffLine::Context("one".to_string()),
                DiffLine::Removed("two".to_string()),
                DiffLine::Added("TWO".to_string()),
                DiffLine::Context("three".to_string()),
            ]
        );
    }

    #[test]
    fn a_gap_between_two_hunks_becomes_one_collapsed_context_line() {
        let diff = [
            "@@ -1,2 +1,2 @@",
            "-a",
            "+A",
            " two",
            "@@ -50,2 +50,2 @@",
            " forty-nine",
            "-b",
            "+B",
        ]
        .join("\n");
        let lines = lines_for(&diff, "unused");
        assert_eq!(
            lines,
            vec![
                DiffLine::Removed("a".to_string()),
                DiffLine::Added("A".to_string()),
                DiffLine::Context("two".to_string()),
                DiffLine::CollapsedContext(47),
                DiffLine::Context("forty-nine".to_string()),
                DiffLine::Removed("b".to_string()),
                DiffLine::Added("B".to_string()),
            ]
        );
    }

    #[test]
    fn adjacent_hunks_with_no_gap_get_no_collapsed_context_line() {
        // new-file line 3 picks up exactly where the first hunk's new_start=1, 2 lines left off.
        let diff = [
            "@@ -1,2 +1,2 @@",
            "-a",
            "+A",
            " two",
            "@@ -3,1 +3,1 @@",
            "-three",
            "+THREE",
        ]
        .join("\n");
        let lines = lines_for(&diff, "unused");
        assert!(
            !lines
                .iter()
                .any(|l| matches!(l, DiffLine::CollapsedContext(_))),
            "expected no collapsed-context line, got: {lines:?}"
        );
    }

    #[test]
    fn a_no_newline_marker_line_is_skipped() {
        let diff = "@@ -1,1 +1,1 @@\n\
                     -old\n\
                     \\ No newline at end of file\n\
                     +new\n\
                     \\ No newline at end of file\n";
        let lines = lines_for(diff, "unused");
        assert_eq!(
            lines,
            vec![
                DiffLine::Removed("old".to_string()),
                DiffLine::Added("new".to_string()),
            ]
        );
    }
}
