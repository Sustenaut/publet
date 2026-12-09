//! `pub sign`: generate a signing key, rotate it, or sign a stored object.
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
    let mut expect = None;
    let mut principal = None;
    let mut label = None;
    let mut purpose = None;
    let mut target = None;
    let mut created: Option<String> = None;

    for arg in args {
        if arg == "--generate-key" {
            do_generate = true;
        } else if arg == "--rotate" {
            do_rotate = true;
        } else if arg == "--restore-key" {
            do_restore = true;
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
        } else {
            return Err(format!("unknown argument: {arg}"));
        }
    }

    if [do_generate, do_rotate, do_restore]
        .iter()
        .filter(|&&on| on)
        .count()
        > 1
    {
        return Err(
            "--generate-key, --rotate and --restore-key are different commands; give one"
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
        return rotate(&ws, &here, principal, label.as_deref(), &created);
    }

    let purpose = purpose
        .ok_or("--purpose is required; a signature covers a stated purpose (Section 4.4)")?;
    let target = target.ok_or("--target is required: the CID of the object to sign")?;
    sign_target(&ws, &here, &purpose, &target, &created)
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

fn key_path(here: &std::path::Path) -> std::path::PathBuf {
    here.join(DIR).join(KEY_FILE)
}

fn generate(
    ws: &Workspace,
    here: &std::path::Path,
    principal: Option<String>,
    label: Option<&str>,
    created: &str,
) -> Result<(), String> {
    let principal = principal.ok_or(format!(
        "--principal is required: one of {}",
        PRINCIPALS.join(", ")
    ))?;
    if !PRINCIPALS.contains(&principal.as_str()) {
        return Err(format!("unknown principal: {principal}"));
    }

    let path = key_path(here);
    if path.exists() {
        return Err(format!(
            "{} already exists; this command will not overwrite a signing key. \
             Rotation is a signed `key` object naming `rotates` (Section 10.5), \
             not a silent replacement of the file.",
            path.display()
        ));
    }

    // The key object's own author is the non-circular resolution of
    // Section 10.1's `author: <self>` -- see the module doc comment.
    let (seed, cid, bytes) = new_key(&principal, label, None, created)?;

    let store = ws.store()?;
    store.put(&cid, &bytes).map_err(|e| e.to_string())?;

    write_key_file(&path, &seed)?;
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

/// Rebuild the key object of the secret already in `.publet/signing.key`
/// (one restored from a backup, which holds the secret alone): the object is
/// a function of the secret, the principal, the label and the creation time
/// it was made with, so given those it is the same object, with the same
/// identifier, and `author` names it again. `--expect` is the identifier it
/// must come to; nothing is changed when it does not.
fn restore(
    ws: &Workspace,
    here: &std::path::Path,
    principal: Option<String>,
    label: Option<&str>,
    created: Option<&str>,
    expect: Option<&str>,
) -> Result<(), String> {
    let path = key_path(here);
    let seed = read_key_file(&path).map_err(|e| format!("nothing to restore: {e}"))?;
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
        if object.kind() != "key" {
            return Err(format!(
                "{} is a {}, not a key",
                file.display(),
                object.kind()
            ));
        }
        let held = publet_core::verifying_key(SigAlg::Ed25519, &seed).map_err(|e| e.to_string())?;
        match object.body().get("pubkey") {
            Some(Value::Bytes(stated)) if *stated == held => {}
            _ => {
                return Err(format!(
                    "the secret at {} is not the secret of {wanted}, the key {} describes; \
                     nothing was changed",
                    path.display(),
                    file.display()
                ));
            }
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
        let (cid, bytes) = key_object(&seed, &principal, label, None, created)?;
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
    if let Some(author) = ws.get("author")
        && author != cid.to_string()
        && let Ok(named) = author.parse::<Cid>()
        && store
            .get(&named)
            .map_err(|e| e.to_string())?
            .and_then(|b| Object::parse(&b).ok())
            .is_some_and(|o| o.peek().kind() == "key")
    {
        return Err(format!(
            "`author` names the key {author}, and this secret's key is {cid}; nothing was changed"
        ));
    }
    store.put(&cid, &bytes).map_err(|e| e.to_string())?;
    ws.set("author", &cid.to_string())?;
    println!("key      {cid}");
    println!("restored from {}", path.display());
    Ok(())
}

/// The key object of `seed`: (key object CID, key object bytes).
fn key_object(
    seed: &[u8; 32],
    principal: &str,
    label: Option<&str>,
    rotates: Option<&Cid>,
    created: &str,
) -> Result<(Cid, Vec<u8>), String> {
    let pubkey = publet_core::verifying_key(SigAlg::Ed25519, seed).map_err(|e| e.to_string())?;
    let self_author = Cid::of(&pubkey, HashAlg::Sha2_256);
    let mut builder = Object::builder("key", &self_author.to_string())
        .created(created)
        .field("alg", Value::Text("ed25519".to_owned()))
        .field("pubkey", Value::Bytes(pubkey))
        .field("principal", Value::Text(principal.to_owned()));
    if let Some(label) = label {
        builder = builder.field("label", Value::Text(label.to_owned()));
    }
    if let Some(previous) = rotates {
        builder = builder.field("rotates", Value::Text(previous.to_string()));
    }
    let bytes = builder.build().map_err(|e| e.to_string())?;
    Ok((Cid::of(&bytes, HashAlg::Sha2_256), bytes))
}

/// A new key object for a fresh secret, rotating from `rotates` if given:
/// (seed, key object CID, key object bytes).
fn new_key(
    principal: &str,
    label: Option<&str>,
    rotates: Option<&Cid>,
    created: &str,
) -> Result<([u8; 32], Cid, Vec<u8>), String> {
    let mut seed = [0u8; 32];
    getrandom::getrandom(&mut seed)
        .map_err(|e| format!("could not read system randomness: {e}"))?;
    let (cid, bytes) = key_object(&seed, principal, label, rotates, created)?;
    Ok((seed, cid, bytes))
}

/// A `sig` object (Section 4.4) by the key `author` with `seed`.
fn sig_with(
    seed: &[u8; 32],
    author: &str,
    created: &str,
    purpose: &str,
    target: &Cid,
    target_bytes: &[u8],
) -> Result<(Cid, Vec<u8>), String> {
    let value = publet_core::sign(SigAlg::Ed25519, seed, purpose, target_bytes)
        .map_err(|e| e.to_string())?;
    let bytes = Object::builder("sig", author)
        .created(created)
        .field("target", Value::Text(target.to_string()))
        .field("alg", Value::Text("ed25519".to_owned()))
        .field("value", Value::Bytes(value))
        .field("purpose", Value::Text(purpose.to_owned()))
        .build()
        .map_err(|e| e.to_string())?;
    Ok((Cid::of(&bytes, HashAlg::Sha2_256), bytes))
}

/// Section 10.5 rotation: a new key whose object names the current one in
/// `rotates`, signed by both keys for [`publet_graph::ROTATION_PURPOSE`].
fn rotate(
    ws: &Workspace,
    here: &std::path::Path,
    principal: Option<String>,
    label: Option<&str>,
    created: &str,
) -> Result<(), String> {
    let principal = principal.ok_or(format!(
        "--principal is required: one of {}",
        PRINCIPALS.join(", ")
    ))?;
    if !PRINCIPALS.contains(&principal.as_str()) {
        return Err(format!("unknown principal: {principal}"));
    }
    let path = key_path(here);
    let old_seed = read_key_file(&path).map_err(|e| format!("nothing to rotate: {e}"))?;
    let old = ws
        .get("author")
        .ok_or("no author configured; run `pub sign --generate-key` first")?;
    let old_cid: Cid = old
        .parse()
        .map_err(|_| format!("`author` is not an identifier: {old}"))?;
    let store = ws.store()?;
    // The secret must be the one the current key object states, or the old
    // key's signature would be made by a key nobody can check it against.
    let old_object = store
        .get(&old_cid)
        .map_err(|e| e.to_string())?
        .and_then(|b| Object::parse(&b).ok())
        .ok_or(format!(
            "the current key {old} is not in this workspace's store"
        ))?;
    let stated = match old_object.peek().body().get("pubkey") {
        Some(Value::Bytes(b)) => b.clone(),
        _ => return Err(format!("{old} states no public key")),
    };
    let held = publet_core::verifying_key(SigAlg::Ed25519, &old_seed).map_err(|e| e.to_string())?;
    if stated != held {
        return Err(format!(
            "{} is not the secret of {old}, the key `author` names; nothing was changed",
            path.display()
        ));
    }

    let (new_seed, new_cid, new_bytes) = new_key(&principal, label, Some(&old_cid), created)?;
    let purpose = publet_graph::ROTATION_PURPOSE;
    let (by_new, by_new_bytes) = sig_with(
        &new_seed,
        &new_cid.to_string(),
        created,
        purpose,
        &new_cid,
        &new_bytes,
    )?;
    let (by_old, by_old_bytes) = sig_with(&old_seed, &old, created, purpose, &new_cid, &new_bytes)?;
    for (cid, bytes) in [
        (&new_cid, &new_bytes),
        (&by_new, &by_new_bytes),
        (&by_old, &by_old_bytes),
    ] {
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
    write_key_file(&path, &new_seed)?;
    ws.set("author", &new_cid.to_string())?;

    println!("key      {new_cid}");
    println!("rotates  {old}");
    println!("signed   {by_old} (by {old})");
    println!("signed   {by_new} (by {new_cid})");
    println!("retired  {}", kept.display());
    println!();
    println!("`author` now names the new key. The old key's secret is kept under");
    println!(
        "{}, and everything it signed stays signed by it.",
        retired.display()
    );
    println!("A corpus exports the new key and both signatures when it next publishes.");
    Ok(())
}

fn write_key_file(path: &std::path::Path, seed: &[u8; 32]) -> Result<(), String> {
    let hex = seed.iter().fold(String::new(), |mut acc, b| {
        use std::fmt::Write as _;
        let _ = write!(acc, "{b:02x}");
        acc
    });
    std::fs::write(path, hex + "\n").map_err(|e| e.to_string())?;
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
    read_key_file(path)
}

fn read_key_file(path: &std::path::Path) -> Result<[u8; 32], String> {
    let text = std::fs::read_to_string(path).map_err(|_| {
        format!(
            "no signing key at {}; run `pub sign --generate-key --principal=...` first",
            path.display()
        )
    })?;
    let hex = text.trim();
    if !hex.len().is_multiple_of(2) {
        return Err(format!("{} is malformed", path.display()));
    }
    let bytes: Option<Vec<u8>> = hex
        .as_bytes()
        .chunks(2)
        .map(|c| {
            std::str::from_utf8(c)
                .ok()
                .and_then(|pair| u8::from_str_radix(pair, 16).ok())
        })
        .collect();
    bytes
        .and_then(|b| <[u8; 32]>::try_from(b).ok())
        .ok_or_else(|| format!("{} is malformed", path.display()))
}

/// Whether this workspace holds a secret key to sign with.
pub(crate) fn has_key(here: &std::path::Path) -> bool {
    key_path(here).exists()
}

/// A detached `sig` object (Section 4.4) over `target_bytes`, made with
/// this workspace's secret key, not yet stored.
///
/// # Errors
///
/// Returns a message if there is no key here or signing fails.
pub(crate) fn signature(
    here: &std::path::Path,
    author: &str,
    created: &str,
    purpose: &str,
    target: &Cid,
    target_bytes: &[u8],
) -> Result<(Cid, Vec<u8>), String> {
    let seed = read_key_file(&key_path(here))?;
    sig_with(&seed, author, created, purpose, target, target_bytes)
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
    let (cid, bytes) = signature(here, &author, created, purpose, &target_cid, &target_bytes)?;
    store.put(&cid, &bytes).map_err(|e| e.to_string())?;

    println!("{cid}");
    Ok(())
}

#[cfg(test)]
mod tests {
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
                SigAlg::Ed25519,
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
