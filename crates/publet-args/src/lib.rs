//! The command line every publet program shares, by the pub* command-line
//! rules (Sustenaut/pubcli's RULES.md).
//!
//! A program states its options in a [`Program`], parses with
//! [`Program::parse`], and ends with an [`ExitCode`] from [`Code`] or
//! [`fail`]:
//!
//! ```no_run
//! use std::process::ExitCode;
//! use publet_args::{Code, Opt, Program, fail};
//!
//! const PROGRAM: Program = Program {
//!     name: "pub-demo",
//!     version: env!("CARGO_PKG_VERSION"),
//!     summary: "Show how a publet program behaves.",
//!     usage: &["pub-demo [--alg=A] < object.cbor"],
//!     examples: &["pub-demo --alg=sha2-256 < object.cbor"],
//!     options: &[Opt::value("alg", "ALG", "the hash algorithm")],
//!     operands: None,
//!     commands: &[],
//!     writes: None,
//! };
//!
//! fn main() -> ExitCode {
//!     let args = match PROGRAM.parse() {
//!         Ok(args) => args,
//!         Err(code) => return code,
//!     };
//!     let _alg = args.value("alg").unwrap_or("sha2-256");
//!     fail(PROGRAM.name, Code::NoInput, "nothing to read")
//! }
//! ```
//!
//! # Overview
//!
//! What the program gets from it, and does not write itself:
//!
//! - Values as `--x VAL` and `--x=VAL`, with no abbreviations.
//! - An unknown option or command is a usage error (exit 2), with "did you
//!   mean" when one is close.
//! - `-h`/`--help` anywhere on the line prints help on stdout, examples
//!   first, and exits 0.
//! - `-V`/`--version` prints `NAME VERSION`.
//! - `--describe` prints the program as `pubcli.describe/1` JSON.
//! - `-q`, `-v` (repeatable), `-d`, `--no-input` and `--no-color` are
//!   accepted everywhere and read into [`Args`]. `PUB_VERBOSITY` sets the
//!   level when no option does.
//! - Every failure is printed as `NAME: message` on stderr.
//!
//! A program's own exit codes come from the one table in [`Code`]: 0 ok,
//! 1 no, 2 usage, 65 data, 66 no input, 69 unavailable, 70 bug, 75 retry,
//! 77 no permission, 78 config (130, interrupted, comes from the shell). A
//! panic exits 70 through [`on_panic`], which [`Program::start`] sets.
//!
//! The rest of this page is:
//!
//! * [Examples](#examples): a program with commands, and one that dispatches.
//! * [Why this crate?](#why-this-crate): why publet does not use a general
//!   argument parser.
//! * [Related crates](#related-crates): what was considered instead, and why not.
//! * [Crate features](#crate-features), [Minimum Rust version](#minimum-rust-version)
//!   and [Versioning](#versioning).
//!
//! # Examples
//!
//! ## Example: a program with commands
//!
//! Each command names its own options and what it writes; `--check` (for
//! local writes) or `--dry-run` and `--yes` (for remote ones) come with it.
//!
//! ```
//! use publet_args::{Cmd, Opt, Operands, Program, Writes};
//!
//! const PROGRAM: Program = Program {
//!     name: "pub-shelf",
//!     version: "1.0.0",
//!     summary: "Keep objects on a shelf.",
//!     usage: &["pub-shelf add FILE...", "pub-shelf list"],
//!     examples: &["pub-shelf add a.cbor b.cbor"],
//!     options: &[Opt::value("shelf", "DIR", "the shelf to use")],
//!     operands: None,
//!     commands: &[
//!         Cmd {
//!             name: "add",
//!             help: "put objects on the shelf",
//!             options: &[],
//!             operands: Some(Operands { metavar: "FILE", help: "an object", many: true }),
//!             writes: Some(Writes::Local),
//!         },
//!         Cmd { name: "list", help: "list the shelf", options: &[], operands: None, writes: None },
//!     ],
//!     writes: None,
//! };
//!
//! let argv = ["add", "--check", "--shelf=/tmp/s", "a.cbor", "b.cbor"].map(String::from);
//! let args = PROGRAM.parse_from(argv).unwrap();
//! assert_eq!(args.command, Some("add"));
//! assert!(args.flag("check"));
//! assert_eq!(args.value("shelf"), Some("/tmp/s"));
//! assert_eq!(args.operands, ["a.cbor", "b.cbor"]);
//! ```
//!
//! ## Example: a program that dispatches
//!
//! A porcelain whose commands read their own options takes the front of the
//! line with [`Program::front`] and hands the rest on.
//!
//! ```
//! use publet_args::{Cmd, Front, Program};
//!
//! const PUB: Program = Program {
//!     name: "pub",
//!     version: "1.0.0",
//!     summary: "Read and write publets.",
//!     usage: &["pub COMMAND ..."],
//!     examples: &["pub read CID"],
//!     options: &[],
//!     operands: None,
//!     commands: &[Cmd { name: "read", help: "print an object", options: &[], operands: None, writes: None }],
//!     writes: None,
//! };
//!
//! let argv: Vec<String> = ["read", "--raw", "CID"].map(String::from).to_vec();
//! let Ok(Front::Command { name, rest, .. }) = PUB.front(&argv) else { unreachable!() };
//! assert_eq!((name, rest.len()), ("read", 2));
//! ```
//!
//! # Why this crate?
//!
//! The pub* command-line rules fix the surface every program shows: the
//! option spellings, help on stdout with examples first, `NAME VERSION`,
//! the `pubcli.describe/1` document that `pubcli check` reads, and one exit
//! table. A general parser gives none of these by itself. Each program would
//! configure it to the same shape 27 times, and a dependency in every
//! program is one more crate to vouch for in `cargo vet`. This crate is that
//! shape once, in one file with no dependencies.
//!
//! It is not the pubcli crate on purpose: publet's programs follow the
//! contract by hand and `pubcli check` verifies them from outside, so a
//! pubcli release never forces a publet release.
//!
//! # Related crates
//!
//! Each was read (its documentation, not a test run) at the version shown,
//! against the surface the rules fix.
//!
//! | Crate | Checked | What it is | Why not here |
//! |---|---|---|---|
//! | [`clap`](https://crates.io/crates/clap) | 4.6.10 | Full-featured parser, derive or builder | Its help, error text and `--version` follow its own layout, there is no `--describe`, and examples-first help and the exit table would still be written here. It also brings `clap_builder`, `clap_lex` and the `anstream` family into every program. |
//! | [`lexopt`](https://crates.io/crates/lexopt) | 0.3.2 | Minimal pedantic tokenizer | Close in spirit, but only splits words: help, `--describe`, suggestions and exit codes would still be written here. |
//! | [`pico-args`](https://crates.io/crates/pico-args) | 0.5.0 | Tiny ad-hoc parser | No list of options to print help or `--describe` from, and unknown options are found only if the program asks. |
//! | [`argh`](https://crates.io/crates/argh) | 0.1.19 | Derive parser after Fuchsia's conventions | Its conventions (help on `--help` only, its own error text) differ from the rules, and it needs proc-macro crates. |
//!
//! # Crate features
//!
//! None. Everything in the crate is always available.
//!
//! # Minimum Rust version
//!
//! This crate requires Rust 1.98 (the workspace's `rust-version`); CI builds
//! it there. The minimum may rise in a release that bumps the minor version,
//! and never in a patch release.
//!
//! # Versioning
//!
//! Versions follow Cargo's convention: below 1.0, a breaking change bumps the
//! minor version (`0.6.x` to `0.7.0`) and anything compatible bumps the
//! patch. Changes are listed in the repository's release notes for the
//! `publet-args` package.

use std::fmt::Write as _;
use std::process::ExitCode;

/// The exit codes of the pub* command-line rules (CLI-03), and no other.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Code {
    /// 0: done, or the check passed.
    Ok = 0,
    /// 1: the answer is no: a violation, findings, the thing asked for failed.
    No = 1,
    /// 2: a bad command line.
    Usage = 2,
    /// 65: an input is there but is not what it must be.
    Data = 65,
    /// 66: an input named, or read from stdin, could not be read or is not there.
    NoInput = 66,
    /// 69: a service could not be reached, or refused.
    Unavailable = 69,
    /// 70: the program's own fault.
    Bug = 70,
    /// 75: a temporary failure, worth trying again.
    Retry = 75,
    /// 77: a permission is missing, or a prompt was needed with no terminal.
    NoPermission = 77,
    /// 78: configuration is missing or wrong.
    Config = 78,
}

impl Code {
    /// The code's name in the table.
    ///
    /// # Examples
    ///
    /// ```
    /// use publet_args::Code;
    ///
    /// assert_eq!(Code::NoInput.name(), "no-input");
    /// assert_eq!(Code::NoInput as u8, 66);
    /// ```
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Code::Ok => "ok",
            Code::No => "no",
            Code::Usage => "usage",
            Code::Data => "data",
            Code::NoInput => "no-input",
            Code::Unavailable => "unavailable",
            Code::Bug => "bug",
            Code::Retry => "retry",
            Code::NoPermission => "no-permission",
            Code::Config => "config",
        }
    }
}

impl From<Code> for ExitCode {
    fn from(code: Code) -> Self {
        ExitCode::from(code as u8)
    }
}

/// Every code in the table, with 130 (interrupted), for `--describe`.
const TABLE: &[(u8, &str)] = &[
    (0, "ok"),
    (1, "no"),
    (2, "usage"),
    (65, "data"),
    (66, "no-input"),
    (69, "unavailable"),
    (70, "bug"),
    (75, "retry"),
    (77, "no-permission"),
    (78, "config"),
    (130, "interrupted"),
];

/// Print `NAME: message` on stderr and return the code to exit with.
///
/// # Examples
///
/// ```no_run
/// use std::process::ExitCode;
/// use publet_args::{Code, fail};
///
/// fn main() -> ExitCode {
///     // Prints "pub-demo: object.cbor: not found" on stderr.
///     fail("pub-demo", Code::NoInput, "object.cbor: not found")
/// }
/// ```
#[must_use]
pub fn fail(name: &str, code: Code, message: impl std::fmt::Display) -> ExitCode {
    eprintln!("{name}: {message}");
    code.into()
}

/// One option of a program or command.
#[derive(Clone, Copy, Debug)]
pub struct Opt {
    /// The long name, without `--`.
    pub long: &'static str,
    /// The short letter, only from the reserved set (`-n` dry-run, `-y` yes, `-o` output).
    pub short: Option<char>,
    /// The metavar when the option takes a value (`FILE`, `DIR`, `CID`).
    pub metavar: Option<&'static str>,
    /// One sentence of help.
    pub help: &'static str,
    /// Whether it may be given more than once.
    pub repeatable: bool,
}

impl Opt {
    /// An option that takes no value.
    ///
    /// # Examples
    ///
    /// ```
    /// use publet_args::Opt;
    ///
    /// const STRICT: Opt = Opt::flag("strict", "refuse warnings");
    /// assert_eq!(STRICT.metavar, None);
    /// ```
    #[must_use]
    pub const fn flag(long: &'static str, help: &'static str) -> Self {
        Opt {
            long,
            short: None,
            metavar: None,
            help,
            repeatable: false,
        }
    }

    /// An option that takes a value.
    ///
    /// # Examples
    ///
    /// ```
    /// use publet_args::Opt;
    ///
    /// const ALG: Opt = Opt::value("alg", "ALG", "the hash algorithm");
    /// assert_eq!(ALG.metavar, Some("ALG"));
    /// ```
    #[must_use]
    pub const fn value(long: &'static str, metavar: &'static str, help: &'static str) -> Self {
        Opt {
            long,
            short: None,
            metavar: Some(metavar),
            help,
            repeatable: false,
        }
    }

    /// The same option, repeatable.
    ///
    /// # Examples
    ///
    /// ```
    /// use publet_args::Opt;
    ///
    /// const TAG: Opt = Opt::value("tag", "TAG", "a tag to add").many();
    /// assert!(TAG.repeatable);
    /// ```
    #[must_use]
    pub const fn many(self) -> Self {
        Opt {
            repeatable: true,
            ..self
        }
    }

    /// The same option, with its reserved short letter.
    ///
    /// # Examples
    ///
    /// ```
    /// use publet_args::Opt;
    ///
    /// const OUTPUT: Opt = Opt::value("output", "FILE", "where to write").short('o');
    /// assert_eq!(OUTPUT.short, Some('o'));
    /// ```
    #[must_use]
    pub const fn short(self, letter: char) -> Self {
        Opt {
            short: Some(letter),
            ..self
        }
    }
}

/// A program's positional operands: only its main object (CLI-06).
#[derive(Clone, Copy, Debug)]
pub struct Operands {
    /// What one operand is (`CID`, `FILE`).
    pub metavar: &'static str,
    /// One sentence of help.
    pub help: &'static str,
    /// Whether more than one may be given.
    pub many: bool,
}

/// What a command writes (CLI-07).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Writes {
    /// Files it owns: `--check` changes nothing.
    Local,
    /// Remote state: `--dry-run` and `--yes`.
    Remote,
}

impl Writes {
    fn word(self) -> &'static str {
        match self {
            Writes::Local => "local",
            Writes::Remote => "remote",
        }
    }
}

/// A command of a program that has commands (`pub-store add`).
#[derive(Clone, Copy, Debug)]
pub struct Cmd {
    /// Its name, kebab-case.
    pub name: &'static str,
    /// One sentence of help.
    pub help: &'static str,
    /// Its own options, besides the program's.
    pub options: &'static [Opt],
    /// Its operands, if any.
    pub operands: Option<Operands>,
    /// What it writes, if anything.
    pub writes: Option<Writes>,
}

/// A program's command line.
#[derive(Clone, Copy, Debug)]
pub struct Program {
    /// Its name, as typed.
    pub name: &'static str,
    /// Its version, usually `env!("CARGO_PKG_VERSION")`.
    pub version: &'static str,
    /// One sentence saying what it does.
    pub summary: &'static str,
    /// Usage lines, after the name.
    pub usage: &'static [&'static str],
    /// Examples, shown first in help.
    pub examples: &'static [&'static str],
    /// Its options (for every command, when it has commands).
    pub options: &'static [Opt],
    /// Its operands, when it has no commands.
    pub operands: Option<Operands>,
    /// Its commands, empty for a program that is one command.
    pub commands: &'static [Cmd],
    /// What it writes, when it has no commands.
    pub writes: Option<Writes>,
}

/// The common options, accepted by every program before or after anything else.
const COMMON: &[Opt] = &[
    Opt {
        long: "help",
        short: Some('h'),
        metavar: None,
        help: "print this help and exit",
        repeatable: false,
    },
    Opt {
        long: "version",
        short: Some('V'),
        metavar: None,
        help: "print the version and exit",
        repeatable: false,
    },
    Opt {
        long: "quiet",
        short: Some('q'),
        metavar: None,
        help: "print errors only",
        repeatable: false,
    },
    Opt {
        long: "verbose",
        short: Some('v'),
        metavar: None,
        help: "say more",
        repeatable: true,
    },
    Opt {
        long: "debug",
        short: Some('d'),
        metavar: None,
        help: "print everything",
        repeatable: false,
    },
    Opt {
        long: "no-input",
        short: None,
        metavar: None,
        help: "never prompt",
        repeatable: false,
    },
    Opt {
        long: "no-color",
        short: None,
        metavar: None,
        help: "no colour",
        repeatable: false,
    },
    Opt {
        long: "describe",
        short: None,
        metavar: None,
        help: "print the program's options as JSON and exit",
        repeatable: false,
    },
];

/// What [`Program::parse`] read.
#[derive(Clone, Debug, Default)]
pub struct Args {
    /// The command, for a program that has commands.
    pub command: Option<&'static str>,
    given: Vec<(&'static str, Option<String>)>,
    /// The operands, in order.
    pub operands: Vec<String>,
    /// 0 quiet, 1 normal, 2 verbose and more, 4 debug.
    pub verbosity: u8,
    /// `--no-input`.
    pub no_input: bool,
    /// `--no-color`.
    pub no_color: bool,
}

impl Args {
    /// Whether the flag `long` was given.
    ///
    /// # Examples
    ///
    /// ```
    /// # use publet_args::{Opt, Operands, Program};
    /// # const PROGRAM: Program = Program {
    /// #     name: "pub-demo",
    /// #     version: "1.0.0",
    /// #     summary: "Show how a publet program behaves.",
    /// #     usage: &["pub-demo [--alg=ALG] [--tag=TAG]... FILE"],
    /// #     examples: &["pub-demo --alg=sha2-256 object.cbor"],
    /// #     options: &[
    /// #         Opt::value("alg", "ALG", "the hash algorithm"),
    /// #         Opt::flag("strict", "refuse warnings"),
    /// #         Opt::value("tag", "TAG", "a tag to add").many(),
    /// #     ],
    /// #     operands: Some(Operands { metavar: "FILE", help: "the object", many: false }),
    /// #     commands: &[],
    /// #     writes: None,
    /// # };
    /// # let words = |w: &[&str]| w.iter().map(|s| s.to_string()).collect::<Vec<_>>();
    /// let args = PROGRAM.parse_from(words(&["--strict", "object.cbor"])).unwrap();
    /// assert!(args.flag("strict"));
    /// ```
    #[must_use]
    pub fn flag(&self, long: &str) -> bool {
        self.given.iter().any(|(k, _)| *k == long)
    }

    /// The last value given for `long`.
    ///
    /// # Examples
    ///
    /// ```
    /// # use publet_args::{Opt, Operands, Program};
    /// # const PROGRAM: Program = Program {
    /// #     name: "pub-demo",
    /// #     version: "1.0.0",
    /// #     summary: "Show how a publet program behaves.",
    /// #     usage: &["pub-demo [--alg=ALG] [--tag=TAG]... FILE"],
    /// #     examples: &["pub-demo --alg=sha2-256 object.cbor"],
    /// #     options: &[
    /// #         Opt::value("alg", "ALG", "the hash algorithm"),
    /// #         Opt::flag("strict", "refuse warnings"),
    /// #         Opt::value("tag", "TAG", "a tag to add").many(),
    /// #     ],
    /// #     operands: Some(Operands { metavar: "FILE", help: "the object", many: false }),
    /// #     commands: &[],
    /// #     writes: None,
    /// # };
    /// # let words = |w: &[&str]| w.iter().map(|s| s.to_string()).collect::<Vec<_>>();
    /// let args = PROGRAM.parse_from(words(&["--alg", "sha2-384", "object.cbor"])).unwrap();
    /// assert_eq!(args.value("alg"), Some("sha2-384"));
    /// assert_eq!(args.value("tag"), None);
    /// ```
    #[must_use]
    pub fn value(&self, long: &str) -> Option<&str> {
        self.given
            .iter()
            .rev()
            .find(|(k, _)| *k == long)
            .and_then(|(_, v)| v.as_deref())
    }

    /// Every value given for `long`, in order.
    ///
    /// # Examples
    ///
    /// ```
    /// # use publet_args::{Opt, Operands, Program};
    /// # const PROGRAM: Program = Program {
    /// #     name: "pub-demo",
    /// #     version: "1.0.0",
    /// #     summary: "Show how a publet program behaves.",
    /// #     usage: &["pub-demo [--alg=ALG] [--tag=TAG]... FILE"],
    /// #     examples: &["pub-demo --alg=sha2-256 object.cbor"],
    /// #     options: &[
    /// #         Opt::value("alg", "ALG", "the hash algorithm"),
    /// #         Opt::flag("strict", "refuse warnings"),
    /// #         Opt::value("tag", "TAG", "a tag to add").many(),
    /// #     ],
    /// #     operands: Some(Operands { metavar: "FILE", help: "the object", many: false }),
    /// #     commands: &[],
    /// #     writes: None,
    /// # };
    /// # let words = |w: &[&str]| w.iter().map(|s| s.to_string()).collect::<Vec<_>>();
    /// let args = PROGRAM.parse_from(words(&["--tag=a", "--tag", "b", "object.cbor"])).unwrap();
    /// assert_eq!(args.values("tag"), ["a", "b"]);
    /// ```
    #[must_use]
    pub fn values(&self, long: &str) -> Vec<&str> {
        self.given
            .iter()
            .filter(|(k, _)| *k == long)
            .filter_map(|(_, v)| v.as_deref())
            .collect()
    }

    /// The options given, in order, as (name, value): for a program whose
    /// meaning depends on the order of its options.
    ///
    /// # Examples
    ///
    /// ```
    /// # use publet_args::{Opt, Operands, Program};
    /// # const PROGRAM: Program = Program {
    /// #     name: "pub-demo",
    /// #     version: "1.0.0",
    /// #     summary: "Show how a publet program behaves.",
    /// #     usage: &["pub-demo [--alg=ALG] [--tag=TAG]... FILE"],
    /// #     examples: &["pub-demo --alg=sha2-256 object.cbor"],
    /// #     options: &[
    /// #         Opt::value("alg", "ALG", "the hash algorithm"),
    /// #         Opt::flag("strict", "refuse warnings"),
    /// #         Opt::value("tag", "TAG", "a tag to add").many(),
    /// #     ],
    /// #     operands: Some(Operands { metavar: "FILE", help: "the object", many: false }),
    /// #     commands: &[],
    /// #     writes: None,
    /// # };
    /// # let words = |w: &[&str]| w.iter().map(|s| s.to_string()).collect::<Vec<_>>();
    /// let args = PROGRAM.parse_from(words(&["--strict", "--alg=sha2-256", "x.cbor"])).unwrap();
    /// assert_eq!(args.given().len(), 2);
    /// ```
    #[must_use]
    pub fn given(&self) -> &[(&'static str, Option<String>)] {
        &self.given
    }
}

/// Edit distance, for "did you mean".
fn distance(a: &str, b: &str) -> usize {
    let b: Vec<char> = b.chars().collect();
    let mut row: Vec<usize> = (0..=b.len()).collect();
    for (i, ca) in a.chars().enumerate() {
        let mut next = Vec::with_capacity(row.len());
        next.push(i + 1);
        for (j, cb) in b.iter().enumerate() {
            let diagonal = row.get(j).copied().unwrap_or(usize::MAX) + usize::from(ca != *cb);
            let above = row
                .get(j + 1)
                .copied()
                .unwrap_or(usize::MAX)
                .saturating_add(1);
            let left = next.last().copied().unwrap_or(usize::MAX).saturating_add(1);
            next.push(diagonal.min(above).min(left));
        }
        row = next;
    }
    row.last().copied().unwrap_or(0)
}

fn closest<'a>(word: &str, choices: impl Iterator<Item = &'a str>) -> Option<&'a str> {
    choices
        .map(|c| (distance(word, c), c))
        .filter(|(d, c)| *d <= if c.len() >= 9 { 3 } else { 2 })
        .min_by_key(|(d, _)| *d)
        .map(|(_, c)| c)
}

fn json_str(s: &str) -> String {
    let mut out = String::from("\"");
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            c if (c as u32) < 0x20 => {
                let _ = write!(out, "\\u{:04x}", c as u32);
            }
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

fn opt_json(o: &Opt) -> String {
    let mut flags = Vec::new();
    if let Some(s) = o.short {
        flags.push(json_str(&format!("-{s}")));
    }
    flags.push(json_str(&format!("--{}", o.long)));
    format!(
        "{{\"flags\": [{}], \"metavar\": {}, \"takes_value\": {}, \"repeatable\": {}, \"required\": false, \"help\": {}}}",
        flags.join(", "),
        o.metavar.map_or_else(|| "null".to_owned(), json_str),
        o.metavar.is_some(),
        o.repeatable,
        json_str(o.help)
    )
}

fn operands_json(o: Option<Operands>) -> String {
    o.map_or_else(
        || "[]".to_owned(),
        |o| {
            format!(
                "[{{\"name\": {}, \"metavar\": {}, \"optional\": true, \"repeatable\": {}, \"help\": {}}}]",
                json_str(&o.metavar.to_lowercase()),
                json_str(o.metavar),
                o.many,
                json_str(o.help)
            )
        },
    )
}

fn write_options(writes: Option<Writes>) -> Vec<Opt> {
    match writes {
        None => Vec::new(),
        Some(Writes::Local) => vec![Opt::flag(
            "check",
            "change nothing; exit 1 if something would change",
        )],
        Some(Writes::Remote) => vec![
            Opt::flag("dry-run", "show what would change, and change nothing").short('n'),
            Opt::flag("yes", "go ahead without asking").short('y'),
        ],
    }
}

impl Program {
    fn all_options(&self, cmd: Option<&Cmd>) -> Vec<Opt> {
        let mut all: Vec<Opt> = COMMON.to_vec();
        all.extend_from_slice(self.options);
        match cmd {
            Some(c) => {
                all.extend_from_slice(c.options);
                all.extend(write_options(c.writes));
            }
            None => all.extend(write_options(self.writes)),
        }
        all
    }

    /// The `pubcli.describe/1` document.
    ///
    /// # Examples
    ///
    /// ```
    /// # use publet_args::{Opt, Operands, Program};
    /// # const PROGRAM: Program = Program {
    /// #     name: "pub-demo",
    /// #     version: "1.0.0",
    /// #     summary: "Show how a publet program behaves.",
    /// #     usage: &["pub-demo [--alg=ALG] [--tag=TAG]... FILE"],
    /// #     examples: &["pub-demo --alg=sha2-256 object.cbor"],
    /// #     options: &[
    /// #         Opt::value("alg", "ALG", "the hash algorithm"),
    /// #         Opt::flag("strict", "refuse warnings"),
    /// #         Opt::value("tag", "TAG", "a tag to add").many(),
    /// #     ],
    /// #     operands: Some(Operands { metavar: "FILE", help: "the object", many: false }),
    /// #     commands: &[],
    /// #     writes: None,
    /// # };
    /// # let words = |w: &[&str]| w.iter().map(|s| s.to_string()).collect::<Vec<_>>();
    /// let doc = PROGRAM.describe();
    /// assert!(doc.contains("\"pubcli.describe/1\""));
    /// assert!(doc.contains("--alg"));
    /// ```
    #[must_use]
    pub fn describe(&self) -> String {
        let mut top: Vec<Opt> = COMMON.to_vec();
        if self.commands.is_empty() {
            top.extend_from_slice(self.options);
            top.extend(write_options(self.writes));
        } else {
            top.extend_from_slice(self.options);
        }
        let options: Vec<String> = top.iter().map(opt_json).collect();
        let commands: Vec<String> = self
            .commands
            .iter()
            .map(|c| {
                let mut own: Vec<Opt> = c.options.to_vec();
                own.extend(write_options(c.writes));
                format!(
                    "{{\"name\": {n}, \"path\": {n}, \"help\": {h}, \"writes\": {w}, \"json\": false, \"options\": [{o}], \"operands\": {p}, \"variables\": [], \"examples\": [], \"commands\": []}}",
                    n = json_str(c.name),
                    h = json_str(c.help),
                    w = c.writes.map_or_else(|| "false".to_owned(), |w| json_str(w.word())),
                    o = own.iter().map(opt_json).collect::<Vec<_>>().join(", "),
                    p = operands_json(c.operands),
                )
            })
            .collect();
        let codes: Vec<String> = TABLE
            .iter()
            .map(|(c, n)| format!("{{\"code\": {c}, \"name\": {}}}", json_str(n)))
            .collect();
        format!(
            "{{\"schema\": \"pubcli.describe/1\", \"program\": {}, \"version\": {}, \"summary\": {}, \"options\": [{}], \"operands\": {}, \"writes\": {}, \"variables\": [{{\"name\": \"PUB_VERBOSITY\", \"help\": \"quiet, normal, verbose or debug; -q, -v and -d win over it\"}}], \"exit_codes\": [{}], \"commands\": [{}]}}",
            json_str(self.name),
            json_str(self.version),
            json_str(self.summary),
            options.join(", "),
            operands_json(self.operands),
            self.writes
                .map_or_else(|| "false".to_owned(), |w| json_str(w.word())),
            codes.join(", "),
            commands.join(", ")
        )
    }

    /// The help text, for the program or one of its commands.
    ///
    /// # Examples
    ///
    /// ```
    /// # use publet_args::{Opt, Operands, Program};
    /// # const PROGRAM: Program = Program {
    /// #     name: "pub-demo",
    /// #     version: "1.0.0",
    /// #     summary: "Show how a publet program behaves.",
    /// #     usage: &["pub-demo [--alg=ALG] [--tag=TAG]... FILE"],
    /// #     examples: &["pub-demo --alg=sha2-256 object.cbor"],
    /// #     options: &[
    /// #         Opt::value("alg", "ALG", "the hash algorithm"),
    /// #         Opt::flag("strict", "refuse warnings"),
    /// #         Opt::value("tag", "TAG", "a tag to add").many(),
    /// #     ],
    /// #     operands: Some(Operands { metavar: "FILE", help: "the object", many: false }),
    /// #     commands: &[],
    /// #     writes: None,
    /// # };
    /// # let words = |w: &[&str]| w.iter().map(|s| s.to_string()).collect::<Vec<_>>();
    /// let help = PROGRAM.help(None);
    /// assert!(help.contains("pub-demo --alg=sha2-256 object.cbor"));
    /// assert!(help.contains("--alg"));
    /// ```
    #[must_use]
    pub fn help(&self, cmd: Option<&Cmd>) -> String {
        let mut out = String::new();
        let _ = writeln!(out, "{}", cmd.map_or(self.summary, |c| c.help));
        if cmd.is_none() && !self.examples.is_empty() {
            let _ = writeln!(out, "\nExamples:");
            for e in self.examples {
                let _ = writeln!(out, "  {e}");
            }
        }
        let _ = writeln!(out, "\nUsage:");
        match cmd {
            Some(c) => {
                let operand = c.operands.map_or(String::new(), |o| {
                    format!(" [{}{}]", o.metavar, if o.many { "..." } else { "" })
                });
                let _ = writeln!(out, "  {} {} [OPTIONS]{operand}", self.name, c.name);
            }
            None => {
                for u in self.usage {
                    let _ = writeln!(out, "  {u}");
                }
            }
        }
        if cmd.is_none() && !self.commands.is_empty() {
            let _ = writeln!(out, "\nCommands:");
            for c in self.commands {
                let _ = writeln!(out, "  {:<14} {}", c.name, c.help);
            }
        }
        let _ = writeln!(out, "\nOptions:");
        for o in self.all_options(cmd) {
            let flags = match (o.short, o.metavar) {
                (Some(s), Some(m)) => format!("-{s}, --{} {m}", o.long),
                (Some(s), None) => format!("-{s}, --{}", o.long),
                (None, Some(m)) => format!("    --{} {m}", o.long),
                (None, None) => format!("    --{}", o.long),
            };
            let _ = writeln!(out, "  {flags:<26} {}", o.help);
        }
        let _ = writeln!(
            out,
            "\nExit codes: 0 ok, 1 no, 2 usage, 65 data, 66 no input, 69 unavailable, 70 bug, 75 retry, 77 no permission, 78 config, 130 interrupted."
        );
        out
    }

    fn usage_error(&self, cmd: Option<&Cmd>, message: &str, hint: Option<String>) -> ExitCode {
        eprintln!("{}: {message}", self.name);
        match hint {
            Some(h) => eprintln!("hint: {h}"),
            None => eprintln!(
                "hint: run `{}{} --help` for help",
                self.name,
                cmd.map_or(String::new(), |c| format!(" {}", c.name))
            ),
        }
        Code::Usage.into()
    }

    /// Set the panic hook ([`on_panic`]) and parse the process's arguments:
    /// the first line of a program's `main`.
    ///
    /// # Errors
    ///
    /// As [`Program::parse`].
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # use publet_args::{Opt, Operands, Program};
    /// # const PROGRAM: Program = Program {
    /// #     name: "pub-demo",
    /// #     version: "1.0.0",
    /// #     summary: "Show how a publet program behaves.",
    /// #     usage: &["pub-demo [--alg=ALG] [--tag=TAG]... FILE"],
    /// #     examples: &["pub-demo --alg=sha2-256 object.cbor"],
    /// #     options: &[
    /// #         Opt::value("alg", "ALG", "the hash algorithm"),
    /// #         Opt::flag("strict", "refuse warnings"),
    /// #         Opt::value("tag", "TAG", "a tag to add").many(),
    /// #     ],
    /// #     operands: Some(Operands { metavar: "FILE", help: "the object", many: false }),
    /// #     commands: &[],
    /// #     writes: None,
    /// # };
    /// # let words = |w: &[&str]| w.iter().map(|s| s.to_string()).collect::<Vec<_>>();
    /// # fn main() -> std::process::ExitCode {
    /// let args = match PROGRAM.start() {
    ///     Ok(args) => args,
    ///     Err(code) => return code,
    /// };
    /// # let _ = args;
    /// # std::process::ExitCode::SUCCESS
    /// # }
    /// ```
    pub fn start(&self) -> Result<Args, ExitCode> {
        on_panic(self.name);
        self.parse()
    }

    /// Print `NAME: message` on stderr and return the code to exit with.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # use publet_args::{Opt, Operands, Program};
    /// # const PROGRAM: Program = Program {
    /// #     name: "pub-demo",
    /// #     version: "1.0.0",
    /// #     summary: "Show how a publet program behaves.",
    /// #     usage: &["pub-demo [--alg=ALG] [--tag=TAG]... FILE"],
    /// #     examples: &["pub-demo --alg=sha2-256 object.cbor"],
    /// #     options: &[
    /// #         Opt::value("alg", "ALG", "the hash algorithm"),
    /// #         Opt::flag("strict", "refuse warnings"),
    /// #         Opt::value("tag", "TAG", "a tag to add").many(),
    /// #     ],
    /// #     operands: Some(Operands { metavar: "FILE", help: "the object", many: false }),
    /// #     commands: &[],
    /// #     writes: None,
    /// # };
    /// # let words = |w: &[&str]| w.iter().map(|s| s.to_string()).collect::<Vec<_>>();
    /// # fn main() -> std::process::ExitCode {
    /// use publet_args::Code;
    ///
    /// // Prints "pub-demo: the corpus is not valid" on stderr.
    /// PROGRAM.fail(Code::Data, "the corpus is not valid")
    /// # }
    /// ```
    #[must_use]
    pub fn fail(&self, code: Code, message: impl std::fmt::Display) -> ExitCode {
        fail(self.name, code, message)
    }

    /// Parse the process's arguments.
    ///
    /// # Errors
    ///
    /// The exit code to end with: 0 after help, `--version` or `--describe`,
    /// 2 after a usage error, both already printed.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # use publet_args::{Opt, Operands, Program};
    /// # const PROGRAM: Program = Program {
    /// #     name: "pub-demo",
    /// #     version: "1.0.0",
    /// #     summary: "Show how a publet program behaves.",
    /// #     usage: &["pub-demo [--alg=ALG] [--tag=TAG]... FILE"],
    /// #     examples: &["pub-demo --alg=sha2-256 object.cbor"],
    /// #     options: &[
    /// #         Opt::value("alg", "ALG", "the hash algorithm"),
    /// #         Opt::flag("strict", "refuse warnings"),
    /// #         Opt::value("tag", "TAG", "a tag to add").many(),
    /// #     ],
    /// #     operands: Some(Operands { metavar: "FILE", help: "the object", many: false }),
    /// #     commands: &[],
    /// #     writes: None,
    /// # };
    /// # let words = |w: &[&str]| w.iter().map(|s| s.to_string()).collect::<Vec<_>>();
    /// # fn main() -> std::process::ExitCode {
    /// let args = match PROGRAM.parse() {
    ///     Ok(args) => args,
    ///     Err(code) => return code,
    /// };
    /// # let _ = args;
    /// # std::process::ExitCode::SUCCESS
    /// # }
    /// ```
    pub fn parse(&self) -> Result<Args, ExitCode> {
        self.parse_from(std::env::args().skip(1))
    }

    /// Parse the given arguments (without the program's name).
    ///
    /// # Errors
    ///
    /// As [`Program::parse`].
    ///
    /// # Examples
    ///
    /// ```
    /// # use publet_args::{Opt, Operands, Program};
    /// # const PROGRAM: Program = Program {
    /// #     name: "pub-demo",
    /// #     version: "1.0.0",
    /// #     summary: "Show how a publet program behaves.",
    /// #     usage: &["pub-demo [--alg=ALG] [--tag=TAG]... FILE"],
    /// #     examples: &["pub-demo --alg=sha2-256 object.cbor"],
    /// #     options: &[
    /// #         Opt::value("alg", "ALG", "the hash algorithm"),
    /// #         Opt::flag("strict", "refuse warnings"),
    /// #         Opt::value("tag", "TAG", "a tag to add").many(),
    /// #     ],
    /// #     operands: Some(Operands { metavar: "FILE", help: "the object", many: false }),
    /// #     commands: &[],
    /// #     writes: None,
    /// # };
    /// # let words = |w: &[&str]| w.iter().map(|s| s.to_string()).collect::<Vec<_>>();
    /// let args = PROGRAM.parse_from(words(&["--alg=sha2-384", "object.cbor"])).unwrap();
    /// assert_eq!(args.operands, ["object.cbor"]);
    ///
    /// // An unknown option is a usage error (exit 2), printed on stderr.
    /// assert!(PROGRAM.parse_from(words(&["--algo=x", "object.cbor"])).is_err());
    /// ```
    pub fn parse_from(&self, argv: impl IntoIterator<Item = String>) -> Result<Args, ExitCode> {
        let argv: Vec<String> = argv.into_iter().collect();
        let help = self.early(&argv)?;
        let cmd = self.command(&argv)?;
        if help {
            print!("{}", self.help(cmd));
            return Err(Code::Ok.into());
        }
        let mut reading = Reading {
            args: Args {
                command: cmd.map(|c| c.name),
                ..Args::default()
            },
            ..Reading::default()
        };
        let known = self.all_options(cmd);
        let mut words = argv.into_iter();
        while let Some(word) = words.next() {
            self.word(cmd, &known, &mut reading, word, &mut words)?;
        }
        if !self.commands.is_empty() && cmd.is_none() {
            return Err(self.usage_error(None, "name a command", None));
        }
        self.finish(cmd, reading)
    }

    /// `--describe`, `--version` and `--help` win wherever they are, unless after `--`.
    fn early(&self, argv: &[String]) -> Result<bool, ExitCode> {
        let mut help = false;
        for a in argv.iter().take_while(|a| *a != "--") {
            match a.as_str() {
                "--describe" => {
                    println!("{}", self.describe());
                    return Err(Code::Ok.into());
                }
                "--version" | "-V" => {
                    println!("{} {}", self.name, self.version);
                    return Err(Code::Ok.into());
                }
                "--help" | "-h" => help = true,
                _ => {}
            }
        }
        Ok(help)
    }

    /// The command, for a program that has commands: the first word that is
    /// not an option or an option's value.
    fn command(&self, argv: &[String]) -> Result<Option<&Cmd>, ExitCode> {
        if self.commands.is_empty() {
            return Ok(None);
        }
        let mut words = argv.iter();
        while let Some(word) = words.next() {
            if word == "--" {
                return Ok(None);
            }
            if word.starts_with('-') {
                let takes_value = !word.contains('=')
                    && self
                        .options
                        .iter()
                        .any(|o| o.metavar.is_some() && word.strip_prefix("--") == Some(o.long));
                if takes_value {
                    words.next();
                }
                continue;
            }
            if let Some(c) = self.commands.iter().find(|c| c.name == word) {
                return Ok(Some(c));
            }
            let hint = closest(word, self.commands.iter().map(|c| c.name))
                .map(|c| format!("did you mean '{c}'?"));
            return Err(self.usage_error(None, &format!("unknown command '{word}'"), hint));
        }
        Ok(None)
    }

    fn word(
        &self,
        cmd: Option<&Cmd>,
        known: &[Opt],
        reading: &mut Reading,
        word: String,
        rest: &mut impl Iterator<Item = String>,
    ) -> Result<(), ExitCode> {
        if reading.place == Place::Operands || !word.starts_with('-') || word == "-" {
            if cmd.is_some() && reading.place == Place::Start {
                reading.place = Place::Options;
            } else {
                reading.args.operands.push(word);
            }
            return Ok(());
        }
        if word == "--" {
            reading.place = Place::Operands;
            return Ok(());
        }
        let (opt, inline) = if let Some(long) = word.strip_prefix("--") {
            let (name, value) = match long.split_once('=') {
                Some((n, v)) => (n, Some(v.to_owned())),
                None => (long, None),
            };
            (known.iter().find(|o| o.long == name), value)
        } else {
            let letters: Vec<char> = word.chars().skip(1).collect();
            if let [letter] = letters.as_slice() {
                (known.iter().find(|o| o.short == Some(*letter)), None)
            } else if letters.iter().all(|c| *c == 'v') {
                reading.verbose = reading
                    .verbose
                    .saturating_add(u8::try_from(letters.len()).unwrap_or(u8::MAX));
                return Ok(());
            } else {
                (None, None)
            }
        };
        let Some(opt) = opt else {
            let name = word.split('=').next().unwrap_or(&word);
            let hint = closest(name.trim_start_matches('-'), known.iter().map(|o| o.long))
                .map(|c| format!("did you mean --{c}?"));
            return Err(self.usage_error(cmd, &format!("unknown option {name}"), hint));
        };
        let value = match (opt.metavar, inline) {
            (Some(_), Some(v)) => Some(v),
            (Some(m), None) => match rest.next() {
                Some(v) => Some(v),
                None => {
                    return Err(self.usage_error(
                        cmd,
                        &format!("--{} takes a {m}", opt.long),
                        None,
                    ));
                }
            },
            (None, Some(_)) => {
                return Err(self.usage_error(cmd, &format!("--{} takes no value", opt.long), None));
            }
            (None, None) => None,
        };
        match opt.long {
            "quiet" => reading.quiet = true,
            "verbose" => reading.verbose = reading.verbose.saturating_add(1),
            "debug" => reading.debug = true,
            "no-input" => reading.args.no_input = true,
            "no-color" => reading.args.no_color = true,
            _ if opt.metavar.is_none() && reading.args.flag(opt.long) => {}
            _ => reading.args.given.push((opt.long, value)),
        }
        Ok(())
    }

    fn finish(&self, cmd: Option<&Cmd>, reading: Reading) -> Result<Args, ExitCode> {
        let Reading {
            mut args,
            quiet,
            verbose,
            debug,
            ..
        } = reading;
        if quiet && (verbose > 0 || debug) {
            return Err(self.usage_error(cmd, "-q cannot go with -v or -d", None));
        }
        let operands = cmd.map_or(self.operands, |c| c.operands);
        if let Some(first) = args.operands.first() {
            match operands {
                None => {
                    return Err(self.usage_error(
                        cmd,
                        &format!("unexpected argument '{first}'"),
                        None,
                    ));
                }
                Some(o) if !o.many && args.operands.len() > 1 => {
                    return Err(self.usage_error(cmd, &format!("one {} only", o.metavar), None));
                }
                Some(_) => {}
            }
        }
        args.verbosity = if debug {
            4
        } else if verbose > 0 {
            verbose.saturating_add(1).min(3)
        } else if quiet {
            0
        } else {
            match std::env::var("PUB_VERBOSITY").unwrap_or_default().trim() {
                "quiet" => 0,
                "verbose" => 2,
                "debug" => 4,
                _ => 1,
            }
        };
        Ok(args)
    }
}

/// What [`Program::front`] found on a command line whose commands read
/// their own options.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Front {
    /// A command of the program, and the words after it, for it to read.
    Command {
        /// The command's name.
        name: &'static str,
        /// The words after it, untouched.
        rest: Vec<String>,
        /// 0 quiet, 1 normal, 2 verbose and more, 4 debug, from the common
        /// options given before the command.
        verbosity: u8,
    },
    /// A word that is not one of the program's commands: the caller says
    /// so with [`Program::unknown_command`], after anything it must check
    /// first.
    Unknown(String),
}

impl Program {
    /// The front of a program whose commands read their own options (a
    /// porcelain that dispatches). It answers `--describe`, `-V`/`--version`
    /// and help for the program. `-h`/`--help` after a command prints that
    /// command's help. The common options before the command are read and
    /// dropped. No command at all prints the help on stderr and exits 2.
    ///
    /// # Errors
    ///
    /// The exit code to end with, everything already printed.
    ///
    /// # Examples
    ///
    /// ```
    /// use publet_args::{Cmd, Front, Program};
    ///
    /// const PUB: Program = Program {
    ///     name: "pub",
    ///     version: "1.0.0",
    ///     summary: "Read and write publets.",
    ///     usage: &["pub COMMAND ..."],
    ///     examples: &["pub read CID"],
    ///     options: &[],
    ///     operands: None,
    ///     commands: &[Cmd { name: "read", help: "print an object", options: &[], operands: None, writes: None }],
    ///     writes: None,
    /// };
    ///
    /// let argv: Vec<String> = ["-v", "read", "CID"].map(String::from).to_vec();
    /// match PUB.front(&argv) {
    ///     Ok(Front::Command { name, rest, .. }) => {
    ///         assert_eq!(name, "read");
    ///         assert_eq!(rest, ["CID"]);
    ///     }
    ///     _ => unreachable!(),
    /// }
    /// ```
    pub fn front(&self, argv: &[String]) -> Result<Front, ExitCode> {
        let mut words = argv.iter();
        let mut reading = Reading::default();
        while let Some(word) = words.next() {
            match word.as_str() {
                "--describe" => {
                    println!("{}", self.describe());
                    return Err(Code::Ok.into());
                }
                "-V" | "--version" => {
                    println!("{} {}", self.name, self.version);
                    return Err(Code::Ok.into());
                }
                "-h" | "--help" | "help" => {
                    let topic = words
                        .next()
                        .and_then(|w| self.commands.iter().find(|c| c.name == w));
                    print!("{}", self.help(topic));
                    return Err(Code::Ok.into());
                }
                "-q" | "--quiet" => reading.quiet = true,
                "-d" | "--debug" => reading.debug = true,
                "--no-input" | "--no-color" => {}
                w if w.starts_with("-v") && w.chars().skip(1).all(|c| c == 'v') => {
                    let count = u8::try_from(w.len().saturating_sub(1)).unwrap_or(u8::MAX);
                    reading.verbose = reading.verbose.saturating_add(count);
                }
                "--verbose" => reading.verbose = reading.verbose.saturating_add(1),
                w if w.starts_with('-') => {
                    let name = w.split('=').next().unwrap_or(w);
                    let hint = closest(name.trim_start_matches('-'), COMMON.iter().map(|o| o.long))
                        .map(|c| format!("did you mean --{c}?"));
                    return Err(self.usage_error(None, &format!("unknown option {name}"), hint));
                }
                w => {
                    let Some(cmd) = self.commands.iter().find(|c| c.name == w) else {
                        return Ok(Front::Unknown(w.to_owned()));
                    };
                    let rest: Vec<String> = words.cloned().collect();
                    if rest
                        .iter()
                        .take_while(|a| *a != "--")
                        .any(|a| a == "-h" || a == "--help")
                    {
                        print!("{}", self.help(Some(cmd)));
                        return Err(Code::Ok.into());
                    }
                    let parsed = self.finish(None, reading)?;
                    return Ok(Front::Command {
                        name: cmd.name,
                        rest,
                        verbosity: parsed.verbosity,
                    });
                }
            }
        }
        eprint!("{}", self.help(None));
        Err(Code::Usage.into())
    }

    /// Say that `word` is not a command, with the nearest one and any more
    /// the caller has to say, and return 2.
    ///
    /// # Examples
    ///
    /// ```
    /// use publet_args::{Cmd, Program};
    ///
    /// const PUB: Program = Program {
    ///     name: "pub",
    ///     version: "1.0.0",
    ///     summary: "Read and write publets.",
    ///     usage: &["pub COMMAND ..."],
    ///     examples: &["pub read CID"],
    ///     options: &[],
    ///     operands: None,
    ///     commands: &[Cmd { name: "read", help: "print an object", options: &[], operands: None, writes: None }],
    ///     writes: None,
    /// };
    ///
    /// // Prints "pub: unknown command 'raed'" and "hint: did you mean 'read'?".
    /// let _code = PUB.unknown_command("raed", "");
    /// ```
    #[must_use]
    pub fn unknown_command(&self, word: &str, more: &str) -> ExitCode {
        eprintln!("{}: unknown command '{word}'", self.name);
        if let Some(c) = closest(word, self.commands.iter().map(|c| c.name)) {
            eprintln!("hint: did you mean '{c}'?");
        }
        if !more.is_empty() {
            eprintln!("{more}");
        }
        Code::Usage.into()
    }
}

/// The state of one parse.
#[derive(Default)]
struct Reading {
    args: Args,
    quiet: bool,
    verbose: u8,
    debug: bool,
    place: Place,
}

/// Where a parse is on the command line.
#[derive(Default, PartialEq, Eq)]
enum Place {
    /// Before the command word, for a program that has commands.
    #[default]
    Start,
    /// Options and operands.
    Options,
    /// After `--`: operands only.
    Operands,
}

/// Make a panic end the program with 70 (the program's own fault) and one
/// line on stderr, instead of Rust's 101, which is not in the table.
///
/// # Examples
///
/// ```no_run
/// use publet_args::on_panic;
///
/// on_panic("pub-demo");
/// // From here a panic prints "pub-demo: internal error, please report: ..."
/// // and exits 70.
/// ```
pub fn on_panic(name: &'static str) {
    std::panic::set_hook(Box::new(move |info| {
        eprintln!("{name}: internal error, please report: {info}");
        std::process::exit(Code::Bug as i32);
    }));
}

/// The README's examples, run as tests without being rendered twice.
#[cfg(doctest)]
#[doc = include_str!("../README.md")]
struct ReadmeDoctests;

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    const P: Program = Program {
        name: "pub-x",
        version: "1.0.0",
        summary: "X.",
        usage: &["pub-x [--dir=DIR] [CID...]"],
        examples: &[],
        options: &[
            Opt::value("dir", "DIR", "the directory"),
            Opt::flag("full", "all of it"),
        ],
        operands: Some(Operands {
            metavar: "CID",
            help: "an object",
            many: true,
        }),
        commands: &[],
        writes: None,
    };

    fn parse(words: &[&str]) -> Result<Args, ExitCode> {
        P.parse_from(words.iter().map(|s| (*s).to_owned()))
    }

    #[test]
    fn both_forms_of_a_value() {
        // covers: publet_args::Program::parse_from, publet_args::Args::value
        assert_eq!(parse(&["--dir=a"]).unwrap().value("dir"), Some("a"));
        assert_eq!(parse(&["--dir", "b", "c"]).unwrap().value("dir"), Some("b"));
        assert_eq!(parse(&["--dir", "b", "c"]).unwrap().operands, vec!["c"]);
    }

    #[test]
    fn no_abbreviations() {
        // covers: publet_args::Program::parse_from
        assert!(parse(&["--di=a"]).is_err());
        assert!(parse(&["--ful"]).is_err());
    }

    #[test]
    fn common_options() {
        // covers: publet_args::Program::parse_from, publet_args::Args::flag
        let a = parse(&["-vv", "--no-input", "--full"]).unwrap();
        assert_eq!(a.verbosity, 3);
        assert!(a.no_input && a.flag("full"));
        assert!(parse(&["-q", "-v"]).is_err());
    }

    #[test]
    fn describe_is_json_shaped() {
        // covers: publet_args::Program::describe
        let d = P.describe();
        assert!(d.starts_with("{\"schema\": \"pubcli.describe/1\""));
        assert!(d.contains("\"--describe\""));
    }

    const FRONT: Program = Program {
        name: "pub-y",
        version: "1.0.0",
        summary: "Y.",
        usage: &["pub-y COMMAND"],
        examples: &[],
        options: &[],
        operands: None,
        commands: &[Cmd {
            name: "read",
            help: "Read.",
            options: &[],
            operands: None,
            writes: None,
        }],
        writes: None,
    };

    fn front(words: &[&str]) -> Result<Front, ExitCode> {
        FRONT.front(&words.iter().map(|s| (*s).to_owned()).collect::<Vec<_>>())
    }

    #[test]
    fn the_front_hands_a_command_its_words() {
        // covers: publet_args::Program::front
        assert_eq!(
            front(&["-v", "read", "--x=1", "y"]).unwrap(),
            Front::Command {
                name: "read",
                rest: vec!["--x=1".to_owned(), "y".to_owned()],
                verbosity: 2
            }
        );
        assert_eq!(front(&["raed"]).unwrap(), Front::Unknown("raed".to_owned()));
        assert!(front(&[]).is_err());
        assert!(front(&["--zz"]).is_err());
        assert!(front(&["read", "--help"]).is_err());
    }

    #[test]
    fn suggestions() {
        // covers: publet_args::closest
        assert_eq!(closest("dri", ["dir", "full"].into_iter()), Some("dir"));
        assert_eq!(closest("zzzzzz", ["dir", "full"].into_iter()), None);
    }

    proptest::proptest! {
        #[test]
        fn any_words_parse_without_panicking(words in proptest::collection::vec(".{0,12}", 0..8)) {
            // covers: publet_args::Program::parse_from, publet_args::Program::front
            let _ = P.parse_from(words.clone());
            let _ = FRONT.front(&words);
        }

        #[test]
        fn both_forms_of_any_value_agree(v in "[^-][^\\x00]{0,16}") {
            // covers: publet_args::Program::parse_from, publet_args::Args::value
            let joined = P.parse_from([format!("--dir={v}")]).unwrap();
            let apart = P.parse_from(["--dir".to_owned(), v.clone()]).unwrap();
            proptest::prop_assert_eq!(joined.value("dir"), Some(v.as_str()));
            proptest::prop_assert_eq!(apart.value("dir"), Some(v.as_str()));
        }
    }
}
