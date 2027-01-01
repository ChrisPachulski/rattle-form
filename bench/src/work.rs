//! A fixed workload. It prints `<name> <iterations> <total_nanos> <checksum>`. The checksum depends on
//! every result, so two builds that do this correctly print the same one. Here `rattle_form` is the
//! library, or, in original/, the crate `form_urlencoded` under that name.

use std::time::Instant;

use crate::support::{Checksum, report};

const COUNT: usize = 200_000;

fn forms() -> Vec<String> {
    let mut out: Vec<String> = Vec::with_capacity(COUNT);
    for i in 0..COUNT {
        out.push(format!(
            "window_days={}&q=night+station%20{}&&flag&%c3%a9={}",
            i,
            i % 7,
            i % 3
        ));
    }
    out
}

pub fn run() {
    let forms = forms();
    let mut checksum = Checksum::new();
    let start = Instant::now();
    for text in &forms {
        for (name, value) in rattle_form::parse(text.as_bytes()) {
            checksum.add_bytes(name.as_bytes());
            checksum.add_bytes(value.as_bytes());
        }
    }
    report("form_parse", COUNT, start.elapsed(), checksum);

    let mut checksum = Checksum::new();
    let start = Instant::now();
    for text in &forms {
        let mut form = rattle_form::Serializer::new(String::new());
        form.append_pair("q", text.as_str()).append_pair("language", "en-US");
        checksum.add_bytes(form.finish().as_bytes());
    }
    report("form_write", COUNT, start.elapsed(), checksum);
}
