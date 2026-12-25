use std::ops::Range;

use serde::Deserialize;

use super::problem::TextProblem;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum OffsetUnit {
    #[default]
    Utf16,
    Utf8,
}

#[derive(Debug, Default, Deserialize)]
pub struct Place {
    pub from: Option<usize>,
    pub to: Option<usize>,
    pub expected: Option<String>,
    pub quote: Option<String>,
    pub occurrence: Option<usize>,
    #[serde(default)]
    pub offsets: OffsetUnit,
}

fn byte_offset(text: &str, offset: usize, unit: OffsetUnit) -> Option<usize> {
    if unit == OffsetUnit::Utf8 {
        return text.is_char_boundary(offset).then_some(offset);
    }
    let mut counted = 0;
    for (index, character) in text.char_indices() {
        if counted >= offset {
            return (counted == offset).then_some(index);
        }
        counted += character.len_utf16();
    }
    (counted == offset).then_some(text.len())
}

pub fn utf16_offset(text: &str, byte_offset: usize) -> u32 {
    text[..byte_offset].encode_utf16().count() as u32
}

pub fn expected_range(text: &str, from: usize, to: usize, expected: &str, unit: OffsetUnit) -> Result<Range<usize>, TextProblem> {
    if from > to {
        return Err(TextProblem::invalid("'from' must not be after 'to'"));
    }
    let start = byte_offset(text, from, unit);
    let end = byte_offset(text, to, unit);
    match (start, end) {
        (Some(start), Some(end)) if &text[start..end] == expected => Ok(start..end),
        _ => Err(TextProblem::changed("The text at this position is not the expected text", text)),
    }
}

fn quoted_range(text: &str, quote: &str, occurrence: Option<usize>) -> Result<Range<usize>, TextProblem> {
    if quote.is_empty() {
        return Err(TextProblem::invalid("'quote' cannot be empty"));
    }
    if occurrence == Some(0) {
        return Err(TextProblem::invalid("'occurrence' starts at 1"));
    }
    let mut matches = text.match_indices(quote).map(|(start, _)| start);
    let found = matches.nth(occurrence.unwrap_or(1) - 1);
    let start = found.ok_or_else(|| TextProblem::changed("The quoted text was not found", text))?;
    if occurrence.is_none() && matches.next().is_some() {
        return Err(TextProblem::invalid("The quoted text appears more than once. Send a longer quote or 'occurrence'"));
    }
    Ok(start..start + quote.len())
}

impl Place {
    pub fn range_in(&self, text: &str) -> Result<Option<Range<usize>>, TextProblem> {
        if let Some(quote) = &self.quote {
            return quoted_range(text, quote, self.occurrence).map(Some);
        }
        match (self.from, self.to, &self.expected) {
            (None, None, None) => Ok(None),
            (Some(from), Some(to), Some(expected)) => expected_range(text, from, to, expected, self.offsets).map(Some),
            _ => Err(TextProblem::invalid("Send either 'quote' or all of 'from', 'to' and 'expected'")),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn quote(text: &str, occurrence: Option<usize>) -> Place {
        Place { quote: Some(text.to_string()), occurrence, ..Place::default() }
    }

    #[test]
    fn offsets_count_utf16_unless_utf8_is_asked_for() {
        let text = "\u{1F600} caf\u{e9} end";
        assert_eq!(expected_range(text, 3, 7, "caf\u{e9}", OffsetUnit::Utf16), Ok(5..10));
        assert_eq!(expected_range(text, 5, 10, "caf\u{e9}", OffsetUnit::Utf8), Ok(5..10));
        assert!(expected_range(text, 1, 7, "caf\u{e9}", OffsetUnit::Utf16).is_err());
        assert_eq!(utf16_offset(text, 5), 3);
    }

    #[test]
    fn moved_text_is_a_conflict() {
        assert!(matches!(expected_range("one two", 0, 3, "two", OffsetUnit::Utf16), Err(TextProblem::Changed { .. })));
        assert!(matches!(expected_range("one", 0, 9, "one", OffsetUnit::Utf16), Err(TextProblem::Changed { .. })));
        assert!(matches!(expected_range("one", 2, 1, "", OffsetUnit::Utf16), Err(TextProblem::Invalid(_))));
    }

    #[test]
    fn quotes_must_be_clear() {
        assert_eq!(quote("two", None).range_in("one two"), Ok(Some(4..7)));
        assert!(matches!(quote("a", None).range_in("a b a"), Err(TextProblem::Invalid(_))));
        assert_eq!(quote("a", Some(2)).range_in("a b a"), Ok(Some(4..5)));
        assert!(matches!(quote("x", None).range_in("a b a"), Err(TextProblem::Changed { .. })));
        assert!(matches!(quote("a", Some(0)).range_in("a"), Err(TextProblem::Invalid(_))));
    }

    #[test]
    fn a_place_is_optional_but_never_partial() {
        assert_eq!(Place::default().range_in("text"), Ok(None));
        let partial = Place { from: Some(1), ..Place::default() };
        assert!(matches!(partial.range_in("text"), Err(TextProblem::Invalid(_))));
    }
}
