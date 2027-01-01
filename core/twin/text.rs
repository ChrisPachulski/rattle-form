//! Copying bytes.

/// Appends the bytes of `text` from `start` to `end`.
pub fn append(out: &mut Vec<u8>, text: &[u8], start: usize, end: usize)
{
    out.extend_from_slice(&text[start..end]);
}
