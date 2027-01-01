//! `pub corpus attest`, and how readers use what it makes (Section 18.8).
//!
//! An attestation binds each of a corpus's legacy objects -- those named
//! by `sha2-256`, its Ed25519 signatures among them -- to the `sha2-384`
//! digest of the same bytes, in chunks an ML-DSA-87 signature over one
//! index seals (`publet_graph::attest`). The corpus's own key signs it:
//! at once when the key is local, or through `pub sign --prepare` and
//! `pub corpus attest --attach` when a KMS holds it. Its objects, and the
//! key object a reader checks its signature against, are written to
//! `objects/` and the store; the attestation's own objects change neither
//! the corpus's membership nor its generation.
//!
//! # Readers
//!
//! Which attestations count is the reader's decision, made in its own
//! workspace configuration and never taken from a corpus, whose author
//! could otherwise vouch for itself: `attest-trust` lists the key objects
//! trusted to attest, separated by commas. With it set, a legacy signature
//! counts only when an index one of those keys signed with ML-DSA-87
//! covers it, its key and its target. Without it, a legacy signature still
//! counts, and readers say it is not yet attested.

use std::collections::BTreeSet;
use std::path::Path;

use publet_core::{Cid, Object, SigAlg, cbor::Value};
use publet_graph::attest::{self, Attestation, Attested};
use publet_graph::{Graph, key_of, signature_verifies};
use publet_store::Store;

use crate::workspace::Workspace;

/// The workspace setting naming the keys trusted to attest.
pub(crate) const TRUST: &str = "attest-trust";

/// `pub corpus attest [--created=T]`, or
/// `pub corpus attest --attach --request=FILE --signature=HEX`.
///
/// # Errors
///
/// Returns a message if an argument is wrong, the directory is not a
/// corpus, its key is not ML-DSA-87, or an object cannot be read, built or
/// written.
pub(crate) fn run(args: &[String]) -> Result<(), String> {
    let mut created = None;
    let mut attach = false;
    let mut request = None;
    let mut signature = None;
    for arg in args {
        if let Some(v) = arg.strip_prefix("--created=") {
            created = Some(v.to_owned());
        } else if arg == "--attach" {
            attach = true;
        } else if let Some(v) = arg.strip_prefix("--request=") {
            request = Some(v.to_owned());
        } else if let Some(v) = arg.strip_prefix("--signature=") {
            signature = Some(v.to_owned());
        } else {
            return Err(format!("unknown argument: {arg}"));
        }
    }
    let created = created.unwrap_or_else(crate::sign::created);
    let here = std::env::current_dir().map_err(|e| e.to_string())?;
    if attach {
        let (Some(request), Some(signature)) = (request, signature) else {
            return Err("--attach needs --request=FILE and --signature=HEX".to_owned());
        };
        return attach_index(&here, &request, &signature, &created);
    }
    if request.is_some() || signature.is_some() {
        return Err("--request and --signature go with --attach".to_owned());
    }
    make(&here, &created)
}

/// Build the attestation of every legacy object in `objects/`, write it,
/// and sign its index with the corpus's key, or say how a KMS signs it.
fn make(here: &Path, created: &str) -> Result<(), String> {
    let (corpus, objects) = crate::corpus::named_here(here)?;
    let ws = Workspace::open(here)?;
    let store = ws.store()?;
    let (author, key) = crate::sign::author_key(&ws, &store)?
        .ok_or("`author` names no key object this store holds; this corpus has no key yet")?;
    let alg = key_of(&key).map(|(alg, _)| alg);
    if alg != Some(SigAlg::MlDsa87) {
        return Err(format!(
            "an attestation is signed with ML-DSA-87, and `author` is {}: run `pub key succeed` \
             first; nothing was written",
            alg.map_or("not a key", SigAlg::id)
        ));
    }
    // The succession `pub key succeed` left in the store -- the keys back
    // from `author` and their rotation signatures, the old key's Ed25519 one
    // among them -- reaches `objects/` only at the next publish. Commit it
    // now, and attest it with the rest: a reader that trusts the new key
    // must see it continue the old one.
    for (cid, bytes) in succession(&store, &author)? {
        write(&store, &objects, &cid, &bytes)?;
    }
    let held = committed(&objects)?;
    let built = Attestation::build(
        &corpus,
        &author.to_string(),
        created,
        held.iter().map(|(cid, bytes)| (cid, bytes.as_slice())),
    )
    .map_err(|e| e.to_string())?;
    let covered = built.entries;
    if covered == 0 {
        println!(
            "nothing to attest: {} holds no object named by a legacy hash and no legacy signature",
            objects.display()
        );
        return Ok(());
    }
    for (cid, bytes) in built.chunks.iter().chain(std::iter::once(&built.index)) {
        write(&store, &objects, cid, bytes)?;
    }
    // A reader checks the index's signature against this key: commit it,
    // as a publish would.
    write(&store, &objects, &author, key.bytes())?;
    let (index, index_bytes) = &built.index;
    println!("attestation  {index}");
    println!("chunks       {}", built.chunks.len());
    println!("covers       {covered} legacy objects of {corpus}");
    if let Some(held) = crate::sign::key_ref(&ws) {
        println!("pending      the index's signature, by the KMS ({held})");
        println!(
            "  pub sign --prepare --purpose={} --target={index} > request.json",
            attest::PURPOSE
        );
        println!("  (the KMS signs the request's mu)");
        println!("  pub corpus attest --attach --request=request.json --signature=HEX");
        return Ok(());
    }
    let (sig, sig_bytes) = crate::sign::signature(
        here,
        Some(&key),
        &author.to_string(),
        created,
        attest::PURPOSE,
        index,
        index_bytes,
    )?;
    write(&store, &objects, &sig, &sig_bytes)?;
    println!("signed       {sig} (by {author})");
    Ok(())
}

/// `--attach`: the KMS's signature over an attestation's index, stored and
/// committed only once it verifies.
fn attach_index(here: &Path, request: &str, signature: &str, created: &str) -> Result<(), String> {
    let (_, objects) = crate::corpus::named_here(here)?;
    let ws = Workspace::open(here)?;
    let text =
        std::fs::read_to_string(request).map_err(|e| format!("cannot read {request}: {e}"))?;
    let parsed = publet_core::pubsign::SignRequest::from_json(&text)
        .map_err(|e| format!("{request}: {e}"))?;
    if parsed.purpose != attest::PURPOSE {
        return Err(format!(
            "the request is for {:?}, not {:?}; nothing was stored",
            parsed.purpose,
            attest::PURPOSE
        ));
    }
    let index: Cid = parsed.message_id.parse().map_err(|_| {
        format!(
            "the request's message_id is not a CID: {}",
            parsed.message_id
        )
    })?;
    let committed = objects.join(crate::corpus::file_name(&index));
    let is_index = std::fs::read(&committed)
        .is_ok_and(|bytes| Object::parse(&bytes).is_ok_and(|o| o.peek().kind() == attest::INDEX));
    if !is_index {
        return Err(format!(
            "{index} is not an attestation this corpus commits; nothing was stored"
        ));
    }
    let (sig, bytes) = crate::sign::attach_sig(&ws, request, signature, created)?;
    std::fs::write(objects.join(crate::corpus::file_name(&sig)), bytes)
        .map_err(|e| e.to_string())?;
    println!("signed       {sig}");
    Ok(())
}

/// The keys `author` succeeds, back through every rotation and key link
/// (Section 10.5), each link, and the `rotation` signatures over each key
/// and link, as the store holds them.
fn succession(store: &Store, author: &Cid) -> Result<Vec<(Cid, Vec<u8>)>, String> {
    let get = |cid: &Cid| store.get(cid).map_err(|e| e.to_string());
    let mut keys = vec![author.clone()];
    let mut key = author.clone();
    for _ in 0..=publet_graph::MAX_ROTATIONS {
        let Some(bytes) = get(&key)? else { break };
        let Ok(object) = Object::parse(&bytes) else {
            break;
        };
        let rotates = object
            .peek()
            .body()
            .get("rotates")
            .map(|r| r.as_text().and_then(|p| p.parse::<Cid>().ok()));
        let previous = match rotates {
            Some(previous) => previous,
            None => linked_from(store, &key)?.map(|(link, from)| {
                keys.push(link);
                from
            }),
        };
        let Some(previous) = previous else { break };
        keys.push(previous.clone());
        key = previous;
    }
    let wanted: BTreeSet<String> = keys.iter().map(ToString::to_string).collect();
    let mut found = Vec::new();
    for text in store.cids().map_err(|e| e.to_string())? {
        let Ok(cid) = text.parse::<Cid>() else {
            continue;
        };
        let Some(bytes) = get(&cid)? else { continue };
        let keep = wanted.contains(&text)
            || Object::parse(&bytes).is_ok_and(|o| {
                let o = o.peek();
                o.kind() == "sig"
                    && o.body().get("purpose").and_then(Value::as_text)
                        == Some(publet_graph::ROTATION_PURPOSE)
                    && o.body()
                        .get("target")
                        .and_then(Value::as_text)
                        .is_some_and(|target| wanted.contains(target))
            });
        if keep && cid.verifies(&bytes) {
            found.push((cid, bytes));
        }
    }
    Ok(found)
}

/// The key link the store holds for `key` that stands (Section 10.5),
/// authored by it, naming it in `to`, and signed for rotation by both
/// keys by the rule the signature graph applies; and the earlier key it
/// names. None when the store holds no link for `key`. A link begun and
/// never finished, or signed by one key alone, does not stand; when links
/// are there but none stands, or standing links name different earlier
/// keys, this refuses, as nothing would then link `key`.
fn linked_from(store: &Store, key: &Cid) -> Result<Option<(Cid, Cid)>, String> {
    let text = key.to_string();
    let get = |cid: &Cid| store.get(cid).map_err(|e| e.to_string());
    let Some(key_bytes) = get(key)? else {
        return Ok(None);
    };
    let mut begun = Vec::new();
    let mut standing: Vec<(Cid, Cid)> = Vec::new();
    for (entry, author) in store.signatures_of(&text).map_err(|e| e.to_string())? {
        let Ok(cid) = entry.parse::<Cid>() else {
            continue;
        };
        let Some(bytes) = get(&cid)? else {
            continue;
        };
        let Ok(parsed) = Object::parse(&bytes) else {
            continue;
        };
        let object = parsed.peek();
        if object.kind() != publet_graph::KEY_LINK || author != text {
            continue;
        }
        let field = |name: &str| object.body().get(name).and_then(Value::as_text);
        let Some(from) = field("from").and_then(|f| f.parse::<Cid>().ok()) else {
            continue;
        };
        if field("to") != Some(text.as_str()) {
            continue;
        }
        begun.push(cid.clone());
        let mut graph = Graph::new();
        let mut put = |c: &Cid, b: &[u8]| {
            if let Ok(verified) = Object::parse(b).and_then(|o| o.verify(c)) {
                let _ = graph.insert(c, verified);
            }
        };
        put(&cid, &bytes);
        put(key, &key_bytes);
        if let Some(from_bytes) = get(&from)? {
            put(&from, &from_bytes);
        }
        for (sig, _) in store
            .signatures_of(&cid.to_string())
            .map_err(|e| e.to_string())?
        {
            if let Ok(sig) = sig.parse::<Cid>()
                && let Some(sig_bytes) = get(&sig)?
            {
                put(&sig, &sig_bytes);
            }
        }
        if graph.rotated_from(key) == Some(from.clone()) {
            standing.push((cid, from));
        }
    }
    let froms: BTreeSet<String> = standing.iter().map(|(_, from)| from.to_string()).collect();
    match froms.len() {
        0 if begun.is_empty() => Ok(None),
        0 => Err(format!(
            "the key {key} has {} key link(s), but none is signed by both its keys \
             (Section 10.5), so none links it to an earlier key: finish the link with the \
             `pub sign --prepare` and `pub sign --attach` steps `pub key link` printed, \
             then attest; nothing was changed",
            begun.len()
        )),
        1 => Ok(standing.into_iter().next()),
        _ => Err(format!(
            "the key {key} has key links, signed by both keys, to different earlier keys \
             ({}), so none links it (Section 10.5); nothing was changed",
            froms.into_iter().collect::<Vec<_>>().join(", ")
        )),
    }
}

/// Every object committed in `objects/`, each checked against its name.
fn committed(objects: &Path) -> Result<Vec<(Cid, Vec<u8>)>, String> {
    let mut held = Vec::new();
    let Ok(entries) = std::fs::read_dir(objects) else {
        return Ok(held);
    };
    for entry in entries {
        let path = entry.map_err(|e| e.to_string())?.path();
        if path.extension().is_none_or(|x| x != "cbor") {
            continue;
        }
        let bytes = std::fs::read(&path).map_err(|e| format!("{}: {e}", path.display()))?;
        let cid = publet_graph::load::cid_of_file(&path, &bytes);
        if !cid.verifies(&bytes) {
            return Err(format!(
                "{} does not hash to the identifier it is named by; nothing was written",
                path.display()
            ));
        }
        held.push((cid, bytes));
    }
    Ok(held)
}

fn write(store: &Store, objects: &Path, cid: &Cid, bytes: &[u8]) -> Result<(), String> {
    store.put(cid, bytes).map_err(|e| e.to_string())?;
    std::fs::create_dir_all(objects).map_err(|e| e.to_string())?;
    std::fs::write(objects.join(crate::corpus::file_name(cid)), bytes).map_err(|e| e.to_string())
}

/// The keys this workspace trusts to attest, if it names any.
pub(crate) fn trusted(ws: &Workspace) -> Option<BTreeSet<String>> {
    let text = ws.get(TRUST)?;
    Some(
        text.split(',')
            .map(str::trim)
            .filter(|k| !k.is_empty())
            .map(str::to_owned)
            .collect(),
    )
}

/// Apply this workspace's attestation policy to `graph`: when it trusts no
/// attester, legacy signatures count until the Section 15 cutoff
/// (2027-03-31) and not after; when it trusts one, what the attestations
/// its trusted keys signed cover, whatever the date. An attestation that cannot be read is said on stderr and
/// covers nothing.
pub(crate) fn apply(ws: &Workspace, store: &Store, graph: &mut Graph) -> Result<(), String> {
    let Some(trust) = trusted(ws) else {
        apply_cutoff(graph);
        return Ok(());
    };
    let (attested, problems) = gather(store, &trust)?;
    for problem in problems {
        eprintln!("warning: {problem}");
    }
    graph.set_attested(Some(attested));
    Ok(())
}

/// Apply Section 15 for a reader that trusts no attester, as a read
/// outside a workspace (`--dir`) is: a legacy signature counts until
/// 2027-03-31 and not after. "Today" is the date `PUB_CREATED` pins, as it
/// pins what pub makes, or else the clock.
pub(crate) fn apply_cutoff(graph: &mut Graph) {
    graph.set_legacy_cutoff_passed(publet_graph::after_legacy_cutoff(&crate::sign::created()));
}

/// Apply this workspace's attestation policy to the graph a parent
/// corpus's records are checked in, its `objects/` being `held`: the
/// attestations counted are those among the parent's own objects that a
/// key of `trust` signed; with no attester named, the cutoff applies, as
/// [`apply`] does for the store.
pub(crate) fn apply_to_held(
    trust: Option<&BTreeSet<String>>,
    held: &[(Cid, Vec<u8>)],
    graph: &mut Graph,
) {
    let Some(trust) = trust else {
        apply_cutoff(graph);
        return;
    };
    let by_cid: std::collections::BTreeMap<String, &[u8]> = held
        .iter()
        .map(|(cid, bytes)| (cid.to_string(), bytes.as_slice()))
        .collect();
    let (attested, problems) = gather_from(
        held.iter().map(|(cid, _)| cid.clone()).collect(),
        |cid| by_cid.get(&cid.to_string()).map(|b| b.to_vec()),
        trust,
    );
    for problem in problems {
        eprintln!("warning: {problem}");
    }
    graph.set_attested(Some(attested));
}

/// What every attestation in `store` that a key of `trust` signed covers,
/// and what was wrong with those that could not be read.
fn gather(store: &Store, trust: &BTreeSet<String>) -> Result<(Attested, Vec<String>), String> {
    let mut cids = Vec::new();
    for text in store.cids().map_err(|e| e.to_string())? {
        if let Ok(cid) = text.parse::<Cid>() {
            cids.push(cid);
        }
    }
    Ok(gather_from(
        cids,
        |cid| store.get(cid).ok().flatten(),
        trust,
    ))
}

/// What every attestation among `cids`, read with `get`, that a key of
/// `trust` signed covers, and what was wrong with those that could not be
/// read.
fn gather_from(
    cids: Vec<Cid>,
    get: impl Fn(&Cid) -> Option<Vec<u8>>,
    trust: &BTreeSet<String>,
) -> (Attested, Vec<String>) {
    let object = |cid: &Cid| {
        get(cid).and_then(|bytes| {
            Object::parse(&bytes)
                .and_then(|o| o.verify(cid))
                .ok()
                .map(publet_core::Verified::into_inner)
        })
    };
    let mut indexes = Vec::new();
    let mut sigs = Vec::new();
    for cid in cids {
        let Some(o) = object(&cid) else {
            continue;
        };
        match o.kind() {
            attest::INDEX => indexes.push((cid, o)),
            "sig" if trust.contains(&o.author().to_string()) => sigs.push(o),
            _ => {}
        }
    }
    let mut attested = Attested::default();
    let mut problems = Vec::new();
    for (cid, index) in indexes {
        let target = cid.to_string();
        let signed = sigs.iter().any(|sig| {
            sig.body().get("target").and_then(Value::as_text) == Some(target.as_str())
                && object(sig.author()).is_some_and(|key| {
                    key_of(&key).is_some_and(|(alg, _)| !alg.is_legacy())
                        && signature_verifies(&key, sig, attest::PURPOSE, index.bytes())
                })
        });
        if !signed {
            continue;
        }
        // Whatever corpus it names: trust lives in the key that signed it,
        // and a child corpus holds its parent's objects at their identifiers.
        match Attested::read(&index, |c| get(c)) {
            Ok(read) => attested.merge(read),
            Err(e) => problems.push(format!("the attestation {cid} covers nothing: {e}")),
        }
    }
    (attested, problems)
}
