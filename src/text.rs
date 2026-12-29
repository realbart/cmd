//! Character handling for values that may not be valid UTF-8.

/// The characters of `bytes`; a byte that is not part of one stands alone.
pub fn characters(bytes: &[u8]) -> impl Iterator<Item = &[u8]> {
    bytes.utf8_chunks().flat_map(|chunk| {
        let valid = chunk.valid();
        let whole = valid
            .char_indices()
            .map(move |(start, character)| &valid.as_bytes()[start..start + character.len_utf8()]);
        whole.chain(chunk.invalid().chunks(1))
    })
}

/// The form in which text is compared without regard to case.
pub fn fold(bytes: &[u8]) -> Vec<u8> {
    let mut folded = Vec::with_capacity(bytes.len());
    for chunk in bytes.utf8_chunks() {
        let upper: String = chunk.valid().chars().flat_map(char::to_uppercase).collect();
        folded.extend_from_slice(upper.as_bytes());
        folded.extend_from_slice(chunk.invalid());
    }
    folded
}
