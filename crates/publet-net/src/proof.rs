//! The answer to a request for a membership proof (Section 14.4), as JSON.
//!
//! Every answer has the `member` asked about, the `finding` (`present` or
//! `absent`), the `size` of the membership and its `root`. One that is present
//! has its `index` among the members in sorted order, and the `path` of hashes
//! from its leaf to the root. One that is absent has the members on either
//! side of where it would be, `before` and `after`, each with its own `index`,
//! `member` and `path`, or `null` where there is none.
//!
//! Hashes are in hexadecimal. The tree is RFC 6962's, over the identifiers.

use publet_algorithms::log::{Hash, to_hex};
use publet_algorithms::membership::Proof;
use serde_json::{Value, json};

/// One side of an absence proof: a member's index, name and path.
type Neighbour = (u64, String, Vec<Hash>);

/// Write `proof` about `member` against `root`, or nothing for a kind of proof
/// that this form has no words for.
pub(crate) fn write(member: &str, proof: &Proof, root: &Hash) -> Option<String> {
    let hexes = |path: &[Hash]| path.iter().map(to_hex).collect::<Vec<_>>();
    let side = |neighbour: &Option<Neighbour>| {
        neighbour.as_ref().map(
            |(index, member, path)| json!({"index": index, "member": member, "path": hexes(path)}),
        )
    };
    let root = to_hex(root);
    let answer = match proof {
        Proof::Present { index, size, path } => json!({
            "member": member, "finding": "present", "size": size, "root": root,
            "index": index, "path": hexes(path),
        }),
        Proof::Absent {
            before,
            after,
            size,
        } => json!({
            "member": member, "finding": "absent", "size": size, "root": root,
            "before": side(before), "after": side(after),
        }),
        _ => return None,
    };
    Some(answer.to_string())
}

/// Read what [`write`] wrote. The `member` and `root` in it are the peer's
/// word, and are not read: the proof is checked against the reader's own.
pub(crate) fn read(bytes: &[u8]) -> Result<Proof, String> {
    let answer: Value = serde_json::from_slice(bytes).map_err(|e| e.to_string())?;
    let size = number(&answer, "size")?;
    match answer.get("finding").and_then(Value::as_str) {
        Some("present") => Ok(Proof::Present {
            index: number(&answer, "index")?,
            size,
            path: path(&answer)?,
        }),
        Some("absent") => Ok(Proof::Absent {
            before: neighbour(&answer, "before")?,
            after: neighbour(&answer, "after")?,
            size,
        }),
        _ => Err("its finding is neither present nor absent".to_owned()),
    }
}

fn number(of: &Value, field: &str) -> Result<u64, String> {
    of.get(field)
        .and_then(Value::as_u64)
        .ok_or_else(|| format!("no number in {field}"))
}

fn path(of: &Value) -> Result<Vec<Hash>, String> {
    of.get("path")
        .and_then(Value::as_array)
        .and_then(|path| path.iter().map(hash).collect())
        .ok_or_else(|| "no list of hashes in path".to_owned())
}

fn neighbour(answer: &Value, field: &str) -> Result<Option<Neighbour>, String> {
    let Some(side) = answer.get(field).filter(|side| !side.is_null()) else {
        return Ok(None);
    };
    let member = side
        .get("member")
        .and_then(Value::as_str)
        .ok_or_else(|| format!("no member in {field}"))?;
    Ok(Some((
        number(side, "index")?,
        member.to_owned(),
        path(side)?,
    )))
}

/// The hash that 64 hexadecimal digits write.
fn hash(digits: &Value) -> Option<Hash> {
    let digits = digits.as_str().filter(|d| d.len() == 64)?;
    let mut hash = [0; 32];
    for (at, byte) in hash.iter_mut().enumerate() {
        // `from_str_radix` takes a sign, which is no digit.
        let pair = digits.get(2 * at..2 * at + 2)?;
        *byte = u8::from_str_radix(pair, 16)
            .ok()
            .filter(|_| !pair.starts_with('+'))?;
    }
    Some(hash)
}

#[cfg(test)]
mod tests {
    use super::*;
    use publet_algorithms::membership::{Membership, verify};

    #[test]
    fn what_was_written_is_read_and_holds() {
        for count in 0..6 {
            let members = Membership::new((0..count).map(|n| format!("m{}", 2 * n + 1)));
            let root = members.root();
            for asked in 0..=2 * count {
                let asked = format!("m{asked}");
                let proof = members.prove(&asked);
                let written = write(&asked, &proof, &root).unwrap();
                let read = read(written.as_bytes()).unwrap();
                assert_eq!(read, proof);
                assert!(verify(&asked, &read, &root), "{written}");
            }
        }
    }

    #[test]
    fn what_is_no_proof_is_refused() {
        let signed = format!("+1{}", "0".repeat(62));
        for (answer, reason) in [
            ("not json".to_owned(), "expected"),
            (r#"{"size":1}"#.to_owned(), "finding"),
            (
                r#"{"finding":"present","index":0,"path":[]}"#.to_owned(),
                "size",
            ),
            (
                r#"{"finding":"present","size":1,"path":[]}"#.to_owned(),
                "index",
            ),
            (
                r#"{"finding":"present","size":1,"index":0}"#.to_owned(),
                "path",
            ),
            (
                r#"{"finding":"present","size":1,"index":0,"path":["ab"]}"#.to_owned(),
                "path",
            ),
            (
                format!(r#"{{"finding":"present","size":1,"index":0,"path":["{signed}"]}}"#),
                "path",
            ),
            (
                r#"{"finding":"absent","size":1,"before":{"index":0,"path":[]}}"#.to_owned(),
                "member",
            ),
        ] {
            let refused = read(answer.as_bytes()).unwrap_err();
            assert!(refused.contains(reason), "{answer}: {refused}");
        }
    }
}
