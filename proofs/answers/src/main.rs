//! publet-core's answers to the questions `proofs/Answers.lean` describes.

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::io::{self, BufRead as _, BufWriter, Write as _};

use publet_core::cbor::{Value, decode, encode};
use publet_core::signing_message;

fn unhex(text: &str) -> Vec<u8> {
    (0..text.len() / 2)
        .map(|i| u8::from_str_radix(&text[2 * i..2 * i + 2], 16).expect("hex"))
        .collect()
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().fold(String::new(), |mut out, b| {
        let _ = write!(out, "{b:02x}");
        out
    })
}

/// The head `encode` writes for an item of this major type and argument: the
/// encoded item, less what follows its head.
fn head(major: u8, argument: u64) -> Vec<u8> {
    let n = || usize::try_from(argument).expect("a length to build");
    let (value, rest) = match major {
        0 => (Value::Uint(argument), 0),
        1 => (Value::Nint(argument), 0),
        2 => (Value::Bytes(vec![0; n()]), n()),
        3 => (Value::Text("a".repeat(n())), n()),
        4 => (Value::Array(vec![Value::Null; n()]), n()),
        5 => {
            // Each key is eight digits: a head, the digits, and a null.
            let entries: BTreeMap<_, _> =
                (0..n()).map(|i| (format!("{i:08}"), Value::Null)).collect();
            (Value::Map(entries), 10 * n())
        }
        _ => panic!("the profile has no major type {major} to encode"),
    };
    let mut bytes = encode(&value);
    bytes.truncate(bytes.len() - rest);
    bytes
}

fn answer(question: &str) -> String {
    match *question.split(' ').collect::<Vec<_>>() {
        ["decode", bytes] => match decode(&unhex(bytes)) {
            Ok(Value::Uint(n)) => format!("0 {n}"),
            Ok(Value::Nint(n)) => format!("1 {n}"),
            _ => "no".to_owned(),
        },
        ["head", major, argument] => hex(&head(
            major.parse().expect("a major type"),
            argument.parse().expect("an argument"),
        )),
        ["message", purpose, target] => {
            let purpose = String::from_utf8(unhex(purpose)).expect("a purpose is text");
            signing_message(&purpose, &unhex(target)).map_or_else(|_| "no".to_owned(), |m| hex(&m))
        }
        _ => "what?".to_owned(),
    }
}

fn main() -> io::Result<()> {
    let mut out = BufWriter::new(io::stdout().lock());
    for question in io::stdin().lock().lines() {
        writeln!(out, "{}", answer(&question?))?;
    }
    out.flush()
}
