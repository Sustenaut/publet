# publet-args

The command line every publet program shares, by the pub* command-line rules
(Sustenaut/pubcli's RULES.md): one hand-written parser (`--x VAL` and `--x=VAL`,
no abbreviations, "did you mean"), the common options (`-h`, `-V`, `-q`, `-v`,
`-d`, `--no-input`, `--no-color`, `--describe`), help on stdout with examples
first, `--describe` as `pubcli.describe/1` JSON, and the exit-code table.

It has no dependencies and does not link the pubcli crate: a pubcli release never
forces a publet release. `pubcli check` verifies every program from outside.

Licensed under Apache-2.0.

### Documentation

[docs.rs/publet-args](https://docs.rs/publet-args): the overview, examples,
why publet does not use a general argument parser, and the crates considered
instead.

### Usage

```toml
[dependencies]
publet-args = "0.6"
```

### Example

```rust
use publet_args::{Opt, Program};

const PROGRAM: Program = Program {
    name: "pub-demo",
    version: "1.0.0",
    summary: "Show how a publet program behaves.",
    usage: &["pub-demo [--alg=ALG] FILE"],
    examples: &["pub-demo --alg=sha2-256 object.cbor"],
    options: &[Opt::value("alg", "ALG", "the hash algorithm")],
    operands: None,
    commands: &[],
    writes: None,
};

let args = PROGRAM.parse_from(["--alg=sha2-384".to_string()]).unwrap();
assert_eq!(args.value("alg"), Some("sha2-384"));
```

### Minimum Rust version

Rust 1.98, tested in CI. The minimum may rise in a release that bumps the
minor version, and never in a patch release.

### Security

Report a vulnerability privately through the repository's Security tab.
The repository's [`SECURITY.md`](https://github.com/Sustenaut/publet/blob/main/SECURITY.md)
describes what is checked, and when.
