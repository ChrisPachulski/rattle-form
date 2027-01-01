//! The same workload over form_urlencoded 1.2.3.

#[path = "../../src/support.rs"]
mod support;
#[path = "../../src/work.rs"]
mod work;

fn main() {
    work::run();
}
