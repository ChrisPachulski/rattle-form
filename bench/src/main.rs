//! A fixed workload over rattle_form. It prints `<name> <iterations> <total_nanos> <checksum>`. The
//! checksum depends on every result, so two compilers that built this correctly print the same one.

mod support;

use std::time::Instant;

use crate::support::{Checksum, report};

fn main() {
    const COUNT: usize = 100_000;
    let mut checksum = Checksum::new();
    let start = Instant::now();
    for i in 0..COUNT {
        let text = format!(
            "window_days={}&q=night+station%20{:%>3}&&flag&%c3%a9={}",
            i,
            i % 7,
            i % 3
        );
        for (name, value) in rattle_form::parse(text.as_bytes()) {
            checksum.add_bytes(name.as_bytes());
            checksum.add_bytes(value.as_bytes());
        }
    }
    report("form_parse", COUNT, start.elapsed(), checksum);
}
