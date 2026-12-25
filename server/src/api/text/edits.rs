use serde::Deserialize;

use super::place::{expected_range, OffsetUnit};
use super::problem::TextProblem;
use super::{text_hash, with_unix_line_ends};
use crate::realtime::live_documents::{replacement_change, TextChange};

const MAX_EDITS: usize = 1000;

#[derive(Debug, Deserialize)]
pub struct TextEdit {
    pub from: usize,
    pub to: usize,
    pub expected: String,
    pub insert: String,
}

pub fn plan_edits(text: &str, edits: &[TextEdit], unit: OffsetUnit, max_bytes: usize) -> Result<Vec<TextChange>, TextProblem> {
    if edits.is_empty() || edits.len() > MAX_EDITS {
        return Err(TextProblem::Invalid(format!("Send between 1 and {MAX_EDITS} edits")));
    }
    let mut changes = Vec::with_capacity(edits.len());
    for edit in edits {
        let range = expected_range(text, edit.from, edit.to, &edit.expected, unit)?;
        changes.push(TextChange { start: range.start, end: range.end, insert: with_unix_line_ends(&edit.insert) });
    }
    changes.sort_by_key(|change| change.start);
    if changes.windows(2).any(|pair| pair[1].start < pair[0].end || pair[1].start == pair[0].start) {
        return Err(TextProblem::invalid("Edits cannot overlap or start at the same position"));
    }
    let removed: usize = changes.iter().map(|change| change.end - change.start).sum();
    let inserted: usize = changes.iter().map(|change| change.insert.len()).sum();
    if inserted > removed && text.len() - removed + inserted > max_bytes {
        return Err(TextProblem::TooLarge(max_bytes));
    }
    changes.retain(|change| text[change.start..change.end] != change.insert);
    Ok(changes)
}

pub fn edited_text(text: &str, edits: &[TextEdit], unit: OffsetUnit, max_bytes: usize) -> Result<String, TextProblem> {
    let mut edited = text.to_string();
    for change in plan_edits(text, edits, unit, max_bytes)?.into_iter().rev() {
        edited.replace_range(change.start..change.end, &change.insert);
    }
    Ok(edited)
}

pub fn plan_replacement(text: &str, base_hash: &str, replacement: &str, max_bytes: usize) -> Result<Vec<TextChange>, TextProblem> {
    if !text_hash(text).eq_ignore_ascii_case(base_hash.trim()) {
        return Err(TextProblem::changed("The text has changed since you read it", text));
    }
    if replacement.len() > max_bytes {
        return Err(TextProblem::TooLarge(max_bytes));
    }
    Ok(replacement_change(text, replacement).into_iter().collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    const LIMIT: usize = 1024;

    fn edit(from: usize, to: usize, expected: &str, insert: &str) -> TextEdit {
        TextEdit { from, to, expected: expected.to_string(), insert: insert.to_string() }
    }

    fn applied(text: &str, edits: &[TextEdit]) -> Result<String, TextProblem> {
        edited_text(text, edits, OffsetUnit::Utf16, LIMIT)
    }

    #[test]
    fn edits_use_the_original_offsets() {
        let edits = [edit(8, 13, "three", "3"), edit(0, 3, "one", "first"), edit(7, 7, "", "!")];
        assert_eq!(applied("one two three", &edits).unwrap(), "first two! 3");
    }

    #[test]
    fn one_stale_edit_stops_all_of_them() {
        let edits = [edit(0, 3, "one", "1"), edit(4, 7, "TWO", "2")];
        assert!(matches!(applied("one two", &edits), Err(TextProblem::Changed { .. })));
    }

    #[test]
    fn overlapping_and_oversized_edits_are_refused() {
        let overlapping = [edit(0, 5, "one t", "x"), edit(4, 7, "two", "y")];
        assert!(matches!(applied("one two", &overlapping), Err(TextProblem::Invalid(_))));
        assert_eq!(applied("one", &[edit(0, 0, "", &"x".repeat(LIMIT))]), Err(TextProblem::TooLarge(LIMIT)));
    }

    #[test]
    fn replacing_needs_the_current_hash() {
        assert!(matches!(plan_replacement("new", &text_hash("old"), "x", LIMIT), Err(TextProblem::Changed { .. })));
        let changes = plan_replacement("one two", &text_hash("one two"), "one 2", LIMIT).map(|changes| changes.len());
        assert_eq!(changes, Ok(1));
        assert_eq!(plan_replacement("same", &text_hash("same"), "same", LIMIT).map(|changes| changes.len()), Ok(0));
    }
}
