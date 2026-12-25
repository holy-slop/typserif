pub mod edits;
pub mod item;
pub mod place;
pub mod problem;

pub fn text_hash(text: &str) -> String {
    crate::security::hashing::sha256_hex(text.as_bytes())
}

pub fn with_unix_line_ends(text: &str) -> String {
    text.replace("\r\n", "\n")
}
