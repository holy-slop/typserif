use base64::{engine::general_purpose::STANDARD as BASE64, Engine as _};
use serde_json::{json, Value};
use yrs::updates::decoder::Decode;
use yrs::updates::encoder::Encode;
use yrs::{Assoc, Doc, IndexScope, IndexedSequence, OffsetKind, Options, StickyIndex, Transact, Update};

use super::live_documents::TEXT_NAME;

pub struct Anchors {
    pub start: String,
    pub end: String,
}

pub struct TextPositions {
    doc: Doc,
}

fn decode_anchor(anchor: &str) -> Option<StickyIndex> {
    StickyIndex::decode_v1(&BASE64.decode(anchor).ok()?).ok()
}

impl TextPositions {
    pub fn new(document_state: &[u8]) -> Self {
        let doc = Doc::with_options(Options { offset_kind: OffsetKind::Utf16, ..Options::default() });
        if let Ok(update) = Update::decode_v1(document_state) {
            doc.transact_mut().apply_update(update);
        }
        doc.get_or_insert_text(TEXT_NAME);
        Self { doc }
    }

    pub fn anchors(&self, from: u32, to: u32) -> Option<Anchors> {
        let text = self.doc.get_or_insert_text(TEXT_NAME);
        let mut transaction = self.doc.transact_mut();
        let start_association = if from == to { Assoc::Before } else { Assoc::After };
        let start = text.sticky_index(&mut transaction, from, start_association)?;
        let end = text.sticky_index(&mut transaction, to, Assoc::Before)?;
        Some(Anchors { start: BASE64.encode(start.encode_v1()), end: BASE64.encode(end.encode_v1()) })
    }

    pub fn cursor(&self, at: u32) -> Option<Value> {
        let text = self.doc.get_or_insert_text(TEXT_NAME);
        let position = text.sticky_index(&mut self.doc.transact_mut(), at, Assoc::Before)?;
        Some(match position.scope() {
            IndexScope::Relative(id) => json!({ "item": { "client": id.client, "clock": id.clock }, "assoc": -1 }),
            _ => json!({ "tname": TEXT_NAME, "assoc": -1 }),
        })
    }

    pub fn resolve(&self, start: &str, end: &str) -> Option<(u32, u32)> {
        let transaction = self.doc.transact();
        let from = decode_anchor(start)?.get_offset(&transaction)?.index;
        let to = decode_anchor(end)?.get_offset(&transaction)?.index;
        Some((from.min(to), from.max(to)))
    }
}

#[cfg(test)]
mod tests {
    use super::TextPositions;
    use crate::drive::projects::encode_text_blob;
    use crate::realtime::live_documents::merge_text_into_blob;

    fn positions(text: &str) -> TextPositions {
        TextPositions::new(&encode_text_blob(text))
    }

    #[test]
    fn ranges_survive_a_round_trip() {
        let positions = positions("= Title\n\nBody text");
        for (from, to) in [(0, 7), (9, 13), (9, 18), (0, 18), (0, 0), (4, 4), (18, 18)] {
            let anchors = positions.anchors(from, to).unwrap();
            assert_eq!(positions.resolve(&anchors.start, &anchors.end), Some((from, to)));
        }
        assert!(positions.anchors(0, 30).is_none());
    }

    #[test]
    fn offsets_count_utf16_like_the_editor() {
        let positions = positions("h\u{e9}llo \u{1F600} end");
        let anchors = positions.anchors(9, 12).unwrap();
        assert_eq!(positions.resolve(&anchors.start, &anchors.end), Some((9, 12)));
    }

    #[test]
    fn anchors_follow_their_text() {
        let before = encode_text_blob("one two three");
        let anchors = TextPositions::new(&before).anchors(4, 7).unwrap();
        let after = merge_text_into_blob(Some(&before), "zero one two three");
        assert_eq!(TextPositions::new(&after).resolve(&anchors.start, &anchors.end), Some((9, 12)));
    }

    #[test]
    fn cursors_point_at_the_text_before_them() {
        let positions = positions("text");
        assert!(positions.cursor(4).unwrap()["item"]["clock"].is_u64());
        assert_eq!(positions.cursor(0).unwrap()["tname"], "typst");
        assert!(positions.cursor(9).is_none());
    }

    #[test]
    fn unreadable_anchors_have_no_position() {
        assert_eq!(positions("text").resolve("not base64!", ""), None);
    }
}
