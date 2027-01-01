//! `application/x-www-form-urlencoded` text, such as a URL's query or a form's body, with the names of
//! `form_urlencoded`. The work is done in `core/`, which is proved.

use std::borrow::{Borrow, Cow};

use rattle_form_core::{form, percent};

/// The pairs of names and values in `input`, in order. Nothing is an error: `+` is a space, `%`
/// that no two hexadecimal digits follow stands for itself, and bytes that are not UTF-8 become
/// U+FFFD.
pub fn parse(input: &[u8]) -> Parse<'_> {
    Parse { input }
}

#[derive(Clone, Copy)]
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
        let pair = form::next_pair(self.input)?;
        self.input = pair.rest;
        Some((decode(pair.name), decode(pair.value)))
    }
}

pub struct ParseIntoOwned<'a> {
    inner: Parse<'a>,
}

impl Iterator for ParseIntoOwned<'_> {
    type Item = (String, String);

    fn next(&mut self) -> Option<(String, String)> {
        self.inner.next().map(|(name, value)| (name.into_owned(), value.into_owned()))
    }
}

fn decode(input: &[u8]) -> Cow<'_, str> {
    if !input.iter().any(|byte| *byte == b'+' || *byte == b'%') {
        return String::from_utf8_lossy(input);
    }
    match String::from_utf8(percent::decode(input, true)) {
        Ok(text) => Cow::Owned(text),
        Err(error) => Cow::Owned(String::from_utf8_lossy(error.as_bytes()).into_owned()),
    }
}

/// Writes names and values after the text that it starts with.
pub struct Serializer {
    target: Vec<u8>,
    start: usize,
}

impl Serializer {
    /// Writes after `target`, which is taken as the form so far.
    pub fn new(target: String) -> Serializer {
        Serializer { target: target.into_bytes(), start: 0 }
    }

    /// Starts at `start`. If `target` goes on after that, a `&` comes before the first pair.
    pub fn for_suffix(target: String, start: usize) -> Serializer {
        assert!(target.is_char_boundary(start), "the start is no place in the text");
        Serializer { target: target.into_bytes(), start }
    }

    /// Removes all pairs.
    pub fn clear(&mut self) -> &mut Self {
        self.target.truncate(self.start);
        self
    }

    fn separate(&mut self) {
        if self.target.len() > self.start {
            self.target.push(b'&');
        }
    }

    pub fn append_pair(&mut self, name: &str, value: &str) -> &mut Self {
        self.separate();
        form::encode(&mut self.target, name.as_bytes());
        self.target.push(b'=');
        form::encode(&mut self.target, value.as_bytes());
        self
    }

    /// Appends a name with no `=`.
    pub fn append_key_only(&mut self, name: &str) -> &mut Self {
        self.separate();
        form::encode(&mut self.target, name.as_bytes());
        self
    }

    pub fn extend_pairs<I, K, V>(&mut self, pairs: I) -> &mut Self
    where
        I: IntoIterator,
        I::Item: Borrow<(K, V)>,
        K: AsRef<str>,
        V: AsRef<str>,
    {
        for pair in pairs {
            let (name, value) = pair.borrow();
            self.append_pair(name.as_ref(), value.as_ref());
        }
        self
    }

    pub fn extend_keys_only<I, K>(&mut self, names: I) -> &mut Self
    where
        I: IntoIterator,
        I::Item: Borrow<K>,
        K: AsRef<str>,
    {
        for name in names {
            self.append_key_only(name.borrow().as_ref());
        }
        self
    }

    /// Gives the text and leaves an empty one.
    pub fn finish(&mut self) -> String {
        self.start = 0;
        // A string, and then only ASCII, which core/ proves of what a form writes.
        String::from_utf8(std::mem::take(&mut self.target)).unwrap_or_default()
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

    #[test]
    fn what_is_written_reads_the_same() {
        let all = vec![pair("a b", "1&2=3"), pair("", ""), pair("\u{e9}+%", "*-._~")];
        let text = crate::Serializer::new(String::new()).extend_pairs(&all).finish();
        assert_eq!(text, "a+b=1%262%3D3&=&%C3%A9%2B%25=*-._%7E");
        assert_eq!(pairs(text.as_str()), all);
        let mut more = crate::Serializer::for_suffix(String::from("/?x"), 2);
        assert_eq!(more.append_key_only("y").append_pair("z", "").finish(), "/?x&y&z=");
        assert_eq!(crate::Serializer::new(text).append_pair("k", "v").clear().finish(), "");
    }
}
