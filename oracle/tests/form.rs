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
