//! `pub sign`: generate a signing key, rotate it, or sign a stored object;
//! and `pub key`: register a key held in a KMS, or succeed the current key.
//!
//! Section 4.4 defines a `sig` object and Section 10.1 a `key` object, and
//! this command produces both. `pub init` seeds `author` with
//! `Cid::of(process_id_bytes)`, a placeholder for the user to replace.
//! Until `pub sign --generate-key` replaces it, everything the workspace
//! writes claims an author no key backs.
//!
//! `--generate-key` writes `.publet/signing.key` (the private half, never
//! stored as an object -- Section 10 has no notion of publishing a secret
//! key) and a `key` object (the public half, Section 10.1's shape, whose
//! own CID becomes the identity everything this workspace signs from here
//! on cites as `author`). `--purpose`/`--target` signs an object already in
//! this workspace's store.
//!
//! `--restore-key` gives back the `key` object of a secret already in
//! `.publet/signing.key`, one put back from a backup that holds the secret
//! alone, and makes `author` name it again. With `--expect=CID` naming a key
//! object committed in `objects/` (a corpus exports its key at its first
//! publish), that object is the key, once the secret is shown to be its
//! secret, and no other setting is needed. Otherwise the object is rebuilt
//! from the secret and the `--principal`, `--label` and `--created` it was
//! made with, which comes out identical, and `--expect` refuses any other
//! result. `--created` has no default there: a new key is dated now
//! (`created`), so only its maker knows the instant. It never replaces an `author` that names another key the store
//! holds.
//!
//! # Algorithms
//!
//! A new key is ML-DSA-87 (`mldsa87`, Section 18.8), and its key object is
//! named by `sha2-384`. A key made before that is Ed25519, whose key object
//! is named by `sha2-256`; it still signs and verifies, as legacy. The
//! secret is 32 bytes either way, so `.publet/signing.key` names the
//! algorithm before it: `mldsa87:<hex>`. A file of hexadecimal alone is an
//! Ed25519 secret, as every secret was before, so a backup of the file
//! carries its algorithm with it.
//!
//! # A key held elsewhere
//!
//! `pub key new --kms=REF --public-key=FILE` registers a key a KMS holds:
//! it writes the key object of the public key in FILE and makes `author`
//! name it, and keeps REF, the KMS key version's resource name, as
//! `key-ref`. It never creates a key, and no secret comes to this machine.
//! Such a key signs in two steps: `pub sign --prepare --purpose=P
//! --target=CID` prints pubsign's sign request, whose `mu` the KMS signs,
//! and `pub sign --attach --request=FILE --signature=HEX` checks the
//! signature against the key and the object and stores the `sig` object.
//!
//! `pub key succeed` moves this workspace to a new ML-DSA-87 key, locally
//! made or, with `--kms`, held in a KMS: a rotation (Section 10.5), signed
//! by the current key at once, and by the new key at once or, for a KMS
//! key, by `--prepare`/`--attach` afterwards.
//!
//! `--rotate` replaces this workspace's key the way Section 10.5 says: a
//! new `key` object with `rotates` naming the current key, signed by
//! **both** keys for the rotation purpose, which transfers continuity. The
//! old secret is kept, not deleted, under `.publet/retired/`, and `author`
//! then names the new key.
//!
//! # `author: <self>` on a key object
//!
//! Section 10.1's pseudocode writes `author: <self>` for a key object, but
//! an object's header `author` field is a CID, and the key object's own
//! CID is not known until its bytes -- header included -- are complete.
//! Making that literal would need the CID to be a fixed point of its own
//! hash, which is infeasible by construction, not merely hard. This build
//! resolves it as a raw Section 6.2 content identifier over the public key
//! bytes alone (`Cid::of(pubkey_bytes)`), distinct from the key object's
//! own CID: a key authors itself, and this is a non-circular way to say
//! so. It is a reading of underspecified spec pseudocode, not a settled
//! answer -- flagged here for whoever formalizes Section 10.1 next.

use publet_core::{Cid, HashAlg, Object, SigAlg, cbor::Value};

use crate::workspace::{DIR, Workspace};

const KEY_FILE: &str = "signing.key";
/// The configuration naming the KMS key version that holds `author`'s
/// secret, when a KMS holds it.
const KEY_REF: &str = "key-ref";
const PRINCIPALS: [&str; 3] = ["human", "organization", "automated"];

/// Generate a key, or sign a stored object.
///
/// # Errors
///
/// Returns a message if the arguments are incomplete, a key already exists
/// where `--generate-key` would write one, no key exists where signing
/// needs one, or the target is not an object this workspace holds.
pub(crate) fn run(args: &[String]) -> Result<(), String> {
    let here = std::env::current_dir().map_err(|e| e.to_string())?;
    let ws = Workspace::open(&here)?;

    let mut do_generate = false;
    let mut do_rotate = false;
    let mut do_restore = false;
    let mut do_prepare = false;
    let mut do_attach = false;
    let mut expect = None;
    let mut principal = None;
    let mut label = None;
    let mut purpose = None;
    let mut target = None;
    let mut created: Option<String> = None;
    let mut request = None;
    let mut signature = None;

    for arg in args {
        if arg == "--generate-key" {
            do_generate = true;
        } else if arg == "--rotate" {
            do_rotate = true;
        } else if arg == "--restore-key" {
            do_restore = true;
        } else if arg == "--prepare" {
            do_prepare = true;
        } else if arg == "--attach" {
            do_attach = true;
        } else if let Some(v) = arg.strip_prefix("--expect=") {
            expect = Some(v.to_owned());
        } else if let Some(v) = arg.strip_prefix("--principal=") {
            principal = Some(v.to_owned());
        } else if let Some(v) = arg.strip_prefix("--label=") {
            label = Some(v.to_owned());
        } else if let Some(v) = arg.strip_prefix("--purpose=") {
            purpose = Some(v.to_owned());
        } else if let Some(v) = arg.strip_prefix("--target=") {
            target = Some(v.to_owned());
        } else if let Some(v) = arg.strip_prefix("--created=") {
            created = Some(v.to_owned());
        } else if let Some(v) = arg.strip_prefix("--request=") {
            request = Some(v.to_owned());
        } else if let Some(v) = arg.strip_prefix("--signature=") {
            signature = Some(v.to_owned());
        } else {
            return Err(format!("unknown argument: {arg}"));
        }
    }

    if [do_generate, do_rotate, do_restore, do_prepare, do_attach]
        .iter()
        .filter(|&&on| on)
        .count()
        > 1
    {
        return Err(
            "--generate-key, --rotate, --restore-key, --prepare and --attach are different \
             commands; give one"
                .to_owned(),
        );
    }
    if do_restore {
        return restore(
            &ws,
            &here,
            principal,
            label.as_deref(),
            created.as_deref(),
            expect.as_deref(),
        );
    }
    // A new key or signature is dated now, unless --created or
    // $PUB_CREATED says otherwise (`created()`).
    let created = created.unwrap_or_else(self::created);
    if do_generate {
        return generate(&ws, &here, principal, label.as_deref(), &created);
    }
    if do_rotate {
        return succeed(&ws, &here, principal, label.as_deref(), None, &created);
    }
    if do_attach {
        let request = request.ok_or("--request=FILE is required with --attach")?;
        let signature = signature.ok_or("--signature=HEX is required with --attach")?;
        return attach(&ws, &request, &signature, &created);
    }

    let purpose = purpose
        .ok_or("--purpose is required; a signature covers a stated purpose (Section 4.4)")?;
    let target = target.ok_or("--target is required: the CID of the object to sign")?;
    if do_prepare {
        return prepare(&ws, &purpose, &target);
    }
    sign_target(&ws, &here, &purpose, &target, &created)
}

/// `pub key`: register a key a KMS holds, or succeed the current key.
///
/// # Errors
///
/// Returns a message if the arguments are incomplete or the workspace's
/// keys do not allow the step.
pub(crate) fn run_key(args: &[String]) -> Result<(), String> {
    let here = std::env::current_dir().map_err(|e| e.to_string())?;
    let ws = Workspace::open(&here)?;
    let Some((command, rest)) = args.split_first() else {
        return Err(KEY_USAGE.to_owned());
    };
    let mut kms = None;
    let mut public_key = None;
    let mut principal = None;
    let mut label = None;
    let mut created: Option<String> = None;
    let mut to = None;
    let mut from_retired = None;
    for arg in rest {
        if let Some(v) = arg.strip_prefix("--to=") {
            to = Some(v.to_owned());
        } else if let Some(v) = arg.strip_prefix("--from-retired=") {
            from_retired = Some(v.to_owned());
        } else if let Some(v) = arg.strip_prefix("--kms=") {
            kms = Some(v.to_owned());
        } else if let Some(v) = arg.strip_prefix("--public-key=") {
            public_key = Some(v.to_owned());
        } else if let Some(v) = arg.strip_prefix("--principal=") {
            principal = Some(v.to_owned());
        } else if let Some(v) = arg.strip_prefix("--label=") {
            label = Some(v.to_owned());
        } else if let Some(v) = arg.strip_prefix("--created=") {
            created = Some(v.to_owned());
        } else {
            return Err(format!("unknown argument: {arg}\n{KEY_USAGE}"));
        }
    }
    let created = created.unwrap_or_else(self::created);
    let held = match (kms, public_key) {
        (Some(kms), Some(file)) => Some(Held::read(&kms, &file)?),
        (None, None) => None,
        _ => return Err("--kms=REF and --public-key=FILE go together".to_owned()),
    };
    match command.as_str() {
        "new" => {
            let held = held.ok_or(
                "--kms=REF and --public-key=FILE are required: `pub key new` registers a key a \
                 KMS holds, and never makes one (a local key is `pub sign --generate-key`)",
            )?;
            register(&ws, &here, principal, label.as_deref(), &held, &created)
        }
        "succeed" => succeed(
            &ws,
            &here,
            principal,
            label.as_deref(),
            held.as_ref(),
            &created,
        ),
        "link" => {
            let held = held.ok_or(
                "--kms=REF and --public-key=FILE are required: `pub key link` links a key a \
                 KMS holds",
            )?;
            let to = to.ok_or("--to=KEY is required: the key object to link")?;
            link(&ws, &here, &to, &held, from_retired.as_deref(), &created)
        }
        other => Err(format!("unknown key command: {other}\n{KEY_USAGE}")),
    }
}

const KEY_USAGE: &str = "usage: pub key new --kms=REF --public-key=FILE --principal=P [--label=L]\n       \
     pub key succeed [--kms=REF --public-key=FILE] --principal=P [--label=L]\n       \
     pub key link --to=KEY --kms=REF --public-key=FILE [--from-retired=KEY]";

/// A key a KMS holds: the key version's resource name and its ML-DSA-87
/// public key.
struct Held {
    key_ref: String,
    public_key: Vec<u8>,
}

impl Held {
    /// The key `kms` names, whose public key is in `file`: its raw bytes,
    /// as `gcloud kms keys versions get-public-key --public-key-format=nist-pqc`
    /// writes them, or the same in hexadecimal.
    fn read(kms: &str, file: &str) -> Result<Self, String> {
        let key = publet_core::pubsign::gcpkms::KeyVersion::parse(kms)
            .map_err(|e| format!("--kms is not a KMS key version's resource name: {e}"))?;
        let bytes = std::fs::read(file).map_err(|e| format!("cannot read {file}: {e}"))?;
        let public_key = match std::str::from_utf8(&bytes)
            .ok()
            .and_then(|text| from_hex(text.trim()))
        {
            Some(decoded) => decoded,
            None => bytes,
        };
        if public_key.len() != publet_core::pubsign::mldsa87::PUBLIC_KEY_LEN {
            return Err(format!(
                "{file} holds {} bytes, not an ML-DSA-87 public key ({} bytes, raw or hexadecimal)",
                public_key.len(),
                publet_core::pubsign::mldsa87::PUBLIC_KEY_LEN
            ));
        }
        Ok(Self {
            key_ref: key.as_str().to_owned(),
            public_key,
        })
    }
}

fn from_hex(text: &str) -> Option<Vec<u8>> {
    if !text.len().is_multiple_of(2) {
        return None;
    }
    text.as_bytes()
        .chunks(2)
        .map(|c| {
            std::str::from_utf8(c)
                .ok()
                .and_then(|pair| u8::from_str_radix(pair, 16).ok())
        })
        .collect()
}

fn to_hex(bytes: &[u8]) -> String {
    bytes.iter().fold(String::new(), |mut acc, b| {
        use std::fmt::Write as _;
        let _ = write!(acc, "{b:02x}");
        acc
    })
}

/// The instant every key and signature was dated by pub 0.4.1 and earlier
/// when no `--created` was given.
const LEGACY_CREATED: &str = "2026-09-16T00:00:00Z";

/// The environment variable that pins the `created` of the keys and
/// signatures pub makes, for tests and reproducible runs.
pub(crate) const CREATED_VAR: &str = "PUB_CREATED";

/// When a new key or signature is made: `$PUB_CREATED` when it is set,
/// else now (RFC 3339 UTC, to the second). `created` is the signer's claim
/// of when it signed (Section 4.3), so it is the real time unless pinned.
pub(crate) fn created() -> String {
    match std::env::var(CREATED_VAR) {
        Ok(pinned) if !pinned.is_empty() => pinned,
        _ => crate::corpus::now(),
    }
}

pub(crate) fn key_path(here: &std::path::Path) -> std::path::PathBuf {
    here.join(DIR).join(KEY_FILE)
}

/// The KMS key version holding `author`'s secret, if a KMS holds it.
pub(crate) fn key_ref(ws: &Workspace) -> Option<String> {
    ws.get(KEY_REF).filter(|r| !r.is_empty())
}

fn check_principal(principal: Option<String>) -> Result<String, String> {
    let principal = principal.ok_or(format!(
        "--principal is required: one of {}",
        PRINCIPALS.join(", ")
    ))?;
    if PRINCIPALS.contains(&principal.as_str()) {
        Ok(principal)
    } else {
        Err(format!("unknown principal: {principal}"))
    }
}

fn generate(
    ws: &Workspace,
    here: &std::path::Path,
    principal: Option<String>,
    label: Option<&str>,
    created: &str,
) -> Result<(), String> {
    let principal = check_principal(principal)?;

    let path = key_path(here);
    if path.exists() {
        return Err(format!(
            "{} already exists; this command will not overwrite a signing key. \
             Rotation is a signed `key` object naming `rotates` (Section 10.5), \
             not a silent replacement of the file.",
            path.display()
        ));
    }
    if let Some(held) = key_ref(ws) {
        return Err(format!(
            "this workspace's key is held in a KMS ({held}); a new key is `pub key succeed`"
        ));
    }

    // The key object's own author is the non-circular resolution of
    // Section 10.1's `author: <self>` -- see the module doc comment.
    let alg = SigAlg::DEFAULT;
    let (seed, cid, bytes) = new_key(alg, &principal, label, None, created)?;

    let store = ws.store()?;
    store.put(&cid, &bytes).map_err(|e| e.to_string())?;

    write_key_file(&path, alg, &seed)?;
    ws.set("author", &cid.to_string())?;

    println!("key      {cid}");
    println!("secret   {}", path.display());
    println!();
    println!("`author` in this workspace's config now names this key. Every");
    println!("object you compose, relate, or annotate from here on claims it");
    println!("as author -- but nothing is actually signed by it yet; nothing");
    println!("in this build attaches a `sig` object automatically. Do that");
    println!("with `pub sign --purpose=P --target=CID` per object.");
    println!();
    println!(
        "The secret key at {} is yours alone. It is never",
        path.display()
    );
    println!("published as an object, never leaves this machine, and has no");
    println!("recovery mechanism (Section 10.5): losing it means this identity");
    println!("publishes nothing further, not that it can be restored.");
    Ok(())
}

/// `pub key new --kms`: the key object of a key a KMS holds, which
/// `author` then names. Nothing is signed and no key is made.
fn register(
    ws: &Workspace,
    here: &std::path::Path,
    principal: Option<String>,
    label: Option<&str>,
    held: &Held,
    created: &str,
) -> Result<(), String> {
    let principal = check_principal(principal)?;
    let store = ws.store()?;
    if key_path(here).exists() || author_key(ws, &store)?.is_some() {
        return Err(
            "this workspace has a key already; moving it to a KMS key is \
             `pub key succeed --kms=REF --public-key=FILE`, which the current key signs"
                .to_owned(),
        );
    }
    let (cid, bytes) = key_object(
        &held.public_key,
        SigAlg::MlDsa87,
        &principal,
        label,
        None,
        created,
    )?;
    store.put(&cid, &bytes).map_err(|e| e.to_string())?;
    ws.set("author", &cid.to_string())?;
    ws.set(KEY_REF, &held.key_ref)?;
    println!("key      {cid}");
    println!("held     {}", held.key_ref);
    println!();
    println!("`author` now names this key, whose secret the KMS keeps. It signs");
    println!("in two steps: `pub sign --prepare --purpose=P --target=CID` prints");
    println!("the request whose mu the KMS signs, and `pub sign --attach");
    println!("--request=FILE --signature=HEX` stores the signature once it verifies.");
    Ok(())
}

/// The key object `author` names, if the store holds one: its identifier
/// and object.
pub(crate) fn author_key(
    ws: &Workspace,
    store: &publet_store::Store,
) -> Result<Option<(Cid, Object)>, String> {
    let Some(author) = ws.get("author").and_then(|a| a.parse::<Cid>().ok()) else {
        return Ok(None);
    };
    Ok(store
        .get(&author)
        .map_err(|e| e.to_string())?
        .and_then(|b| {
            Object::parse(&b)
                .and_then(|o| o.verify(&author))
                .ok()
                .map(publet_core::Verified::into_inner)
        })
        .filter(|o| o.kind() == "key")
        .map(|o| (author, o)))
}

/// Rebuild the key object of the secret already in `.publet/signing.key`
/// (one restored from a backup, which holds the secret alone): the object is
/// a function of the secret, its algorithm, the principal, the label and
/// the creation time it was made with, so given those it is the same
/// object, with the same identifier, and `author` names it again. `--expect`
/// is the identifier it must come to; nothing is changed when it does not.
///
/// The algorithm is the one the secret's file names: a secret of
/// hexadecimal alone is a legacy Ed25519 key, and comes back as it was.
fn restore(
    ws: &Workspace,
    here: &std::path::Path,
    principal: Option<String>,
    label: Option<&str>,
    created: Option<&str>,
    expect: Option<&str>,
) -> Result<(), String> {
    let path = key_path(here);
    let (alg, seed) = read_key_file(&path).map_err(|e| format!("nothing to restore: {e}"))?;
    // After a corpus's first publish its key object is committed in
    // objects/: with --expect naming it, that object is the key, and the
    // secret need only be its secret; no setting has to be remembered.
    let committed = expect
        .and_then(|e| e.parse::<Cid>().ok())
        .map(|c| {
            (
                here.join("objects")
                    .join(format!("{}.cbor", c.to_string().replace(':', "_"))),
                c,
            )
        })
        .filter(|(file, _)| file.is_file());
    let (cid, bytes) = if let Some((file, wanted)) = committed {
        let bytes = std::fs::read(&file).map_err(|e| e.to_string())?;
        let object = Object::parse(&bytes)
            .and_then(|o| o.verify(&wanted))
            .map_err(|e| format!("{} is not the key object {wanted}: {e}", file.display()))?
            .into_inner();
        let Some((stated_alg, stated)) = publet_graph::key_of(&object) else {
            return Err(format!(
                "{} is a {}, not a key",
                file.display(),
                object.kind()
            ));
        };
        let held = publet_core::verifying_key(alg, &seed).map_err(|e| e.to_string())?;
        if stated_alg != alg || stated != held.as_slice() {
            return Err(format!(
                "the secret at {} is not the secret of {wanted}, the key {} describes; \
                 nothing was changed",
                path.display(),
                file.display()
            ));
        }
        (wanted, bytes)
    } else {
        let principal = principal.ok_or(format!(
            "--principal is required: one of {}, as the key was made with (or --expect=CID \
             naming a key object committed in objects/)",
            PRINCIPALS.join(", ")
        ))?;
        if !PRINCIPALS.contains(&principal.as_str()) {
            return Err(format!("unknown principal: {principal}"));
        }
        // The key object is rebuilt only from the instant it was made at,
        // which nothing but its maker knows: never now.
        let created = created.ok_or(format!(
            "--created is required: the instant the key was made at, as its key object says \
             (a key made by pub 0.4.1 or earlier without --created was made at {LEGACY_CREATED}), \
             or --expect=CID naming a key object committed in objects/"
        ))?;
        let (cid, bytes) = local_key_object(&seed, alg, &principal, label, None, created)?;
        if let Some(wanted) = expect
            && wanted != cid.to_string()
        {
            return Err(format!(
                "the secret at {} with --principal={principal}{} and --created={created} is the key \
                 {cid}, not {wanted}; check them; nothing was changed",
                path.display(),
                label.map(|l| format!(" --label={l}")).unwrap_or_default()
            ));
        }
        (cid, bytes)
    };
    let store = ws.store()?;
    // `pub init` seeds `author` with a placeholder no key object backs; a key
    // `author` names that the store holds is another identity, never replaced.
    if let Some((author, _)) = author_key(ws, &store)?
        && author != cid
    {
        return Err(format!(
            "`author` names the key {author}, and this secret's key is {cid}; nothing was changed"
        ));
    }
    store.put(&cid, &bytes).map_err(|e| e.to_string())?;
    ws.set("author", &cid.to_string())?;
    ws.set(KEY_REF, "")?;
    println!("key      {cid}");
    println!("restored from {}", path.display());
    Ok(())
}

/// The key object for `pubkey` under `alg`: (key object CID, key object
/// bytes). An ML-DSA-87 key object is named by `sha2-384`; a legacy
/// Ed25519 one by `sha2-256`, as it was made, so rebuilding it gives the
/// identifier it has always had.
fn key_object(
    pubkey: &[u8],
    alg: SigAlg,
    principal: &str,
    label: Option<&str>,
    rotates: Option<&Cid>,
    created: &str,
) -> Result<(Cid, Vec<u8>), String> {
    let hash = if alg.is_legacy() {
        HashAlg::Sha2_256
    } else {
        HashAlg::DEFAULT
    };
    let self_author = Cid::of(pubkey, hash);
    let mut builder = Object::builder("key", &self_author.to_string())
        .created(created)
        .field("alg", Value::Text(alg.id().to_owned()))
        .field("pubkey", Value::Bytes(pubkey.to_vec()))
        .field("principal", Value::Text(principal.to_owned()));
    if let Some(label) = label {
        builder = builder.field("label", Value::Text(label.to_owned()));
    }
    if let Some(previous) = rotates {
        builder = builder.field("rotates", Value::Text(previous.to_string()));
    }
    let bytes = builder.build().map_err(|e| e.to_string())?;
    Ok((Cid::of(&bytes, hash), bytes))
}

/// The key object of `seed` under `alg`.
fn local_key_object(
    seed: &[u8; 32],
    alg: SigAlg,
    principal: &str,
    label: Option<&str>,
    rotates: Option<&Cid>,
    created: &str,
) -> Result<(Cid, Vec<u8>), String> {
    let pubkey = publet_core::verifying_key(alg, seed).map_err(|e| e.to_string())?;
    key_object(&pubkey, alg, principal, label, rotates, created)
}

/// A new key object for a fresh secret, rotating from `rotates` if given:
/// (seed, key object CID, key object bytes).
fn new_key(
    alg: SigAlg,
    principal: &str,
    label: Option<&str>,
    rotates: Option<&Cid>,
    created: &str,
) -> Result<([u8; 32], Cid, Vec<u8>), String> {
    let mut seed = [0u8; 32];
    getrandom::getrandom(&mut seed)
        .map_err(|e| format!("could not read system randomness: {e}"))?;
    let (cid, bytes) = local_key_object(&seed, alg, principal, label, rotates, created)?;
    Ok((seed, cid, bytes))
}

/// A `sig` object (Section 4.4) by the key `author`, carrying `value`, a
/// signature made with `alg`. It is named by `sha2-384`.
fn sig_object(
    alg: SigAlg,
    value: Vec<u8>,
    author: &str,
    created: &str,
    purpose: &str,
    target: &Cid,
) -> Result<(Cid, Vec<u8>), String> {
    let bytes = Object::builder("sig", author)
        .created(created)
        .field("target", Value::Text(target.to_string()))
        .field("alg", Value::Text(alg.id().to_owned()))
        .field("value", Value::Bytes(value))
        .field("purpose", Value::Text(purpose.to_owned()))
        .build()
        .map_err(|e| e.to_string())?;
    Ok((Cid::of(&bytes, HashAlg::DEFAULT), bytes))
}

/// A signature value by `seed` under `alg` over `target_bytes` for
/// `purpose`.
///
/// A legacy Ed25519 key still signs here, explicitly, through
/// [`publet_core::sign_legacy_ed25519`] (`publet_core::sign` refuses
/// Ed25519 from publet-core 0.4.0):
///
/// - **for the rotation to its successor** (Section 10.5, `pub key
///   succeed`), which needs the old key's own signature. That stays.
/// - **for everything else a corpus still on an Ed25519 key signs** --
///   `pub sign`, `pub build`, `pub publish`, `make public`. `pub sign
///   --target` and `make public` say so first ([`warn_if_legacy`]);
///   `pub build` and `pub publish` sign without a word. Every package's release corpus
///   holds an Ed25519 key until its succession to an ML-DSA-87 (KMS) key,
///   so refusing now would stop every release. Once the corpora have moved
///   to ML-DSA-87 this becomes a refusal that names `pub key succeed`, and
///   only the rotation keeps signing with Ed25519.
pub(crate) fn sign_value(
    alg: SigAlg,
    seed: &[u8],
    purpose: &str,
    target_bytes: &[u8],
) -> Result<Vec<u8>, publet_core::SigError> {
    if alg.is_legacy() {
        publet_core::sign_legacy_ed25519(seed, purpose, target_bytes)
    } else {
        publet_core::sign(alg, seed, purpose, target_bytes)
    }
}

/// A `sig` object (Section 4.4) by the key `author` with `seed` under `alg`.
fn sig_with(
    seed: &[u8; 32],
    alg: SigAlg,
    author: &str,
    created: &str,
    purpose: &str,
    target: &Cid,
    target_bytes: &[u8],
) -> Result<(Cid, Vec<u8>), String> {
    let value = sign_value(alg, seed, purpose, target_bytes).map_err(|e| e.to_string())?;
    sig_object(alg, value, author, created, purpose, target)
}

/// Section 10.5 rotation to a new ML-DSA-87 key: a new key whose object
/// names the current one in `rotates`, signed by both keys for
/// [`publet_graph::ROTATION_PURPOSE`]. The new key is made here, or is the
/// KMS key `held`, which signs afterwards by `--prepare`/`--attach`.
fn succeed(
    ws: &Workspace,
    here: &std::path::Path,
    principal: Option<String>,
    label: Option<&str>,
    held: Option<&Held>,
    created: &str,
) -> Result<(), String> {
    let principal = check_principal(principal)?;
    if let Some(current) = key_ref(ws) {
        return Err(format!(
            "this workspace's key is held in a KMS ({current}); succeeding a KMS-held key is not \
             supported yet"
        ));
    }
    let path = key_path(here);
    let (old_alg, old_seed) =
        read_key_file(&path).map_err(|e| format!("nothing to rotate: {e}"))?;
    let old = ws
        .get("author")
        .ok_or("no author configured; run `pub sign --generate-key` first")?;
    let store = ws.store()?;
    // The secret must be the one the current key object states, or the old
    // key's signature would be made by a key nobody can check it against.
    let (old_cid, old_object) = author_key(ws, &store)?.ok_or(format!(
        "the current key {old} is not in this workspace's store"
    ))?;
    let Some((stated_alg, stated)) = publet_graph::key_of(&old_object) else {
        return Err(format!("{old} states no public key"));
    };
    let held_now = publet_core::verifying_key(old_alg, &old_seed).map_err(|e| e.to_string())?;
    if stated_alg != old_alg || stated != held_now.as_slice() {
        return Err(format!(
            "{} is not the secret of {old}, the key `author` names; nothing was changed",
            path.display()
        ));
    }

    let alg = SigAlg::DEFAULT;
    let (new_seed, new_cid, new_bytes) = if let Some(held) = held {
        let (cid, bytes) = key_object(
            &held.public_key,
            alg,
            &principal,
            label,
            Some(&old_cid),
            created,
        )?;
        (None, cid, bytes)
    } else {
        let (seed, cid, bytes) = new_key(alg, &principal, label, Some(&old_cid), created)?;
        (Some(seed), cid, bytes)
    };
    let purpose = publet_graph::ROTATION_PURPOSE;
    let (by_old, by_old_bytes) = sig_with(
        &old_seed, old_alg, &old, created, purpose, &new_cid, &new_bytes,
    )?;
    let by_new = match &new_seed {
        Some(seed) => Some(sig_with(
            seed,
            alg,
            &new_cid.to_string(),
            created,
            purpose,
            &new_cid,
            &new_bytes,
        )?),
        None => None,
    };
    store.put(&new_cid, &new_bytes).map_err(|e| e.to_string())?;
    store
        .put(&by_old, &by_old_bytes)
        .map_err(|e| e.to_string())?;
    if let Some((cid, bytes)) = &by_new {
        store.put(cid, bytes).map_err(|e| e.to_string())?;
    }

    // Keep the old secret: it signed everything before this, and Section
    // 10.5 has nothing that needs it destroyed.
    let retired = here.join(DIR).join("retired");
    std::fs::create_dir_all(&retired).map_err(|e| e.to_string())?;
    let tail = old.rsplit(':').next().unwrap_or("key");
    let kept = retired.join(format!("{KEY_FILE}.{tail}"));
    if kept.exists() {
        return Err(format!(
            "{} already exists; nothing was changed",
            kept.display()
        ));
    }
    std::fs::rename(&path, &kept).map_err(|e| e.to_string())?;
    match (&new_seed, held) {
        (Some(seed), _) => write_key_file(&path, alg, seed)?,
        (None, Some(held)) => ws.set(KEY_REF, &held.key_ref)?,
        (None, None) => {}
    }
    ws.set("author", &new_cid.to_string())?;

    report_succession(
        &new_cid,
        &old,
        &by_old,
        by_new.as_ref().map(|(cid, _)| cid),
        &kept,
        &retired,
        held.is_some(),
    );
    Ok(())
}

/// Section 10.5's link: an existing ML-DSA-87 key object a KMS holds, `to`,
/// made without `rotates`, continues the workspace's current key -- or, with
/// `from_retired`, a key already retired under `.publet/retired/`. A
/// [`publet_graph::KEY_LINK`] object authored by `to` names both keys; the
/// earlier key signs it here for [`publet_graph::ROTATION_PURPOSE`], and the
/// KMS signs it afterwards by `--prepare`/`--attach`. `author` then names
/// `to`, and the earlier key's secret is kept under `.publet/retired/`.
fn link(
    ws: &Workspace,
    here: &std::path::Path,
    to: &str,
    held: &Held,
    from_retired: Option<&str>,
    created: &str,
) -> Result<(), String> {
    let to: Cid = to
        .parse()
        .map_err(|e| format!("--to is not an object identifier: {e}"))?;
    let store = ws.store()?;
    let retired = here.join(DIR).join("retired");
    let Earlier {
        old,
        alg: old_alg,
        seed: old_seed,
        object: old_object,
        retire,
    } = earlier_key(ws, here, &store, &retired, from_retired)?;
    let to_object = linked_key(here, &store, &to, &old, held)?;
    // Where the earlier key's secret is kept: already there for a retired
    // key; for the workspace's own, a place nothing holds yet.
    let tail = old
        .to_string()
        .rsplit(':')
        .next()
        .unwrap_or("key")
        .to_owned();
    let kept = retired.join(format!("{KEY_FILE}.{tail}"));
    if retire.is_some() && kept.exists() {
        return Err(format!(
            "{} already exists; nothing was changed",
            kept.display()
        ));
    }
    let link_bytes = Object::builder(publet_graph::KEY_LINK, &to.to_string())
        .created(created)
        .field("from", Value::Text(old.to_string()))
        .field("to", Value::Text(to.to_string()))
        .build()
        .map_err(|e| e.to_string())?;
    let link_cid = Cid::of(&link_bytes, HashAlg::DEFAULT);
    let purpose = publet_graph::ROTATION_PURPOSE;
    let (by_old, by_old_bytes) = sig_with(
        &old_seed,
        old_alg,
        &old.to_string(),
        created,
        purpose,
        &link_cid,
        &link_bytes,
    )?;
    store
        .put(&to, to_object.bytes())
        .map_err(|e| e.to_string())?;
    store
        .put(&old, old_object.bytes())
        .map_err(|e| e.to_string())?;
    store
        .put(&link_cid, &link_bytes)
        .map_err(|e| e.to_string())?;
    store
        .put(&by_old, &by_old_bytes)
        .map_err(|e| e.to_string())?;
    if let Some(path) = &retire {
        std::fs::create_dir_all(&retired).map_err(|e| e.to_string())?;
        std::fs::rename(path, &kept).map_err(|e| e.to_string())?;
    }
    ws.set(KEY_REF, &held.key_ref)?;
    ws.set("author", &to.to_string())?;

    report_link(&link_cid, &to, &old, &by_old, &kept, &held.key_ref);
    Ok(())
}

/// The key a link continues: its identifier, secret and key object, and
/// the secret's file when it is the workspace's own, to retire.
struct Earlier {
    old: Cid,
    alg: SigAlg,
    seed: [u8; 32],
    object: Object,
    retire: Option<std::path::PathBuf>,
}

/// The workspace's current local key, or the retired key `from_retired`
/// names, checked against its key object.
fn earlier_key(
    ws: &Workspace,
    here: &std::path::Path,
    store: &publet_store::Store,
    retired: &std::path::Path,
    from_retired: Option<&str>,
) -> Result<Earlier, String> {
    let (old, alg, seed, retire) = if let Some(old) = from_retired {
        let old: Cid = old
            .parse()
            .map_err(|e| format!("--from-retired is not an object identifier: {e}"))?;
        if key_path(here).exists() {
            return Err(
                "this workspace holds a local key; --from-retired is for a workspace whose \
                 own key a KMS holds, as after `pub key succeed --kms`"
                    .to_owned(),
            );
        }
        let tail = old
            .to_string()
            .rsplit(':')
            .next()
            .unwrap_or("key")
            .to_owned();
        let path = retired.join(format!("{KEY_FILE}.{tail}"));
        let (alg, seed) =
            read_key_file(&path).map_err(|e| format!("no retired secret for {old}: {e}"))?;
        (old, alg, seed, None)
    } else {
        if let Some(current) = key_ref(ws) {
            return Err(format!(
                "this workspace's key is held in a KMS ({current}); link from a retired \
                 local key with --from-retired=KEY"
            ));
        }
        let path = key_path(here);
        let (alg, seed) = read_key_file(&path).map_err(|e| format!("nothing to link from: {e}"))?;
        let old = ws
            .get("author")
            .and_then(|a| a.parse::<Cid>().ok())
            .ok_or("no author configured; run `pub sign --generate-key` first")?;
        (old, alg, seed, Some(path))
    };
    let object = stored_key(here, store, &old)?.ok_or(format!(
        "the key {old} is neither in this workspace's store nor in objects/"
    ))?;
    let Some((stated_alg, stated)) = publet_graph::key_of(&object) else {
        return Err(format!("{old} states no public key"));
    };
    let held_now = publet_core::verifying_key(alg, &seed).map_err(|e| e.to_string())?;
    if stated_alg != alg || stated != held_now.as_slice() {
        return Err(format!(
            "the secret held is not the secret of {old}; nothing was changed"
        ));
    }
    Ok(Earlier {
        old,
        alg,
        seed,
        object,
        retire,
    })
}

/// The key object `to` a link continues to: in the store or `objects/`, an
/// ML-DSA-87 key stating the KMS key `held`'s public key, without `rotates`,
/// and not the earlier key itself.
fn linked_key(
    here: &std::path::Path,
    store: &publet_store::Store,
    to: &Cid,
    old: &Cid,
    held: &Held,
) -> Result<Object, String> {
    let to_object = stored_key(here, store, to)?.ok_or(format!(
        "the key {to} is neither in this workspace's store nor in objects/"
    ))?;
    match publet_graph::key_of(&to_object) {
        Some((SigAlg::MlDsa87, pubkey)) if pubkey == held.public_key.as_slice() => {}
        Some((SigAlg::MlDsa87, _)) => {
            return Err(format!(
                "{to} states another public key than the KMS key {}; nothing was changed",
                held.key_ref
            ));
        }
        _ => {
            return Err(format!(
                "{to} is not an ML-DSA-87 key object; nothing was changed"
            ));
        }
    }
    if to_object.body().get("rotates").is_some() {
        return Err(format!(
            "{to} already rotates from another key, which a link cannot change; nothing was changed"
        ));
    }
    if to == old {
        return Err(format!("{to} cannot be linked to itself"));
    }
    Ok(to_object)
}

/// What `link` did, and what is left for the KMS to sign.
fn report_link(
    link_cid: &Cid,
    to: &Cid,
    old: &Cid,
    by_old: &Cid,
    kept: &std::path::Path,
    key_ref: &str,
) {
    let purpose = publet_graph::ROTATION_PURPOSE;
    println!("link     {link_cid}");
    println!("key      {to}");
    println!("from     {old}");
    println!("signed   {by_old} (by {old})");
    println!("pending  the linked key's own signature, by the KMS");
    println!("retired  {}", kept.display());
    println!();
    println!("`author` now names {to}, which the KMS holds ({key_ref}).");
    println!("The link counts once that key signs it too (Section 10.5):");
    println!("  pub sign --prepare --purpose={purpose} --target={link_cid} > request.json");
    println!("then have the KMS sign the request's mu, and");
    println!("  pub sign --attach --request=request.json --signature=HEX");
    println!("`pub corpus attest` commits the link and both signatures.");
}

/// The key object `cid`, from the store or else from `objects/`, checked
/// against its identifier.
fn stored_key(
    here: &std::path::Path,
    store: &publet_store::Store,
    cid: &Cid,
) -> Result<Option<Object>, String> {
    let file = here
        .join("objects")
        .join(format!("{}.cbor", cid.to_string().replace(':', "_")));
    let bytes = store
        .get(cid)
        .map_err(|e| e.to_string())?
        .or_else(|| std::fs::read(&file).ok());
    let Some(bytes) = bytes else { return Ok(None) };
    let object = Object::parse(&bytes)
        .and_then(|o| o.verify(cid))
        .map_err(|e| format!("{cid} is not the object its bytes say: {e}"))?
        .into_inner();
    Ok((object.kind() == "key").then_some(object))
}

/// What `succeed` did, and for a KMS key what is left to do.
fn report_succession(
    new_cid: &Cid,
    old: &str,
    by_old: &Cid,
    by_new: Option<&Cid>,
    kept: &std::path::Path,
    retired: &std::path::Path,
    held: bool,
) {
    let purpose = publet_graph::ROTATION_PURPOSE;
    println!("key      {new_cid}");
    println!("rotates  {old}");
    println!("signed   {by_old} (by {old})");
    match by_new {
        Some(cid) => println!("signed   {cid} (by {new_cid})"),
        None => println!("pending  the new key's own signature, by the KMS"),
    }
    println!("retired  {}", kept.display());
    println!();
    println!("`author` now names the new key. The old key's secret is kept under");
    println!(
        "{}, and everything it signed stays signed by it.",
        retired.display()
    );
    if held {
        println!();
        println!("The rotation counts once the new key signs it too (Section 10.5):");
        println!("  pub sign --prepare --purpose={purpose} --target={new_cid} > request.json");
        println!("then have the KMS sign the request's mu, and");
        println!("  pub sign --attach --request=request.json --signature=HEX");
    }
    println!("A corpus exports the new key and both signatures when it next publishes.");
}

/// `pub sign --prepare`: pubsign's sign request for the KMS key `author`
/// names, over a stored object.
fn prepare(ws: &Workspace, purpose: &str, target: &str) -> Result<(), String> {
    let key_ref = key_ref(ws).ok_or(
        "--prepare is for a key a KMS holds, and `author` names a local key: sign with \
         `pub sign --purpose=P --target=CID`",
    )?;
    let target_cid: Cid = target
        .parse()
        .map_err(|_| format!("--target is not a CID: {target}"))?;
    let store = ws.store()?;
    let (_, key) =
        author_key(ws, &store)?.ok_or("`author` names no key object this store holds")?;
    let Some((alg, public)) = publet_graph::key_of(&key) else {
        return Err("`author` names no key object this store holds".to_owned());
    };
    if alg != SigAlg::MlDsa87 {
        return Err(format!(
            "--prepare signs with mldsa87, and `author` is {}",
            alg.id()
        ));
    }
    let target_bytes = store
        .get(&target_cid)
        .map_err(|e| e.to_string())?
        .ok_or(format!(
            "{target_cid} is not an object this workspace's store holds"
        ))?;
    let request = publet_core::prepare(&key_ref, public, &target_cid, purpose, &target_bytes)
        .map_err(|e| e.to_string())?;
    println!("{}", request.to_json());
    Ok(())
}

/// `pub sign --attach`: the `sig` object for a prepared request, stored
/// only once the signature verifies against `author`'s key and the object.
fn attach(ws: &Workspace, request: &str, signature: &str, created: &str) -> Result<(), String> {
    let (cid, _) = attach_sig(ws, request, signature, created)?;
    println!("{cid}");
    Ok(())
}

/// The `sig` object for a prepared request, stored only once the signature
/// verifies against `author`'s key and the object: its identifier and bytes.
pub(crate) fn attach_sig(
    ws: &Workspace,
    request: &str,
    signature: &str,
    created: &str,
) -> Result<(Cid, Vec<u8>), String> {
    let text =
        std::fs::read_to_string(request).map_err(|e| format!("cannot read {request}: {e}"))?;
    let request = publet_core::pubsign::SignRequest::from_json(&text)
        .map_err(|e| format!("{request}: {e}"))?;
    let signature = from_hex(signature.trim()).ok_or("--signature must be hexadecimal")?;
    let target: Cid = request.message_id.parse().map_err(|_| {
        format!(
            "the request's message_id is not a CID: {}",
            request.message_id
        )
    })?;
    let store = ws.store()?;
    let (author, key) =
        author_key(ws, &store)?.ok_or("`author` names no key object this store holds")?;
    if publet_graph::key_of(&key).map(|(_, public)| public) != Some(request.public_key.as_slice()) {
        return Err(format!(
            "the request is for another key than {author}, the key `author` names; nothing was stored"
        ));
    }
    let target_bytes = store
        .get(&target)
        .map_err(|e| e.to_string())?
        .ok_or(format!(
            "{target} is not an object this workspace's store holds"
        ))?;
    let value = publet_core::attach(&request, &target, &target_bytes, &signature)
        .map_err(|e| format!("{e}; nothing was stored"))?;
    let (cid, bytes) = sig_object(
        SigAlg::MlDsa87,
        value,
        &author.to_string(),
        created,
        &request.purpose,
        &target,
    )?;
    store.put(&cid, &bytes).map_err(|e| e.to_string())?;
    Ok((cid, bytes))
}

/// Write `seed` to `path`: `mldsa87:<hex>`, or hexadecimal alone for a
/// legacy Ed25519 secret, as such a secret has always been written.
fn write_key_file(path: &std::path::Path, alg: SigAlg, seed: &[u8; 32]) -> Result<(), String> {
    let text = if alg == SigAlg::Ed25519 {
        to_hex(seed)
    } else {
        format!("{}:{}", alg.id(), to_hex(seed))
    };
    std::fs::write(path, text + "\n").map_err(|e| e.to_string())?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt as _;
        std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o600))
            .map_err(|e| e.to_string())?;
    }
    Ok(())
}

/// A signing secret read from `path`, as `pub sign` writes one.
///
/// # Errors
///
/// Returns a message if the file is missing or malformed.
pub(crate) fn read_seed(path: &std::path::Path) -> Result<[u8; 32], String> {
    read_key_file(path).map(|(_, seed)| seed)
}

/// The algorithm and secret in `path`: `mldsa87:<hex>`, or hexadecimal
/// alone for an Ed25519 secret.
pub(crate) fn read_key_file(path: &std::path::Path) -> Result<(SigAlg, [u8; 32]), String> {
    let text = std::fs::read_to_string(path).map_err(|_| {
        format!(
            "no signing key at {}; run `pub sign --generate-key --principal=...` first",
            path.display()
        )
    })?;
    let text = text.trim();
    let (alg, hex) = match text.split_once(':') {
        Some((id, hex)) => (
            SigAlg::from_id(id)
                .ok_or_else(|| format!("{} names no algorithm this build knows", path.display()))?,
            hex,
        ),
        None => (SigAlg::Ed25519, text),
    };
    from_hex(hex)
        .and_then(|b| <[u8; 32]>::try_from(b).ok())
        .map(|seed| (alg, seed))
        .ok_or_else(|| format!("{} is malformed", path.display()))
}

/// Whether this workspace holds a secret key to sign with.
pub(crate) fn has_key(here: &std::path::Path) -> bool {
    key_path(here).exists()
}

/// Whether this workspace can sign: a KMS holds its key and `$PUB_SIGNER`
/// names the program that has the KMS sign, or, with no KMS key, it holds a
/// secret key.
pub(crate) fn can_sign(here: &std::path::Path) -> bool {
    match Workspace::open(here).ok().and_then(|ws| key_ref(&ws)) {
        Some(_) => signer_program().is_some(),
        None => has_key(here),
    }
}

/// A detached `sig` object (Section 4.4) over `target_bytes`, made with
/// this workspace's secret key, not yet stored.
///
/// # Errors
///
/// Returns a message if there is no key here or signing fails.
pub(crate) fn signature(
    here: &std::path::Path,
    key: Option<&Object>,
    author: &str,
    created: &str,
    purpose: &str,
    target: &Cid,
    target_bytes: &[u8],
) -> Result<(Cid, Vec<u8>), String> {
    // A KMS key signs whenever `key-ref` names one, even beside a leftover
    // local secret: that secret is not the key `author` names, so signing
    // with it would stamp an unverifiable signature with the KMS key's name.
    if let Ok(ws) = Workspace::open(here)
        && let Some(held) = key_ref(&ws)
    {
        return held_signature(
            &ws,
            &held,
            key,
            author,
            created,
            purpose,
            target,
            target_bytes,
        );
    }
    let (alg, seed) = read_key_file(&key_path(here))?;
    sig_with(&seed, alg, author, created, purpose, target, target_bytes)
}

/// The variable naming the program that has a KMS sign for this workspace.
pub(crate) const SIGNER_VAR: &str = "PUB_SIGNER";

/// A `sig` object made by the KMS key `held`, through the program
/// `$PUB_SIGNER` names: it reads on stdin the request `pub sign --prepare`
/// would print, with one more field, `target`, the object's canonical bytes
/// in base64 (so the signer can check what it signs: the request's mu and
/// `message_id` are only digests of them), and writes the signature,
/// hexadecimal, on stdout. Nothing
/// it returns is taken on trust: the signature is kept only once it
/// verifies against `author`'s key and `target_bytes`, as `--attach` checks.
#[allow(clippy::too_many_arguments)]
fn held_signature(
    ws: &Workspace,
    held: &str,
    key: Option<&Object>,
    author: &str,
    created: &str,
    purpose: &str,
    target: &Cid,
    target_bytes: &[u8],
) -> Result<(Cid, Vec<u8>), String> {
    let program = signer_program().ok_or(format!(
            "this workspace's key is held in a KMS ({held}): set {SIGNER_VAR} to the absolute \
             path of a program that signs a request's mu, or sign with `pub sign --prepare` and `pub sign --attach`"
        ))?;
    // The caller's graph holds the key while it has the store open; a
    // caller without one lets the store be opened here.
    let opened;
    let key = if let Some(key) = key {
        key
    } else {
        let store = ws.store()?;
        let (key_cid, found) =
            author_key(ws, &store)?.ok_or("`author` names no key object this store holds")?;
        if key_cid.to_string() != author {
            return Err(format!("{author} is not the key `author` names"));
        }
        opened = found;
        &opened
    };
    if Cid::of(key.bytes(), HashAlg::DEFAULT).to_string() != author
        && Cid::of(key.bytes(), HashAlg::Sha2_256).to_string() != author
    {
        return Err(format!(
            "the key object given is not {author}, the key `author` names"
        ));
    }
    let Some((SigAlg::MlDsa87, public)) = publet_graph::key_of(key) else {
        return Err(format!(
            "{author} is not an ML-DSA-87 key, which a KMS signs with"
        ));
    };
    let value = held_value(&program, held, public, purpose, target, target_bytes)?;
    sig_object(SigAlg::MlDsa87, value, author, created, purpose, target)
}

/// The program `$PUB_SIGNER` names, if it names one.
/// Only an absolute path counts, so that no directory on `PATH` decides
/// which program is handed the signing requests.
pub(crate) fn signer_program() -> Option<String> {
    std::env::var(SIGNER_VAR)
        .ok()
        .filter(|p| std::path::Path::new(p).is_absolute())
}

/// An ML-DSA-87 signature by the KMS key `held`, whose public key is
/// `public`, over `target_bytes` for `purpose`, made by `program`: kept
/// only once it verifies, as `pub sign --attach` checks.
pub(crate) fn held_value(
    program: &str,
    held: &str,
    public: &[u8],
    purpose: &str,
    target: &Cid,
    target_bytes: &[u8],
) -> Result<Vec<u8>, String> {
    let request = publet_core::prepare(held, public, target, purpose, target_bytes)
        .map_err(|e| e.to_string())?;
    let hex = run_signer(program, &signer_input(&request.to_json(), target_bytes)?)?;
    let signature = from_hex(hex.trim()).ok_or(format!(
        "{SIGNER_VAR} ({program}) did not print a hexadecimal signature"
    ))?;
    publet_core::attach(&request, target, target_bytes, &signature)
        .map_err(|e| format!("{SIGNER_VAR} ({program}): {e}; nothing was stored"))
}

/// What a `$PUB_SIGNER` program reads: the request, and `target`, the
/// object's bytes in base64.
fn signer_input(request: &str, target_bytes: &[u8]) -> Result<String, String> {
    let mut value: serde_json::Value =
        serde_json::from_str(request).map_err(|e| format!("a request pub cannot read: {e}"))?;
    let fields = value
        .as_object_mut()
        .ok_or("a request that is not a JSON object")?;
    fields.insert(
        "target".to_owned(),
        serde_json::Value::String(base64(target_bytes)),
    );
    Ok(value.to_string())
}

/// `bytes` in standard base64, padded (RFC 4648, Section 4).
fn base64(bytes: &[u8]) -> String {
    const ALPHABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for chunk in bytes.chunks(3) {
        let byte = |i: usize| u32::from(chunk.get(i).copied().unwrap_or(0));
        let n = byte(0) << 16 | byte(1) << 8 | byte(2);
        for i in 0..4 {
            let sextet = (n >> (18 - 6 * i) & 63) as usize;
            match ALPHABET.get(sextet) {
                Some(&c) if i <= chunk.len() => out.push(char::from(c)),
                _ => out.push('='),
            }
        }
    }
    out
}

/// What `program` prints with `request` on its stdin, if it exits 0.
fn run_signer(program: &str, request: &str) -> Result<String, String> {
    use std::io::Write as _;
    let mut child = std::process::Command::new(program)
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::inherit())
        .spawn()
        .map_err(|e| format!("cannot run {SIGNER_VAR} ({program}): {e}"))?;
    child
        .stdin
        .take()
        .ok_or("no stdin")?
        .write_all(request.as_bytes())
        .map_err(|e| format!("cannot write to {SIGNER_VAR} ({program}): {e}"))?;
    let out = child
        .wait_with_output()
        .map_err(|e| format!("{SIGNER_VAR} ({program}): {e}"))?;
    if !out.status.success() {
        return Err(format!(
            "{SIGNER_VAR} ({program}) failed ({}); nothing was stored",
            out.status
        ));
    }
    String::from_utf8(out.stdout).map_err(|_| format!("{SIGNER_VAR} ({program}) printed no text"))
}

/// Say on stderr that a signature is about to be made with a legacy key,
/// and how to move off it. `pub sign --target` and `make public` call it.
/// Signing still goes ahead (see [`sign_value`]).
pub(crate) fn warn_if_legacy(alg: SigAlg) {
    if alg.is_legacy() {
        eprintln!(
            "warning: signing with a legacy {} key; run `pub key succeed` to move this \
             workspace to an ML-DSA-87 key",
            alg.id()
        );
    }
}

fn sign_target(
    ws: &Workspace,
    here: &std::path::Path,
    purpose: &str,
    target: &str,
    created: &str,
) -> Result<(), String> {
    let target_cid: Cid = target
        .parse()
        .map_err(|_| format!("--target is not a CID: {target}"))?;
    if let Some(held) = key_ref(ws) {
        return Err(format!(
            "this workspace's key is held in a KMS ({held}): sign with `pub sign --prepare` \
             and `pub sign --attach`"
        ));
    }

    let store = ws.store()?;
    let Some(target_bytes) = store.get(&target_cid).map_err(|e| e.to_string())? else {
        return Err(format!(
            "{target_cid} is not an object this workspace's store holds, so there \
             are no canonical bytes to sign. Signing a Section 6.2 raw content \
             identifier (code, for instance) needs its own decision about what \
             bytes a signature covers -- the source text `pub-code-tree` spans, \
             or the identifier string itself -- which has not been made yet."
        ));
    };

    let author = ws
        .get("author")
        .ok_or("no author configured; run `pub sign --generate-key` first")?;
    let (alg, _) = read_key_file(&key_path(here))?;
    warn_if_legacy(alg);
    let (cid, bytes) = signature(
        here,
        None,
        &author,
        created,
        purpose,
        &target_cid,
        &target_bytes,
    )?;
    store.put(&cid, &bytes).map_err(|e| e.to_string())?;

    println!("{cid}");
    Ok(())
}

#[cfg(test)]
mod tests {

    #[test]
    fn base64_is_rfc_4648s() {
        for (bytes, text) in [
            ("", ""),
            ("f", "Zg=="),
            ("fo", "Zm8="),
            ("foo", "Zm9v"),
            ("foob", "Zm9vYg=="),
            ("fooba", "Zm9vYmE="),
            ("foobar", "Zm9vYmFy"),
        ] {
            assert_eq!(super::base64(bytes.as_bytes()), text);
        }
        assert_eq!(super::base64(&[0xfb, 0xff]), "+/8=");
    }

    #[test]
    fn a_signer_reads_the_request_and_its_target() {
        let input = super::signer_input(r#"{"version":1,"mu":"00"}"#, b"foobar").unwrap();
        let value: serde_json::Value = serde_json::from_str(&input).unwrap();
        assert_eq!(value["target"], "Zm9vYmFy");
        assert_eq!(value["version"], 1);
        assert!(super::signer_input("[]", b"").is_err());
        assert!(super::signer_input("not json", b"").is_err());
    }
    use publet_core::cbor::Value;

    use super::*;

    fn workspace() -> (tempfile::TempDir, Workspace) {
        let dir = tempfile::tempdir().unwrap();
        let ws = Workspace::create(dir.path()).unwrap();
        (dir, ws)
    }

    #[test]
    fn a_produced_signature_verifies_against_the_generated_keys_public_half() {
        let (dir, ws) = workspace();
        generate(
            &ws,
            dir.path(),
            Some("human".to_owned()),
            None,
            "2026-09-16T00:00:00Z",
        )
        .unwrap();

        let author = ws.get("author").unwrap();
        let key_cid: Cid = author.parse().unwrap();

        // Each block opens and drops its own store handle: `redb` holds an
        // exclusive lock on the file, and `sign_target` below opens its
        // own, so this test must never hold one open across that call.
        let (pubkey, target_bytes, target_cid) = {
            let store = ws.store().unwrap();
            let key_bytes = store.get(&key_cid).unwrap().unwrap();
            let key_object = Object::parse(&key_bytes).unwrap().verify(&key_cid).unwrap();
            let Some(Value::Bytes(pubkey)) = key_object.object().body().get("pubkey").cloned()
            else {
                panic!("pubkey is not bytes");
            };

            let target_bytes = Object::builder("claim.prose", &author)
                .created("2026-09-16T00:00:00Z")
                .field("content", Value::Text("a test claim".into()))
                .build()
                .unwrap();
            let target_cid = Cid::of(&target_bytes, HashAlg::Sha2_256);
            store.put(&target_cid, &target_bytes).unwrap();
            (pubkey, target_bytes, target_cid)
        };

        sign_target(
            &ws,
            dir.path(),
            "authored",
            &target_cid.to_string(),
            "2026-09-16T00:00:00Z",
        )
        .unwrap();

        let (signature, purpose) = {
            let store = ws.store().unwrap();
            let sig_cid = store
                .cids()
                .unwrap()
                .into_iter()
                .filter_map(|c| c.parse::<Cid>().ok())
                .find(|c| *c != key_cid && *c != target_cid)
                .expect("a sig object was stored");
            let sig_bytes = store.get(&sig_cid).unwrap().unwrap();
            let sig_object = Object::parse(&sig_bytes).unwrap().verify(&sig_cid).unwrap();
            let body = sig_object.object().body();
            let Some(Value::Bytes(signature)) = body.get("value").cloned() else {
                panic!("signature value is not bytes");
            };
            let Some(Value::Text(purpose)) = body.get("purpose").cloned() else {
                panic!("purpose is not text");
            };
            (signature, purpose)
        };
        assert_eq!(purpose, "authored");

        assert!(
            publet_core::verify(
                SigAlg::DEFAULT,
                &pubkey,
                &signature,
                &purpose,
                "authored",
                &target_bytes,
            )
            .is_ok()
        );
    }

    #[test]
    fn generate_refuses_to_overwrite_an_existing_key() {
        let (dir, ws) = workspace();
        generate(
            &ws,
            dir.path(),
            Some("human".to_owned()),
            None,
            "2026-09-16T00:00:00Z",
        )
        .unwrap();
        let err = generate(
            &ws,
            dir.path(),
            Some("human".to_owned()),
            None,
            "2026-09-16T00:00:00Z",
        )
        .unwrap_err();
        assert!(err.contains("already exists"));
    }

    #[test]
    fn signing_an_object_the_store_does_not_hold_is_refused() {
        let (dir, ws) = workspace();
        generate(
            &ws,
            dir.path(),
            Some("human".to_owned()),
            None,
            "2026-09-16T00:00:00Z",
        )
        .unwrap();
        let not_held = Cid::of(b"never stored", HashAlg::Sha2_256).to_string();
        let err = sign_target(
            &ws,
            dir.path(),
            "authored",
            &not_held,
            "2026-09-16T00:00:00Z",
        )
        .unwrap_err();
        assert!(err.contains("is not an object this workspace's store holds"));
    }
}
