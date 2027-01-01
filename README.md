<h1 align="center">rattle_form</h1>

<p align="center">
  <em>Whatever somebody typed after the question mark, it comes out as pairs.</em>
</p>

<p align="center">
  <img src="https://img.shields.io/badge/license-MIT-111111?style=flat-square" alt="License: MIT">
  <img src="https://img.shields.io/badge/dependencies-none-111111?style=flat-square" alt="Dependencies: none">
  <img src="https://img.shields.io/badge/Rattle%20build-proved%20from%20the%20definition-111111?style=flat-square" alt="Rattle build: parsing and writing are proved from the definition">
</p>

`a=b&%zz=%ff&100%` is not a tidy query string. One escape has no hexadecimal digits, one byte is not UTF-8, and the last `%` has
nothing after it. Something still has to decide what each of them means.

`rattle_form` parses and writes `application/x-www-form-urlencoded` text, such as a URL's query, for
[Rattle](https://github.com/anthropics/rattle) and Rust, with no dependencies. It has the names of
[form_urlencoded](https://github.com/servo/rust-url) 1.2.3, and it is proved to do what the definition says.

## Features

- **Nothing to unwrap.** `+` is a space, a `%` that no two hexadecimal digits follow stands for itself, and bytes that are
  not UTF-8 become U+FFFD.
- **Borrows what it can.** `parse` gives `Cow<str>` pairs: a name or value without `+` or `%` that is valid UTF-8 is a
  slice of the input. `into_owned` gives `String`s.
- **Writes them too.** `Serializer` has `append_pair`, `extend_pairs`, `append_key_only`, `for_suffix` and `finish`.
- **Proved.** Parsing is its definition, and what is written reads as the same pairs. [Proof status](#proof-status) quotes
  the contracts.
- **Compared with the original.** 1,000,000 generated inputs give the same pairs as form_urlencoded 1.2.3, and 300,000 lists
  of pairs give the same text.

## Quick start

With Bazel, in your `MODULE.bazel`:

```starlark
bazel_dep(name = "rattle")
local_path_override(module_name = "rattle", path = "/path/to/rattle/rattle")

bazel_dep(name = "rattle_form")
git_override(
    module_name = "rattle_form",
    remote = "https://github.com/ChrisPachulski/rattle-form.git",
    branch = "main",  # or pin it: commit = "..."
)
```

and `"@rattle_form//:rattle_form"` in the `deps` of your crate. `rattle` is the `rattle/` folder of a checkout of
[Rattle](https://github.com/anthropics/rattle) whose compiler is built; to build here, set its path in this repository's
`MODULE.bazel` too.

With cargo (Rust 2024 edition; tested with 1.96): `rattle_form = { git = "https://github.com/ChrisPachulski/rattle-form" }`.

```rust
let pairs: Vec<(String, String)> = rattle_form::parse(b"q=night+station&caf%C3%A9=1").into_owned().collect();
assert_eq!(pairs[0], ("q".to_string(), "night station".to_string()));
assert_eq!(pairs[1], ("caf\u{e9}".to_string(), "1".to_string()));

let text = rattle_form::Serializer::new(String::new()).extend_pairs(&pairs).finish();
assert_eq!(text, "q=night+station&caf%C3%A9=1");
```

## How it works

`parse` is an iterator over the input. Each step takes the next pair off the front; empty pairs are skipped. The work is done
in `core/`, in Rattle with contracts. Cargo can't read Rattle, so `core/twin/` has the same code as Rust: a program takes the
contracts out, and a check says whether it is up to date.

```mermaid
%%{init: {"flowchart": {"defaultRenderer": "elk"}} }%%
flowchart TD
    input[/"the bytes of a query"/] --> amp["form::next_pair, up to the next &"]
    amp -->|"a pair that is not empty"| eq["form::find its first ="]
    eq -->|"name"| dec["percent::decode"]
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

## Proof status

`bazel build //core:rattle_form_core` checks the proof, with Rattle at commit `3237c149`, no axioms and nothing left out.
Every function in `core/` is `#[total]`: for every input it ends, and it doesn't panic. What they return:

```
pub fn parse(input: &[u8]) -> Vec<(Vec<u8>, Vec<u8>)>
    ensures { result ≡ specs.parse input.now }

pub fn serialize(pairs: &[(Vec<u8>, Vec<u8>)]) -> Vec<u8>
    ensures text { result ≡ specs.write pairs.now }
    ensures round_trip { specs.parse result ≡ pairs.now }

pub fn encode(out: &mut Vec<u8>, input: &[u8])
    ensures text { out.new ≡ out.old ++ specs.form_encode input.now }
    ensures round_trip { specs.decode true (specs.form_encode input.now) ≡ input.now }
```

`specs.parse` is the parser of the [URL Standard](https://url.spec.whatwg.org/#urlencoded-parsing), written as a definition in
`core/specs/Lib.antt`: split at `&`, leave out what is empty, split at the first `=`, and decode. `next_pair`, which the
iterator uses, has a contract that says the same one pair at a time.

**Not proved:** reading the bytes as UTF-8, and the iterator and `Serializer` in `src/`, which the Rattle build proves memory
safe and no more. Builds by cargo are not covered: that the twin does the same is tested.

## What was tested

- 3 unit tests, which pass under rustc (`cargo test`) and under Rattle (`bazel test //:rattle_form_test`).
- 2 tests in `oracle/` against form_urlencoded 1.2.3, passing: 1,000,000 generated inputs give the same pairs, and 300,000
  generated lists of pairs the same text. Run them with `cd oracle && cargo test --release`.
- `cd oracle && cargo run -q --bin twin -- --check` says whether `core/twin/` is up to date. The programs in `bench/` print
  the same checksums over the proved core, over its twin and over form_urlencoded.

[bench/RESULTS.md](bench/RESULTS.md) has the speed of each.

## Limits

- `Serializer` writes to a `String` that it owns, and not to other targets. It has no `encoding_override`, and
  `byte_serialize` is left out.
- All the results above are from x86-64 Linux. No other platform is claimed to work.

## Credits

The names and behaviour are those of form_urlencoded and percent-encoding by the rust-url developers, and the code is
close to theirs. Their MIT notices are in `NOTICE`. The rest is under the MIT License in `LICENSE`.
