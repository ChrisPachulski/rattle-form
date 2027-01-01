<h1 align="center">rattle_form</h1>

<p align="center">
  <em>Whatever somebody typed after the question mark, it comes out as pairs.</em>
</p>

<p align="center">
  <img src="https://img.shields.io/badge/license-MIT-111111?style=flat-square" alt="License: MIT">
  <img src="https://img.shields.io/badge/dependencies-none-111111?style=flat-square" alt="Dependencies: none">
  <img src="https://img.shields.io/badge/Rattle%20build-memory%20safety%20proved-111111?style=flat-square" alt="Rattle build: memory safety proved">
</p>

`a=b&%zz=%ff&100%` is not a tidy query string. One escape has no hexadecimal digits, one byte is not UTF-8, and the last `%` has
nothing after it. Something still has to decide what each of them means.

`rattle_form` parses `application/x-www-form-urlencoded` text, such as a URL's query, for [Rattle](https://github.com/anthropics/rattle)
and Rust, with no dependencies. It replaces `form_urlencoded::parse` of
[form_urlencoded](https://github.com/servo/rust-url) 1.2.3.

## Features

- **Nothing to unwrap.** `+` is a space, a `%` that no two hexadecimal digits follow stands for itself, and bytes that are
  not UTF-8 become U+FFFD.
- **Borrows what it can.** `parse` gives `Cow<str>` pairs: a name or value without `+` or `%` that is valid UTF-8 is a
  slice of the input. `into_owned` gives `String`s.
- **Compared with the original.** 1,000,000 generated inputs give the same pairs as form_urlencoded 1.2.3.
- **Memory safety is proved** in the Rattle build. [Proof status](#proof-status) says what that covers and what it doesn't.

## Quick start

With Bazel, in your `MODULE.bazel`:

```starlark
bazel_dep(name = "rattle")
local_path_override(module_name = "rattle", path = "/path/to/rattle/rattle")

bazel_dep(name = "rattle_form")
local_path_override(module_name = "rattle_form", path = "../rattle-form")
```

and `"@rattle_form//:rattle_form"` in the `deps` of your crate. `rattle` is the `rattle/` folder of a checkout of
[Rattle](https://github.com/anthropics/rattle) whose compiler is built; to build here, set its path in this repository's
`MODULE.bazel` too.

With cargo (Rust 2024 edition; tested with 1.96): `rattle_form = { path = "../rattle-form" }`.

```rust
let pairs: Vec<(String, String)> = rattle_form::parse(b"q=night+station&caf%C3%A9=1").into_owned().collect();
assert_eq!(pairs[0], ("q".to_string(), "night station".to_string()));
assert_eq!(pairs[1], ("caf\u{e9}".to_string(), "1".to_string()));
```

## How it works

`parse` is an iterator over the input. Each step takes the next pair off the front; empty pairs are skipped.

```mermaid
%%{init: {"flowchart": {"defaultRenderer": "elk"}} }%%
flowchart TD
    input[/"the bytes of a query"/] --> amp["split_at the next &"]
    amp -->|"a pair that is not empty"| eq["split_at its first ="]
    eq -->|"name"| dec["decode"]
    eq -->|"value"| dec
    dec -->|"no + or %"| borrowed["String::from_utf8_lossy, borrowed if valid"]
    dec -->|"+ or %"| owned["a new String"]
    borrowed --> pair(["one pair of Cow strings"])
    owned --> pair
    pair -.->|"into_owned"| strings(["one pair of String"])
    class input source
    class amp,eq,dec,borrowed,owned step
    class pair,strings output
    classDef source fill:#2a4858,stroke:#00f0ff,color:#e0e0e0
    classDef step fill:#1a1a2a,stroke:#8888cc,color:#c0c0c0
    classDef output fill:#1a3a2a,stroke:#00ff88,color:#e0e0e0
```

## What was tested

- 2 unit tests, which pass under rustc (`cargo test`) and under Rattle (`bazel test //:rattle_form_test`).
- 1 test in `oracle/` against form_urlencoded 1.2.3, passing: 1,000,000 generated inputs give the same pairs.
  Run it with `cd oracle && cargo test --release`.
- `bench/` prints the same checksum when rustc and when Rattle compiled it. No speed is claimed here.

## Proof status

The Rattle build of this crate and of its tests is proved (`bazel build //:rattle_form` checks it), with Rattle at commit
`3237c149`. For `.rs` files such a proof means memory safety, no undefined behaviour, and nothing more. There are no
contracts here, so nothing is proved about what the functions return, and the code can still panic, run forever or give
wrong answers. Builds by cargo are not covered.

## Limits

- Only parsing. `byte_serialize` and `Serializer` are not here; `rattle_url` can write query pairs.
- All the results above are from x86-64 Linux. No other platform is claimed to work.

## Credits

The names and behaviour are those of form_urlencoded and percent-encoding by the rust-url developers, and the code is
close to theirs. Their MIT notices are in `NOTICE`. The rest is under the MIT License in `LICENSE`.
