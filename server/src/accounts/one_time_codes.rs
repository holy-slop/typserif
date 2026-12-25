use uuid::Uuid;

const ALPHABET: &[u8; 32] = b"ABCDEFGHJKLMNPQRSTUVWXYZ23456789";
const FULLY_RANDOM_UUID_BYTES: usize = 6;

pub const LENGTH: usize = 8;
pub const LIFETIME_MINUTES: i64 = 10;

pub fn generate() -> String {
    let first = Uuid::new_v4();
    let second = Uuid::new_v4();
    first.as_bytes()[..FULLY_RANDOM_UUID_BYTES]
        .iter()
        .chain(&second.as_bytes()[..FULLY_RANDOM_UUID_BYTES])
        .take(LENGTH)
        .map(|byte| ALPHABET[(*byte as usize) % ALPHABET.len()] as char)
        .collect()
}

pub fn display(code: &str) -> String {
    format!("{}-{}", &code[..LENGTH / 2], &code[LENGTH / 2..])
}

pub fn normalize(input: &str) -> String {
    input
        .chars()
        .filter(char::is_ascii_alphanumeric)
        .map(|character| character.to_ascii_uppercase())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn codes_survive_being_shown_and_typed() {
        let code = generate();
        assert_eq!(code.len(), LENGTH);
        assert_eq!(normalize(&format!(" {} ", display(&code).to_lowercase())), code);
        assert_ne!(code, generate());
    }
}
