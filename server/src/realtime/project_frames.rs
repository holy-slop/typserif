use yrs::encoding::read::{Cursor, Read};
use yrs::encoding::write::Write;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FrameKind {
    Sync = 0,
    Join = 1,
    Leave = 2,
    Closed = 3,
}

pub struct Frame<'a> {
    pub kind: FrameKind,
    pub file_id: &'a str,
    pub payload: &'a [u8],
}

pub fn encode(kind: FrameKind, file_id: &str, payload: &[u8]) -> Vec<u8> {
    let mut frame = Vec::with_capacity(payload.len() + file_id.len() + 2);
    frame.write_var(kind as u32);
    frame.write_string(file_id);
    frame.extend_from_slice(payload);
    frame
}

pub fn decode(bytes: &[u8]) -> Option<Frame<'_>> {
    let mut cursor = Cursor::new(bytes);
    let kind = match cursor.read_var::<u32>().ok()? {
        0 => FrameKind::Sync,
        1 => FrameKind::Join,
        2 => FrameKind::Leave,
        3 => FrameKind::Closed,
        _ => return None,
    };
    let length = cursor.read_var::<u32>().ok()? as usize;
    let start = cursor.next;
    let end = start.checked_add(length).filter(|end| *end <= bytes.len())?;
    let file_id = std::str::from_utf8(&bytes[start..end]).ok()?;
    Some(Frame { kind, file_id, payload: &bytes[end..] })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trips_a_sync_frame() {
        let frame = encode(FrameKind::Sync, "file-1", &[0, 0, 1, 0]);
        let decoded = decode(&frame).unwrap();
        assert_eq!(decoded.kind, FrameKind::Sync);
        assert_eq!(decoded.file_id, "file-1");
        assert_eq!(decoded.payload, &[0, 0, 1, 0]);
    }

    #[test]
    fn matches_the_lib0_layout_the_browser_writes() {
        assert_eq!(encode(FrameKind::Join, "ab", &[]), vec![1, 2, b'a', b'b']);
        assert_eq!(encode(FrameKind::Closed, "ab", &[]), vec![3, 2, b'a', b'b']);
    }

    #[test]
    fn rejects_unknown_kinds_and_cut_frames() {
        assert!(decode(&[9, 1, b'a']).is_none());
        assert!(decode(&[0, 5, b'a']).is_none());
        assert!(decode(&[]).is_none());
    }
}
