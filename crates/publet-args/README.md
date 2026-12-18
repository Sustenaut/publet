# publet-args

The command line every publet program shares, by the pub* command-line rules
(Sustenaut/pubcli's RULES.md): one hand-written parser (`--x VAL` and `--x=VAL`,
no abbreviations, "did you mean"), the common options (`-h`, `-V`, `-q`, `-v`,
`-d`, `--no-input`, `--no-color`, `--describe`), help on stdout with examples
first, `--describe` as `pubcli.describe/1` JSON, and the exit-code table.

It has no dependencies and does not link the pubcli crate: a pubcli release never
forces a publet release. `pubcli check` verifies every program from outside.
