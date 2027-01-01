//! rattle_form against form_urlencoded.

use oracle_form::*;

#[test]
fn forms() {
    let s = seed() ^ 40;
    let mut r = Rng(s);
    let (n, mut pairs) = (1_000_000, 0);
    for _ in 0..n {
        let bytes: Vec<u8> = (0..r.below(24))
            .map(|_| match r.below(5) {
                0 => r.next() as u8,
                1 => *r.pick(b"&=&=+%"),
                2 => b'%',
                _ => *r.pick(b"0123456789abcdefABCDEFg"),
            })
            .collect();
        let real: Vec<_> = form_urlencoded::parse(&bytes).collect();
        let ours: Vec<_> = rattle_form::parse(&bytes).collect();
        assert_eq!(real, ours, "{bytes:?}");
        pairs += real.len();
        assert!(form_urlencoded::parse(&bytes).into_owned().eq(rattle_form::parse(&bytes).into_owned()));
    }
    report("form_urlencoded", s, n, &format!("pairs={pairs}"));
}

/// Writing pairs, some of them with names only.
#[test]
fn written_forms() {
    let s = seed() ^ 41;
    let mut r = Rng(s);
    let n = 300_000;
    for _ in 0..n {
        let start = *r.pick(&["", "x", "/a?b=c"]);
        let mut real = form_urlencoded::Serializer::new(String::from(start));
        let mut ours = rattle_form::Serializer::new(String::from(start));
        let mut pairs = Vec::new();
        for _ in 0..r.below(5) {
            let mut text = || -> String {
                (0..r.below(8))
                    .map(|_| match r.below(4) {
                        0 => char::from_u32(r.next() as u32 % 0x11_0000).unwrap_or(' '),
                        1 => *r.pick(&['&', '=', '+', '%', ' ', '~', '*']),
                        _ => r.below(128) as u8 as char,
                    })
                    .collect()
            };
            let (name, value) = (text(), text());
            if r.below(6) == 0 {
                real.append_key_only(&name);
                ours.append_key_only(&name);
            } else {
                real.append_pair(&name, &value);
                ours.append_pair(&name, &value);
            }
            pairs.push((name, value));
        }
        let text = ours.finish();
        assert_eq!(real.finish(), text, "{pairs:?}");
    }
    report("form_urlencoded writing", s, n, "");
}
