//! Parsing of `application/x-www-form-urlencoded` text, such as a URL's query: a replacement for
//! `form_urlencoded::parse`.

use std::borrow::Cow;

/// The pairs of names and values in `input`, in order. Nothing is an error: `+` is a space, `%`
/// that no two hexadecimal digits follow stands for itself, and bytes that are not UTF-8 become
/// U+FFFD.
pub fn parse(input: &[u8]) -> Parse<'_> {
    Parse { input }
}

pub struct Parse<'a> {
    /// What is left.
    input: &'a [u8],
}

impl<'a> Parse<'a> {
    /// The same pairs as `String`s.
    pub fn into_owned(self) -> ParseIntoOwned<'a> {
        ParseIntoOwned { inner: self }
    }
}

impl<'a> Iterator for Parse<'a> {
    type Item = (Cow<'a, str>, Cow<'a, str>);

    fn next(&mut self) -> Option<(Cow<'a, str>, Cow<'a, str>)> {
        while !self.input.is_empty() {
            let (pair, rest) = split_at(self.input, b'&');
            self.input = rest;
            if !pair.is_empty() {
                let (name, value) = split_at(pair, b'=');
                return Some((decode(name), decode(value)));
            }
        }
        None
    }
}

pub struct ParseIntoOwned<'a> {
    inner: Parse<'a>,
}

impl Iterator for ParseIntoOwned<'_> {
    type Item = (String, String);

    fn next(&mut self) -> Option<(String, String)> {
        match self.inner.next() {
            Some((name, value)) => Some((name.into_owned(), value.into_owned())),
            None => None,
        }
    }
}

/// What is before the first `separator` and what is after it. Without one, all is before.
fn split_at(input: &[u8], separator: u8) -> (&[u8], &[u8]) {
    match input.iter().position(|byte| *byte == separator) {
        Some(at) => (&input[..at], &input[at + 1..]),
        None => (input, &[]),
    }
}

fn decode(input: &[u8]) -> Cow<'_, str> {
    let plain = match input.iter().position(|byte| *byte == b'+' || *byte == b'%') {
        Some(at) => at,
        None => return String::from_utf8_lossy(input),
    };
    let mut out: Vec<u8> = Vec::with_capacity(input.len());
    out.extend_from_slice(&input[..plain]);
    let mut at = plain;
    while at < input.len() {
        let byte = input[at];
        at += 1;
        if byte == b'+' {
            out.push(b' ');
        } else if byte == b'%' && at + 1 < input.len() {
            match (digit(input[at]), digit(input[at + 1])) {
                (Some(high), Some(low)) => {
                    out.push(high * 16 + low);
                    at += 2;
                }
                _ => out.push(byte),
            }
        } else {
            out.push(byte);
        }
    }
    match String::from_utf8(out) {
        Ok(text) => Cow::Owned(text),
        Err(error) => Cow::Owned(String::from_utf8_lossy(error.as_bytes()).into_owned()),
    }
}

fn digit(byte: u8) -> Option<u8> {
    match byte {
        b'0'..=b'9' => Some(byte - b'0'),
        b'a'..=b'f' => Some(byte - b'a' + 10),
        b'A'..=b'F' => Some(byte - b'A' + 10),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    fn pairs(text: &str) -> Vec<(String, String)> {
        crate::parse(text.as_bytes()).into_owned().collect()
    }

    fn pair(name: &str, value: &str) -> (String, String) {
        (String::from(name), String::from(value))
    }

    #[test]
    fn pairs_are_split_and_decoded() {
        assert_eq!(
            pairs("&window_days=30&&q=a+b%20c%2B&flag&=x&k=1=2&"),
            vec![
                pair("window_days", "30"),
                pair("q", "a b c+"),
                pair("flag", ""),
                pair("", "x"),
                pair("k", "1=2"),
            ]
        );
        assert_eq!(pairs(""), vec![]);
    }

    #[test]
    fn odd_escapes_stand_for_themselves() {
        assert_eq!(
            pairs("a%=%4&%zz=%4g%41"),
            vec![pair("a%", "%4"), pair("%zz", "%4gA")]
        );
        assert_eq!(pairs("%ff=%c3%a9"), vec![pair("\u{fffd}", "\u{e9}")]);
    }
}
