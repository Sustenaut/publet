//! Object persistence with declared sets, tombstones, and integrity scans.
//!
//! Two rules from Section 13.2 are enforced here rather than left to
//! callers, because both fail silently otherwise:
//!
//! * **Stored bytes always match their identifier.** Verified on write and
//!   re-verified by [`Store::scan`], so a corrupted file is found rather
//!   than served.
//! * **A declared member cannot be deleted silently.** Ceasing to serve
//!   something inside a declared set requires a published tombstone.
//!   Garbage collection therefore cannot touch declared members at all.

use std::collections::BTreeSet;
use std::path::Path;

use publet_algorithms::membership::Membership;
use publet_core::{Cid, HashAlg, Object, cbor::Value};
use redb::{
    Database, ReadableDatabase as _, ReadableTable as _, ReadableTableMetadata as _,
    TableDefinition,
};

use crate::StoreError;

/// Objects, keyed by identifier.
const OBJECTS: TableDefinition<'_, &str, &[u8]> = TableDefinition::new("objects");
/// Blobs, keyed by identifier (Section 4.7). Kept apart from objects
/// because a blob is not one: it has no header to parse, and everything
/// that walks the object table expects every entry to have one.
const BLOBS: TableDefinition<'_, &str, &[u8]> = TableDefinition::new("blobs");
/// Domain manifests the node has declared it serves.
const DECLARED: TableDefinition<'_, &str, &[u8]> = TableDefinition::new("declared");
/// Membership of each declared domain, as newline-separated identifiers.
const MEMBERS: TableDefinition<'_, &str, &str> = TableDefinition::new("members");
/// Tombstones, keyed by the identifier they disclose the removal of.
const TOMBSTONES: TableDefinition<'_, &str, &[u8]> = TableDefinition::new("tombstones");
/// Timestamp attestations, keyed by the identifier they cover.
const TIMESTAMPS: TableDefinition<'_, &str, &str> = TableDefinition::new("timestamps");
/// Generation records, keyed by the domain identifier, a NUL, and a
/// zero-padded index, so lexicographic order matches numeric order.
const GENERATIONS: TableDefinition<'_, &str, &[u8]> = TableDefinition::new("generations");
/// The `sig` objects held, keyed by the identifier each signs, a NUL and
/// its own identifier, each with its author: so a target's signatures are
/// one range read, not a walk of every object (Section 14.1.1).
const SIGNATURES: TableDefinition<'_, &str, &str> = TableDefinition::new("signatures");
/// Facts about the store itself, such as which indexes it has built.
const META: TableDefinition<'_, &str, &str> = TableDefinition::new("meta");
/// The `META` key saying [`SIGNATURES`] covers every object held.
const SIGNATURES_BUILT: &str = "signatures-index";

/// An object whose stored bytes no longer match its key.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Corruption {
    /// The identifier the object is stored under.
    pub stored_as: String,
    /// The identifier its bytes actually have.
    pub actual: String,
}

/// A persistent object store.
#[derive(Debug)]
pub struct Store {
    db: Database,
}

impl Store {
    /// Open or create a store at `path`.
    ///
    /// # Examples
    ///
    /// ```
    /// use publet_core::{Cid, HashAlg};
    /// use publet_store::{Store, StoreError};
    ///
    /// let dir = tempfile::tempdir()?;
    /// let path = dir.path().join("objects.redb");
    /// let bytes = b"an object".to_vec();
    /// let cid = Cid::of(&bytes, HashAlg::Sha2_256);
    ///
    /// let store = Store::open(&path)?;
    /// store.put(&cid, &bytes)?;
    ///
    /// // While one handle holds the file, a second open of it is refused.
    /// assert!(matches!(Store::open(&path), Err(StoreError::Locked { .. })));
    ///
    /// // Once the first is dropped, the file opens again with what was put.
    /// drop(store);
    /// assert!(Store::open(&path)?.contains(&cid)?);
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    ///
    /// # Errors
    ///
    /// Returns [`StoreError::Locked`] if the store is already open, in
    /// another process or through another `Store` in this one, or
    /// [`StoreError::Database`] if the file cannot be opened or its tables
    /// cannot be made.
    pub fn open(path: &Path) -> Result<Self, StoreError> {
        let db = Database::create(path).map_err(|e| match e {
            redb::DatabaseError::DatabaseAlreadyOpen => StoreError::Locked {
                path: path.display().to_string(),
            },
            other => StoreError::Database(other.to_string()),
        })?;
        // Creating the tables up front means every read path can assume
        // they exist, rather than treating "absent" and "empty" separately.
        let tx = db.begin_write()?;
        {
            let _ = tx.open_table(OBJECTS)?;
            let _ = tx.open_table(BLOBS)?;
            let _ = tx.open_table(DECLARED)?;
            let _ = tx.open_table(MEMBERS)?;
            let _ = tx.open_table(TOMBSTONES)?;
            let _ = tx.open_table(GENERATIONS)?;
            let _ = tx.open_table(TIMESTAMPS)?;
            let _ = tx.open_table(SIGNATURES)?;
            let mut meta = tx.open_table(META)?;
            // A store made before the index existed gets it built once, here.
            if meta.get(SIGNATURES_BUILT)?.is_none() {
                let objects = tx.open_table(OBJECTS)?;
                let mut signatures = tx.open_table(SIGNATURES)?;
                for entry in objects.iter()? {
                    let (key, value) = entry?;
                    if let Some((target, author)) = signed(value.value()) {
                        signatures.insert(
                            signature_key(&target, key.value()).as_str(),
                            author.as_str(),
                        )?;
                    }
                }
                meta.insert(SIGNATURES_BUILT, "1")?;
            }
        }
        tx.commit()?;
        Ok(Self { db })
    }

    /// Store an object, verifying its bytes against `cid`.
    ///
    /// # Examples
    ///
    /// ```
    /// use publet_core::{Cid, HashAlg};
    /// use publet_store::{Store, StoreError};
    ///
    /// let dir = tempfile::tempdir()?;
    /// let store = Store::open(&dir.path().join("objects.redb"))?;
    /// let bytes = b"an object".to_vec();
    /// let cid = Cid::of(&bytes, HashAlg::Sha2_256);
    ///
    /// store.put(&cid, &bytes)?;
    /// assert_eq!(store.get(&cid)?, Some(bytes));
    ///
    /// // Bytes that do not hash to the identifier are refused, and not stored.
    /// let other = Cid::of(b"another object", HashAlg::Sha2_256);
    /// let refused = store.put(&other, b"something else");
    /// assert!(matches!(refused, Err(StoreError::IdentifierMismatch { .. })));
    /// assert!(!store.contains(&other)?);
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    ///
    /// # Errors
    ///
    /// Returns [`StoreError::IdentifierMismatch`] if the bytes do not hash
    /// to `cid`, or [`StoreError::Database`] on a write failure.
    pub fn put(&self, cid: &Cid, bytes: &[u8]) -> Result<(), StoreError> {
        if !cid.verifies(bytes) {
            return Err(StoreError::IdentifierMismatch {
                claimed: cid.to_string(),
                actual: Cid::of(bytes, cid.alg()).to_string(),
            });
        }
        let key = cid.to_string();
        let tx = self.db.begin_write()?;
        {
            let mut table = tx.open_table(OBJECTS)?;
            table.insert(key.as_str(), bytes)?;
            if let Some((target, author)) = signed(bytes) {
                let mut signatures = tx.open_table(SIGNATURES)?;
                signatures.insert(signature_key(&target, &key).as_str(), author.as_str())?;
            }
        }
        tx.commit()?;
        Ok(())
    }

    /// The `sig` objects held that sign `target`, each with its author's
    /// identifier.
    ///
    /// For a key, the list also holds the key links
    /// ([`KEY_LINK`](publet_graph::KEY_LINK), Section 10.5) whose `to` is
    /// that key, each with its author's identifier. A key link names the
    /// earlier key that `target` continues. The entries are in the order of
    /// their own identifiers.
    ///
    /// # Examples
    ///
    /// ```
    /// use publet_core::{Cid, HashAlg, Object, cbor::Value};
    /// use publet_store::Store;
    ///
    /// let dir = tempfile::tempdir()?;
    /// let store = Store::open(&dir.path().join("objects.redb"))?;
    /// let name = |text: &str| Cid::of(text.as_bytes(), HashAlg::Sha2_256);
    /// let claim = name("a claim");
    /// let key = name("a key");
    ///
    /// let sig = Object::builder("sig", &key.to_string())
    ///     .created("2026-11-05T12:00:00Z")
    ///     .field("target", Value::Text(claim.to_string()))
    ///     .field("purpose", Value::Text("authored".into()))
    ///     .build()?;
    /// let sig_cid = Cid::of(&sig, HashAlg::Sha2_256);
    /// store.put(&sig_cid, &sig)?;
    /// assert_eq!(
    ///     store.signatures_of(&claim.to_string())?,
    ///     vec![(sig_cid.to_string(), key.to_string())]
    /// );
    ///
    /// // A key link is listed under the key in its `to`, not its `from`.
    /// let earlier = name("an earlier key");
    /// let link = Object::builder(publet_graph::KEY_LINK, &key.to_string())
    ///     .created("2026-11-05T12:00:00Z")
    ///     .field("from", Value::Text(earlier.to_string()))
    ///     .field("to", Value::Text(key.to_string()))
    ///     .build()?;
    /// let link_cid = Cid::of(&link, HashAlg::Sha2_256);
    /// store.put(&link_cid, &link)?;
    /// assert_eq!(
    ///     store.signatures_of(&key.to_string())?,
    ///     vec![(link_cid.to_string(), key.to_string())]
    /// );
    /// assert!(store.signatures_of(&earlier.to_string())?.is_empty());
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    ///
    /// # Errors
    ///
    /// Returns [`StoreError::Database`] on a read failure.
    ///
    /// # Complexity
    ///
    /// One range read of an index that is kept as objects are put and
    /// removed. It does not walk the objects held.
    pub fn signatures_of(&self, target: &str) -> Result<Vec<(String, String)>, StoreError> {
        let tx = self.db.begin_read()?;
        let table = tx.open_table(SIGNATURES)?;
        let from = format!("{target}\u{0}");
        let to = format!("{target}\u{1}");
        let mut out = Vec::new();
        for entry in table.range(from.as_str()..to.as_str())? {
            let (key, author) = entry?;
            if let Some((_, sig)) = key.value().split_once('\u{0}') {
                out.push((sig.to_owned(), author.value().to_owned()));
            }
        }
        Ok(out)
    }

    /// Store a blob, verifying its bytes against `cid` (Section 4.7).
    ///
    /// A blob is verified exactly as an object is (R2). It differs only in
    /// that nothing is parsed: a blob says nothing about itself, and the
    /// object that cites it says what it is.
    ///
    /// # Examples
    ///
    /// ```
    /// use publet_core::{Cid, HashAlg};
    /// use publet_store::Store;
    ///
    /// let dir = tempfile::tempdir()?;
    /// let store = Store::open(&dir.path().join("objects.redb"))?;
    /// let bytes = b"%PDF-1.7 a dataset".to_vec();
    /// let cid = Cid::of(&bytes, HashAlg::Sha2_256);
    ///
    /// store.put_blob(&cid, &bytes)?;
    /// assert_eq!(store.get_blob(&cid)?, Some(bytes));
    ///
    /// // A blob is kept apart from the objects.
    /// assert!(store.get(&cid)?.is_none());
    /// assert!(store.cids()?.is_empty());
    ///
    /// // Bytes that do not hash to the identifier are refused, as for an object.
    /// let other = Cid::of(b"what was cited", HashAlg::Sha2_256);
    /// assert!(store.put_blob(&other, b"something else").is_err());
    /// assert!(store.get_blob(&other)?.is_none());
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    ///
    /// # Errors
    ///
    /// Returns [`StoreError::IdentifierMismatch`] if the bytes do not hash
    /// to `cid`, or [`StoreError::Database`] on a write failure.
    pub fn put_blob(&self, cid: &Cid, bytes: &[u8]) -> Result<(), StoreError> {
        if !cid.verifies(bytes) {
            return Err(StoreError::IdentifierMismatch {
                claimed: cid.to_string(),
                actual: Cid::of(bytes, cid.alg()).to_string(),
            });
        }
        let tx = self.db.begin_write()?;
        {
            let mut table = tx.open_table(BLOBS)?;
            table.insert(cid.to_string().as_str(), bytes)?;
        }
        tx.commit()?;
        Ok(())
    }

    /// Retrieve a blob, re-verifying it against `cid` on the way out.
    ///
    /// Verified on read as well as on write, because a blob is the one
    /// thing a reader cannot check by parsing: bytes changed underneath the
    /// store would otherwise be handed on as though they were what the
    /// citing claim's author signed a reference to.
    ///
    /// # Examples
    ///
    /// ```
    /// use publet_core::{Cid, HashAlg};
    /// use publet_store::Store;
    ///
    /// let dir = tempfile::tempdir()?;
    /// let store = Store::open(&dir.path().join("objects.redb"))?;
    /// let bytes = b"a dataset".to_vec();
    /// let cid = Cid::of(&bytes, HashAlg::Sha2_256);
    /// assert!(store.get_blob(&cid)?.is_none());
    ///
    /// store.put_blob(&cid, &bytes)?;
    /// assert_eq!(store.get_blob(&cid)?, Some(bytes));
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    ///
    /// # Errors
    ///
    /// Returns [`StoreError::IdentifierMismatch`] if the held bytes no
    /// longer match, or [`StoreError::Database`] on a read failure.
    pub fn get_blob(&self, cid: &Cid) -> Result<Option<Vec<u8>>, StoreError> {
        let tx = self.db.begin_read()?;
        let table = tx.open_table(BLOBS)?;
        let Some(held) = table.get(cid.to_string().as_str())? else {
            return Ok(None);
        };
        let bytes = held.value().to_vec();
        if !cid.verifies(&bytes) {
            return Err(StoreError::IdentifierMismatch {
                claimed: cid.to_string(),
                actual: Cid::of(&bytes, cid.alg()).to_string(),
            });
        }
        Ok(Some(bytes))
    }

    /// Every blob identifier held, in sorted order.
    ///
    /// # Examples
    ///
    /// ```
    /// use publet_core::{Cid, HashAlg};
    /// use publet_store::Store;
    ///
    /// let dir = tempfile::tempdir()?;
    /// let store = Store::open(&dir.path().join("objects.redb"))?;
    /// let mut expected = Vec::new();
    /// for text in ["one dataset", "another dataset"] {
    ///     let cid = Cid::of(text.as_bytes(), HashAlg::Sha2_256);
    ///     store.put_blob(&cid, text.as_bytes())?;
    ///     expected.push(cid.to_string());
    /// }
    /// expected.sort();
    /// assert_eq!(store.blobs()?, expected);
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    ///
    /// # Errors
    ///
    /// Returns [`StoreError::Database`] on a read failure.
    pub fn blobs(&self) -> Result<Vec<String>, StoreError> {
        let tx = self.db.begin_read()?;
        let table = tx.open_table(BLOBS)?;
        let mut out = Vec::new();
        for entry in table.iter()? {
            let (key, _) = entry?;
            out.push(key.value().to_owned());
        }
        Ok(out)
    }

    /// Retrieve an object.
    ///
    /// # Examples
    ///
    /// ```
    /// use publet_core::{Cid, HashAlg};
    /// use publet_store::Store;
    ///
    /// let dir = tempfile::tempdir()?;
    /// let store = Store::open(&dir.path().join("objects.redb"))?;
    /// let bytes = b"an object".to_vec();
    /// let cid = Cid::of(&bytes, HashAlg::Sha2_256);
    /// assert_eq!(store.get(&cid)?, None);
    ///
    /// store.put(&cid, &bytes)?;
    /// assert_eq!(store.get(&cid)?, Some(bytes));
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    ///
    /// # Errors
    ///
    /// Returns [`StoreError::Database`] on a read failure.
    pub fn get(&self, cid: &Cid) -> Result<Option<Vec<u8>>, StoreError> {
        let tx = self.db.begin_read()?;
        let table = tx.open_table(OBJECTS)?;
        Ok(table
            .get(cid.to_string().as_str())?
            .map(|v| v.value().to_vec()))
    }

    /// Whether an object is held.
    ///
    /// # Examples
    ///
    /// ```
    /// use publet_core::{Cid, HashAlg};
    /// use publet_store::Store;
    ///
    /// let dir = tempfile::tempdir()?;
    /// let store = Store::open(&dir.path().join("objects.redb"))?;
    /// let bytes = b"an object".to_vec();
    /// let cid = Cid::of(&bytes, HashAlg::Sha2_256);
    /// assert!(!store.contains(&cid)?);
    ///
    /// store.put(&cid, &bytes)?;
    /// assert!(store.contains(&cid)?);
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    ///
    /// # Errors
    ///
    /// Returns [`StoreError::Database`] on a read failure.
    pub fn contains(&self, cid: &Cid) -> Result<bool, StoreError> {
        Ok(self.get(cid)?.is_some())
    }

    /// How many objects are held.
    ///
    /// # Examples
    ///
    /// ```
    /// use publet_core::{Cid, HashAlg};
    /// use publet_store::Store;
    ///
    /// let dir = tempfile::tempdir()?;
    /// let store = Store::open(&dir.path().join("objects.redb"))?;
    /// for text in ["one object", "another object"] {
    ///     store.put(&Cid::of(text.as_bytes(), HashAlg::Sha2_256), text.as_bytes())?;
    /// }
    /// assert_eq!(store.len()?, 2);
    ///
    /// // Blobs are not objects, and are not counted.
    /// store.put_blob(&Cid::of(b"a dataset", HashAlg::Sha2_256), b"a dataset")?;
    /// assert_eq!(store.len()?, 2);
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    ///
    /// # Errors
    ///
    /// Returns [`StoreError::Database`] on a read failure.
    pub fn len(&self) -> Result<u64, StoreError> {
        let tx = self.db.begin_read()?;
        Ok(tx.open_table(OBJECTS)?.len()?)
    }

    /// Whether the store holds nothing.
    ///
    /// # Examples
    ///
    /// ```
    /// use publet_core::{Cid, HashAlg};
    /// use publet_store::Store;
    ///
    /// let dir = tempfile::tempdir()?;
    /// let store = Store::open(&dir.path().join("objects.redb"))?;
    /// assert!(store.is_empty()?);
    ///
    /// let bytes = b"an object".to_vec();
    /// store.put(&Cid::of(&bytes, HashAlg::Sha2_256), &bytes)?;
    /// assert!(!store.is_empty()?);
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    ///
    /// # Errors
    ///
    /// Returns [`StoreError::Database`] on a read failure.
    pub fn is_empty(&self) -> Result<bool, StoreError> {
        Ok(self.len()? == 0)
    }

    /// Every identifier held, in sorted order.
    ///
    /// # Examples
    ///
    /// ```
    /// use publet_core::{Cid, HashAlg};
    /// use publet_store::Store;
    ///
    /// let dir = tempfile::tempdir()?;
    /// let store = Store::open(&dir.path().join("objects.redb"))?;
    /// let mut expected = Vec::new();
    /// for text in ["one object", "another object"] {
    ///     let cid = Cid::of(text.as_bytes(), HashAlg::Sha2_256);
    ///     store.put(&cid, text.as_bytes())?;
    ///     expected.push(cid.to_string());
    /// }
    /// expected.sort();
    /// assert_eq!(store.cids()?, expected);
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    ///
    /// # Errors
    ///
    /// Returns [`StoreError::Database`] on a read failure.
    pub fn cids(&self) -> Result<Vec<String>, StoreError> {
        let tx = self.db.begin_read()?;
        let table = tx.open_table(OBJECTS)?;
        let mut out = Vec::new();
        for entry in table.iter()? {
            let (key, _) = entry?;
            out.push(key.value().to_owned());
        }
        Ok(out)
    }

    /// Declare that this node serves a domain.
    ///
    /// The domain's manifest must already be held, and `members` must hash
    /// to the snapshot root that manifest declares. A domain's membership is
    /// fixed by the domain, not by whatever the node happens to have: a
    /// declaration derived from local inventory would invert that, and
    /// nothing downstream could detect the difference.
    ///
    /// # Examples
    ///
    /// ```
    /// use publet_algorithms::membership::Membership;
    /// use publet_core::{Cid, HashAlg, Object, cbor::Value};
    /// use publet_store::{Store, StoreError};
    ///
    /// let dir = tempfile::tempdir()?;
    /// let store = Store::open(&dir.path().join("objects.redb"))?;
    /// let member = Cid::of(b"a member", HashAlg::Sha2_256);
    /// let members = vec![member.to_string()];
    ///
    /// // A manifest whose snapshot is the membership root of `members`.
    /// let root = Membership::new(members.iter().cloned()).root();
    /// let snapshot = Cid::from_digest(HashAlg::Sha2_256, &root).ok_or("not a digest")?;
    /// let publisher = Cid::of(b"a publisher", HashAlg::Sha2_256);
    /// let manifest = Object::builder("domain", &publisher.to_string())
    ///     .created("2026-09-12T10:00:00Z")
    ///     .field("snapshot", Value::Text(snapshot.to_string()))
    ///     .field("bound", Value::Uint(100))
    ///     .field("size", Value::Uint(1))
    ///     .build()?;
    /// let domain = Cid::of(&manifest, HashAlg::Sha2_256);
    ///
    /// // Without its manifest, a domain cannot be declared.
    /// let refused = store.declare(&domain, &members);
    /// assert!(matches!(refused, Err(StoreError::ManifestNotHeld { .. })));
    ///
    /// store.put(&domain, &manifest)?;
    ///
    /// // Nor with members other than those the manifest fixes.
    /// let inventory = vec![Cid::of(b"something else held", HashAlg::Sha2_256).to_string()];
    /// let refused = store.declare(&domain, &inventory);
    /// assert!(matches!(refused, Err(StoreError::MembershipMismatch { .. })));
    ///
    /// store.declare(&domain, &members)?;
    /// assert_eq!(store.declared()?, vec![domain.to_string()]);
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    ///
    /// # Errors
    ///
    /// Returns [`StoreError::ManifestNotHeld`] if the manifest is absent,
    /// [`StoreError::MalformedManifest`] if it cannot be read, or
    /// [`StoreError::MembershipMismatch`] if the members do not match it.
    /// Returns [`StoreError::Database`] on a read or write failure.
    pub fn declare(&self, domain: &Cid, members: &[String]) -> Result<(), StoreError> {
        let manifest_bytes = self
            .get(domain)?
            .ok_or_else(|| StoreError::ManifestNotHeld {
                domain: domain.to_string(),
            })?;

        let object = Object::parse(&manifest_bytes)
            .map_err(|e| StoreError::MalformedManifest {
                domain: domain.to_string(),
                reason: e.to_string(),
            })?
            .verify(domain)
            .map_err(|e| StoreError::MalformedManifest {
                domain: domain.to_string(),
                reason: e.to_string(),
            })?;

        let manifest = publet_domain::Manifest::from_object(object.object()).map_err(|e| {
            StoreError::MalformedManifest {
                domain: domain.to_string(),
                reason: e.to_string(),
            }
        })?;

        let membership = Membership::new(members.iter().cloned());
        let computed = Cid::from_digest(HashAlg::Sha2_256, &membership.root());
        if computed.as_ref() != Some(&manifest.snapshot) {
            return Err(StoreError::MembershipMismatch {
                computed: computed.map_or_else(|| "<malformed>".to_owned(), |c| c.to_string()),
                expected: manifest.snapshot.to_string(),
            });
        }

        let tx = self.db.begin_write()?;
        {
            let mut declared = tx.open_table(DECLARED)?;
            declared.insert(domain.to_string().as_str(), manifest_bytes.as_slice())?;
            let mut table = tx.open_table(MEMBERS)?;
            table.insert(domain.to_string().as_str(), members.join("\n").as_str())?;
        }
        tx.commit()?;
        Ok(())
    }

    /// The domains this node has declared, in sorted order.
    ///
    /// # Examples
    ///
    /// ```
    /// use publet_core::{Cid, HashAlg};
    /// use publet_store::{Store, StoreError};
    /// # use publet_algorithms::membership::Membership;
    /// # use publet_core::{Object, cbor::Value};
    /// # fn manifest_for(members: &[String]) -> Result<(Cid, Vec<u8>), Box<dyn std::error::Error>> {
    /// #     let root = Membership::new(members.iter().cloned()).root();
    /// #     let snapshot = Cid::from_digest(HashAlg::Sha2_256, &root).ok_or("not a digest")?;
    /// #     let bytes = Object::builder("domain", &Cid::of(b"a publisher", HashAlg::Sha2_256).to_string())
    /// #         .created("2026-09-12T10:00:00Z")
    /// #         .field("snapshot", Value::Text(snapshot.to_string()))
    /// #         .field("bound", Value::Uint(100))
    /// #         .field("size", Value::Uint(1))
    /// #         .build()?;
    /// #     Ok((Cid::of(&bytes, HashAlg::Sha2_256), bytes))
    /// # }
    ///
    /// // `manifest_for` builds a domain manifest whose snapshot covers
    /// // `members`, as the example of `Store::declare` does in full.
    /// let dir = tempfile::tempdir()?;
    /// let store = Store::open(&dir.path().join("objects.redb"))?;
    /// assert!(store.declared()?.is_empty());
    ///
    /// let (domain, manifest) = manifest_for(&[])?;
    /// store.put(&domain, &manifest)?;
    /// store.declare(&domain, &[])?;
    /// assert_eq!(store.declared()?, vec![domain.to_string()]);
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    ///
    /// # Errors
    ///
    /// Returns [`StoreError::Database`] on a read failure.
    pub fn declared(&self) -> Result<Vec<String>, StoreError> {
        let tx = self.db.begin_read()?;
        let table = tx.open_table(DECLARED)?;
        let mut out = Vec::new();
        for entry in table.iter()? {
            let (key, _) = entry?;
            out.push(key.value().to_owned());
        }
        Ok(out)
    }

    /// Everything a declared set commits this node to holding.
    ///
    /// This is the members of every declared domain *and the manifests
    /// themselves*. A manifest is what fixes its domain's membership, so a
    /// node that collected one would lose the ability to describe what it
    /// serves, and its declaration would become unreadable.
    ///
    /// # Examples
    ///
    /// ```
    /// use publet_core::{Cid, HashAlg};
    /// use publet_store::{Store, StoreError};
    /// # use publet_algorithms::membership::Membership;
    /// # use publet_core::{Object, cbor::Value};
    /// # fn manifest_for(members: &[String]) -> Result<(Cid, Vec<u8>), Box<dyn std::error::Error>> {
    /// #     let root = Membership::new(members.iter().cloned()).root();
    /// #     let snapshot = Cid::from_digest(HashAlg::Sha2_256, &root).ok_or("not a digest")?;
    /// #     let bytes = Object::builder("domain", &Cid::of(b"a publisher", HashAlg::Sha2_256).to_string())
    /// #         .created("2026-09-12T10:00:00Z")
    /// #         .field("snapshot", Value::Text(snapshot.to_string()))
    /// #         .field("bound", Value::Uint(100))
    /// #         .field("size", Value::Uint(1))
    /// #         .build()?;
    /// #     Ok((Cid::of(&bytes, HashAlg::Sha2_256), bytes))
    /// # }
    ///
    /// // `manifest_for` builds a domain manifest whose snapshot covers
    /// // `members`, as the example of `Store::declare` does in full.
    /// let dir = tempfile::tempdir()?;
    /// let store = Store::open(&dir.path().join("objects.redb"))?;
    /// let members = vec![Cid::of(b"a member", HashAlg::Sha2_256).to_string()];
    /// let (domain, manifest) = manifest_for(&members)?;
    /// store.put(&domain, &manifest)?;
    /// store.declare(&domain, &members)?;
    ///
    /// // The member, and the manifest that fixes the membership.
    /// let held = store.declared_members()?;
    /// assert!(held.contains(&members[0]));
    /// assert!(held.contains(&domain.to_string()));
    /// assert_eq!(held.len(), 2);
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    ///
    /// # Errors
    ///
    /// Returns [`StoreError::Database`] on a read failure.
    ///
    /// # Complexity
    ///
    /// Reads the membership of every declared domain.
    pub fn declared_members(&self) -> Result<BTreeSet<String>, StoreError> {
        let tx = self.db.begin_read()?;
        let mut out = BTreeSet::new();

        let members = tx.open_table(MEMBERS)?;
        for entry in members.iter()? {
            let (_, value) = entry?;
            out.extend(
                value
                    .value()
                    .split('\n')
                    .filter(|s| !s.is_empty())
                    .map(ToOwned::to_owned),
            );
        }

        let declared = tx.open_table(DECLARED)?;
        for entry in declared.iter()? {
            let (key, _) = entry?;
            out.insert(key.value().to_owned());
        }

        Ok(out)
    }

    /// The members of one declared domain, if it is declared.
    ///
    /// # Examples
    ///
    /// ```
    /// use publet_core::{Cid, HashAlg};
    /// use publet_store::{Store, StoreError};
    /// # use publet_algorithms::membership::Membership;
    /// # use publet_core::{Object, cbor::Value};
    /// # fn manifest_for(members: &[String]) -> Result<(Cid, Vec<u8>), Box<dyn std::error::Error>> {
    /// #     let root = Membership::new(members.iter().cloned()).root();
    /// #     let snapshot = Cid::from_digest(HashAlg::Sha2_256, &root).ok_or("not a digest")?;
    /// #     let bytes = Object::builder("domain", &Cid::of(b"a publisher", HashAlg::Sha2_256).to_string())
    /// #         .created("2026-09-12T10:00:00Z")
    /// #         .field("snapshot", Value::Text(snapshot.to_string()))
    /// #         .field("bound", Value::Uint(100))
    /// #         .field("size", Value::Uint(1))
    /// #         .build()?;
    /// #     Ok((Cid::of(&bytes, HashAlg::Sha2_256), bytes))
    /// # }
    ///
    /// // `manifest_for` builds a domain manifest whose snapshot covers
    /// // `members`, as the example of `Store::declare` does in full.
    /// let dir = tempfile::tempdir()?;
    /// let store = Store::open(&dir.path().join("objects.redb"))?;
    /// let members = vec![Cid::of(b"a member", HashAlg::Sha2_256).to_string()];
    /// let (domain, manifest) = manifest_for(&members)?;
    /// store.put(&domain, &manifest)?;
    /// assert_eq!(store.members_of(&domain)?, None);
    ///
    /// store.declare(&domain, &members)?;
    /// assert_eq!(store.members_of(&domain)?, Some(members));
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    ///
    /// # Errors
    ///
    /// Returns [`StoreError::Database`] on a read failure.
    pub fn members_of(&self, domain: &Cid) -> Result<Option<Vec<String>>, StoreError> {
        let tx = self.db.begin_read()?;
        let table = tx.open_table(MEMBERS)?;
        Ok(table.get(domain.to_string().as_str())?.map(|v| {
            v.value()
                .split('\n')
                .filter(|s| !s.is_empty())
                .map(ToOwned::to_owned)
                .collect()
        }))
    }

    /// Store a generation record for a domain.
    ///
    /// # Examples
    ///
    /// ```
    /// use publet_core::{Cid, HashAlg};
    /// use publet_store::Store;
    ///
    /// let dir = tempfile::tempdir()?;
    /// let store = Store::open(&dir.path().join("objects.redb"))?;
    /// let domain = Cid::of(b"a domain's manifest", HashAlg::Sha2_256);
    ///
    /// // The record is kept as given: the store neither parses nor checks it.
    /// store.put_generation(&domain, 0, b"the genesis record")?;
    /// assert_eq!(store.generation(&domain, 0)?.as_deref(), Some(&b"the genesis record"[..]));
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    ///
    /// # Errors
    ///
    /// Returns [`StoreError::Database`] on a write failure.
    pub fn put_generation(
        &self,
        domain: &Cid,
        index: u64,
        record: &[u8],
    ) -> Result<(), StoreError> {
        let tx = self.db.begin_write()?;
        {
            let mut table = tx.open_table(GENERATIONS)?;
            table.insert(generation_key(domain, index).as_str(), record)?;
        }
        tx.commit()?;
        Ok(())
    }

    /// One generation record.
    ///
    /// # Examples
    ///
    /// ```
    /// use publet_core::{Cid, HashAlg};
    /// use publet_store::Store;
    ///
    /// let dir = tempfile::tempdir()?;
    /// let store = Store::open(&dir.path().join("objects.redb"))?;
    /// let domain = Cid::of(b"a domain's manifest", HashAlg::Sha2_256);
    /// store.put_generation(&domain, 0, b"the genesis record")?;
    ///
    /// assert_eq!(store.generation(&domain, 0)?.as_deref(), Some(&b"the genesis record"[..]));
    /// assert_eq!(store.generation(&domain, 1)?, None);
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    ///
    /// # Errors
    ///
    /// Returns [`StoreError::Database`] on a read failure.
    pub fn generation(&self, domain: &Cid, index: u64) -> Result<Option<Vec<u8>>, StoreError> {
        let tx = self.db.begin_read()?;
        let table = tx.open_table(GENERATIONS)?;
        Ok(table
            .get(generation_key(domain, index).as_str())?
            .map(|v| v.value().to_vec()))
    }

    /// The highest generation index held for a domain, or `None` if none
    /// is held.
    ///
    /// # Examples
    ///
    /// ```
    /// use publet_core::{Cid, HashAlg};
    /// use publet_store::Store;
    ///
    /// let dir = tempfile::tempdir()?;
    /// let store = Store::open(&dir.path().join("objects.redb"))?;
    /// let domain = Cid::of(b"a domain's manifest", HashAlg::Sha2_256);
    /// assert_eq!(store.head_generation(&domain)?, None);
    ///
    /// store.put_generation(&domain, 0, b"the genesis record")?;
    /// assert_eq!(store.head_generation(&domain)?, Some(0));
    ///
    /// // The highest index held, not a count: 1 is missing here.
    /// store.put_generation(&domain, 2, b"a later record")?;
    /// assert_eq!(store.head_generation(&domain)?, Some(2));
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    ///
    /// # Errors
    ///
    /// Returns [`StoreError::Database`] on a read failure.
    ///
    /// # Complexity
    ///
    /// Reads the key of every generation record held, for every domain, not only
    /// this one's.
    pub fn head_generation(&self, domain: &Cid) -> Result<Option<u64>, StoreError> {
        let tx = self.db.begin_read()?;
        let table = tx.open_table(GENERATIONS)?;
        let prefix = format!("{domain}\u{0}");
        let mut head = None;
        for entry in table.iter()? {
            let (key, _) = entry?;
            let key = key.value().to_owned();
            if let Some(rest) = key.strip_prefix(&prefix)
                && let Ok(index) = rest.trim_start_matches('0').parse::<u64>()
            {
                head = Some(head.map_or(index, |h: u64| h.max(index)));
            } else if key.starts_with(&prefix) {
                head = Some(head.unwrap_or(0));
            }
        }
        Ok(head)
    }

    /// Identifiers added by the generations in `(from, to]`, in the order
    /// of the generations.
    ///
    /// A generation not held, or a record that does not parse as a
    /// generation record, adds nothing.
    ///
    /// # Examples
    ///
    /// ```
    /// use publet_core::{Cid, HashAlg, Object, cbor::Value};
    /// use publet_store::Store;
    ///
    /// let dir = tempfile::tempdir()?;
    /// let store = Store::open(&dir.path().join("objects.redb"))?;
    /// let name = |text: &str| Cid::of(text.as_bytes(), HashAlg::Sha2_256);
    /// let domain = name("a domain's manifest");
    /// let added = name("a new member");
    ///
    /// let record = Object::builder("generation", &name("the publisher's key").to_string())
    ///     .created("2026-10-05T00:00:00Z")
    ///     .field("domain", Value::Text(domain.to_string()))
    ///     .field("index", Value::Uint(1))
    ///     .field("parent", Value::Text(name("the genesis record").to_string()))
    ///     .field("snapshot", Value::Text(name("the root").to_string()))
    ///     .field("added", Value::Array(vec![Value::Text(added.to_string())]))
    ///     .build()?;
    /// store.put_generation(&domain, 1, &record)?;
    ///
    /// // `from` is left out and `to` is taken in.
    /// assert_eq!(store.added_between(&domain, 0, 1)?, vec![added.to_string()]);
    /// assert!(store.added_between(&domain, 1, 2)?.is_empty());
    ///
    /// // A record that does not parse as a generation adds nothing.
    /// store.put_generation(&domain, 2, b"not a generation record")?;
    /// assert!(store.added_between(&domain, 1, 2)?.is_empty());
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    ///
    /// # Errors
    ///
    /// Returns [`StoreError::Database`] on a read failure.
    ///
    /// # Panics
    ///
    /// Panics if `from` is `u64::MAX` and overflow checks are on, as they
    /// are in a debug build.
    ///
    /// # Complexity
    ///
    /// Looks up every index from `from + 1` to `to`, held or not, so the cost
    /// grows with `to - from`. Each record found is parsed.
    pub fn added_between(
        &self,
        domain: &Cid,
        from: u64,
        to: u64,
    ) -> Result<Vec<String>, StoreError> {
        let mut out = Vec::new();
        for index in (from + 1)..=to {
            let Some(bytes) = self.generation(domain, index)? else {
                continue;
            };
            let Ok(parsed) = Object::parse(&bytes) else {
                continue;
            };
            if let Ok(record) = publet_domain::Generation::from_object(parsed.peek()) {
                out.extend(record.added.iter().map(ToString::to_string));
            }
        }
        Ok(out)
    }

    /// Stop serving a declared domain (Section 14.6).
    ///
    /// A node reducing its declared set must publish the new set before
    /// ceasing service, so that other mirrors can acquire the difference
    /// rather than discovering the gap when a request fails. The
    /// declaration is therefore withdrawn first and the objects only become
    /// collectable afterwards.
    ///
    /// Returns whether the domain was declared.
    ///
    /// # Examples
    ///
    /// ```
    /// use publet_core::{Cid, HashAlg};
    /// use publet_store::{Store, StoreError};
    /// # use publet_algorithms::membership::Membership;
    /// # use publet_core::{Object, cbor::Value};
    /// # fn manifest_for(members: &[String]) -> Result<(Cid, Vec<u8>), Box<dyn std::error::Error>> {
    /// #     let root = Membership::new(members.iter().cloned()).root();
    /// #     let snapshot = Cid::from_digest(HashAlg::Sha2_256, &root).ok_or("not a digest")?;
    /// #     let bytes = Object::builder("domain", &Cid::of(b"a publisher", HashAlg::Sha2_256).to_string())
    /// #         .created("2026-09-12T10:00:00Z")
    /// #         .field("snapshot", Value::Text(snapshot.to_string()))
    /// #         .field("bound", Value::Uint(100))
    /// #         .field("size", Value::Uint(1))
    /// #         .build()?;
    /// #     Ok((Cid::of(&bytes, HashAlg::Sha2_256), bytes))
    /// # }
    ///
    /// // `manifest_for` builds a domain manifest whose snapshot covers
    /// // `members`, as the example of `Store::declare` does in full.
    /// let dir = tempfile::tempdir()?;
    /// let store = Store::open(&dir.path().join("objects.redb"))?;
    /// let members = vec![Cid::of(b"a member", HashAlg::Sha2_256).to_string()];
    /// let (domain, manifest) = manifest_for(&members)?;
    /// store.put(&domain, &manifest)?;
    /// store.declare(&domain, &members)?;
    ///
    /// assert!(store.undeclare(&domain)?);
    /// assert!(store.declared()?.is_empty());
    /// assert!(store.declared_members()?.is_empty());
    ///
    /// // Withdrawing a domain that is not declared changes nothing.
    /// assert!(!store.undeclare(&domain)?);
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    ///
    /// # Errors
    ///
    /// Returns [`StoreError::Database`] on a write failure.
    pub fn undeclare(&self, domain: &Cid) -> Result<bool, StoreError> {
        let tx = self.db.begin_write()?;
        let removed;
        {
            let mut declared = tx.open_table(DECLARED)?;
            removed = declared.remove(domain.to_string().as_str())?.is_some();
            let mut members = tx.open_table(MEMBERS)?;
            members.remove(domain.to_string().as_str())?;
        }
        tx.commit()?;
        Ok(removed)
    }

    /// Record that an object existed at a time (Sections 10.5, 13.4).
    ///
    /// An archive must timestamp everything it accepts. Without one, a key
    /// compromised in 2040 invalidates its 2028 work and a signature
    /// algorithm broken in 2045 invalidates everything signed before the
    /// break. With one, neither follows. It cannot be applied
    /// retroactively, which is why an archive does it on acceptance rather
    /// than when someone asks.
    ///
    /// # Examples
    ///
    /// ```
    /// use publet_core::{Cid, HashAlg};
    /// use publet_store::Store;
    ///
    /// let dir = tempfile::tempdir()?;
    /// let store = Store::open(&dir.path().join("objects.redb"))?;
    /// let bytes = b"an object".to_vec();
    /// let cid = Cid::of(&bytes, HashAlg::Sha2_256);
    /// store.put(&cid, &bytes)?;
    /// assert_eq!(store.untimestamped()?, vec![cid.to_string()]);
    ///
    /// store.timestamp(&cid, "an attestation")?;
    /// assert_eq!(store.timestamp_of(&cid)?.as_deref(), Some("an attestation"));
    /// assert!(store.untimestamped()?.is_empty());
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    ///
    /// # Errors
    ///
    /// Returns [`StoreError::Database`] on a write failure.
    pub fn timestamp(&self, target: &Cid, attestation: &str) -> Result<(), StoreError> {
        let tx = self.db.begin_write()?;
        {
            let mut table = tx.open_table(TIMESTAMPS)?;
            table.insert(target.to_string().as_str(), attestation)?;
        }
        tx.commit()?;
        Ok(())
    }

    /// The timestamp attestation covering an object, if any.
    ///
    /// # Examples
    ///
    /// ```
    /// use publet_core::{Cid, HashAlg};
    /// use publet_store::Store;
    ///
    /// let dir = tempfile::tempdir()?;
    /// let store = Store::open(&dir.path().join("objects.redb"))?;
    /// let cid = Cid::of(b"an object", HashAlg::Sha2_256);
    /// assert_eq!(store.timestamp_of(&cid)?, None);
    ///
    /// store.timestamp(&cid, "an attestation")?;
    /// assert_eq!(store.timestamp_of(&cid)?.as_deref(), Some("an attestation"));
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    ///
    /// # Errors
    ///
    /// Returns [`StoreError::Database`] on a read failure.
    pub fn timestamp_of(&self, target: &Cid) -> Result<Option<String>, StoreError> {
        let tx = self.db.begin_read()?;
        let table = tx.open_table(TIMESTAMPS)?;
        Ok(table
            .get(target.to_string().as_str())?
            .map(|v| v.value().to_owned()))
    }

    /// Objects held with no timestamp attestation.
    ///
    /// An archive with entries here has not met Section 13.4.
    ///
    /// # Examples
    ///
    /// ```
    /// use publet_core::{Cid, HashAlg};
    /// use publet_store::Store;
    ///
    /// let dir = tempfile::tempdir()?;
    /// let store = Store::open(&dir.path().join("objects.redb"))?;
    /// let mut expected = Vec::new();
    /// for text in ["one object", "another object"] {
    ///     let cid = Cid::of(text.as_bytes(), HashAlg::Sha2_256);
    ///     store.put(&cid, text.as_bytes())?;
    ///     expected.push(cid);
    /// }
    /// store.timestamp(&expected[0], "an attestation")?;
    ///
    /// assert_eq!(store.untimestamped()?, vec![expected[1].to_string()]);
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    ///
    /// # Errors
    ///
    /// Returns [`StoreError::Database`] on a read failure.
    ///
    /// # Complexity
    ///
    /// Reads every object identifier, and looks each up among the timestamps.
    pub fn untimestamped(&self) -> Result<Vec<String>, StoreError> {
        let tx = self.db.begin_read()?;
        let objects = tx.open_table(OBJECTS)?;
        let stamps = tx.open_table(TIMESTAMPS)?;
        let mut out = Vec::new();
        for entry in objects.iter()? {
            let (key, _) = entry?;
            let cid = key.value();
            if stamps.get(cid)?.is_none() {
                out.push(cid.to_owned());
            }
        }
        Ok(out)
    }

    /// Record a tombstone disclosing that an object is no longer served.
    ///
    /// # Examples
    ///
    /// ```
    /// use publet_core::{Cid, HashAlg};
    /// use publet_store::Store;
    ///
    /// let dir = tempfile::tempdir()?;
    /// let store = Store::open(&dir.path().join("objects.redb"))?;
    /// let cid = Cid::of(b"an object", HashAlg::Sha2_256);
    /// assert!(!store.is_tombstoned(&cid)?);
    ///
    /// store.tombstone(&cid, b"a signed tombstone object")?;
    /// assert!(store.is_tombstoned(&cid)?);
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    ///
    /// # Errors
    ///
    /// Returns [`StoreError::Database`] on a write failure.
    pub fn tombstone(&self, target: &Cid, tombstone: &[u8]) -> Result<(), StoreError> {
        let tx = self.db.begin_write()?;
        {
            let mut table = tx.open_table(TOMBSTONES)?;
            table.insert(target.to_string().as_str(), tombstone)?;
        }
        tx.commit()?;
        Ok(())
    }

    /// Whether a tombstone has been published for an object.
    ///
    /// # Examples
    ///
    /// ```
    /// use publet_core::{Cid, HashAlg};
    /// use publet_store::Store;
    ///
    /// let dir = tempfile::tempdir()?;
    /// let store = Store::open(&dir.path().join("objects.redb"))?;
    /// let bytes = b"an object".to_vec();
    /// let cid = Cid::of(&bytes, HashAlg::Sha2_256);
    /// store.put(&cid, &bytes)?;
    /// store.tombstone(&cid, b"a signed tombstone object")?;
    /// store.remove(&cid)?;
    ///
    /// // The disclosure outlives the object.
    /// assert!(!store.contains(&cid)?);
    /// assert!(store.is_tombstoned(&cid)?);
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    ///
    /// # Errors
    ///
    /// Returns [`StoreError::Database`] on a read failure.
    pub fn is_tombstoned(&self, target: &Cid) -> Result<bool, StoreError> {
        let tx = self.db.begin_read()?;
        let table = tx.open_table(TOMBSTONES)?;
        Ok(table.get(target.to_string().as_str())?.is_some())
    }

    /// Remove an object, and return whether it was held.
    ///
    /// # Examples
    ///
    /// ```
    /// use publet_core::{Cid, HashAlg};
    /// use publet_store::{Store, StoreError};
    /// # use publet_algorithms::membership::Membership;
    /// # use publet_core::{Object, cbor::Value};
    /// # fn manifest_for(members: &[String]) -> Result<(Cid, Vec<u8>), Box<dyn std::error::Error>> {
    /// #     let root = Membership::new(members.iter().cloned()).root();
    /// #     let snapshot = Cid::from_digest(HashAlg::Sha2_256, &root).ok_or("not a digest")?;
    /// #     let bytes = Object::builder("domain", &Cid::of(b"a publisher", HashAlg::Sha2_256).to_string())
    /// #         .created("2026-09-12T10:00:00Z")
    /// #         .field("snapshot", Value::Text(snapshot.to_string()))
    /// #         .field("bound", Value::Uint(100))
    /// #         .field("size", Value::Uint(1))
    /// #         .build()?;
    /// #     Ok((Cid::of(&bytes, HashAlg::Sha2_256), bytes))
    /// # }
    ///
    /// // `manifest_for` builds a domain manifest whose snapshot covers
    /// // `members`, as the example of `Store::declare` does in full.
    /// let dir = tempfile::tempdir()?;
    /// let store = Store::open(&dir.path().join("objects.redb"))?;
    /// let bytes = b"a member".to_vec();
    /// let member = Cid::of(&bytes, HashAlg::Sha2_256);
    /// store.put(&member, &bytes)?;
    /// let (domain, manifest) = manifest_for(&[member.to_string()])?;
    /// store.put(&domain, &manifest)?;
    /// store.declare(&domain, &[member.to_string()])?;
    ///
    /// // A declared member is not removed without a tombstone.
    /// let refused = store.remove(&member);
    /// assert!(matches!(refused, Err(StoreError::UndisclosedRemoval { .. })));
    /// assert!(store.contains(&member)?);
    ///
    /// store.tombstone(&member, b"a signed tombstone object")?;
    /// assert!(store.remove(&member)?);
    ///
    /// // Removing what is not held changes nothing.
    /// assert!(!store.remove(&member)?);
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    ///
    /// # Errors
    ///
    /// Returns [`StoreError::UndisclosedRemoval`] if the object is a member
    /// of a declared set and no tombstone has been published for it, or
    /// [`StoreError::Database`] on a read or write failure.
    ///
    /// # Complexity
    ///
    /// Reads the membership of every declared domain, as
    /// [`declared_members`](Self::declared_members) does, before it removes
    /// anything.
    pub fn remove(&self, cid: &Cid) -> Result<bool, StoreError> {
        let key = cid.to_string();
        if self.declared_members()?.contains(&key) && !self.is_tombstoned(cid)? {
            return Err(StoreError::UndisclosedRemoval { cid: key });
        }
        let tx = self.db.begin_write()?;
        let removed;
        {
            let mut table = tx.open_table(OBJECTS)?;
            let mut signatures = tx.open_table(SIGNATURES)?;
            let gone = table.remove(key.as_str())?.map(|v| v.value().to_vec());
            if let Some((target, _)) = gone.as_deref().and_then(signed) {
                signatures.remove(signature_key(&target, &key).as_str())?;
            }
            removed = gone.is_some();
        }
        tx.commit()?;
        Ok(removed)
    }

    /// Discard objects outside every declared set.
    ///
    /// Returns the identifiers removed. Declared members are never
    /// candidates: Section 13.2 makes service within a declared set
    /// unconditional, so collecting one would be a violation rather than
    /// housekeeping.
    ///
    /// # Examples
    ///
    /// ```
    /// use publet_core::{Cid, HashAlg};
    /// use publet_store::{Store, StoreError};
    /// # use publet_algorithms::membership::Membership;
    /// # use publet_core::{Object, cbor::Value};
    /// # fn manifest_for(members: &[String]) -> Result<(Cid, Vec<u8>), Box<dyn std::error::Error>> {
    /// #     let root = Membership::new(members.iter().cloned()).root();
    /// #     let snapshot = Cid::from_digest(HashAlg::Sha2_256, &root).ok_or("not a digest")?;
    /// #     let bytes = Object::builder("domain", &Cid::of(b"a publisher", HashAlg::Sha2_256).to_string())
    /// #         .created("2026-09-12T10:00:00Z")
    /// #         .field("snapshot", Value::Text(snapshot.to_string()))
    /// #         .field("bound", Value::Uint(100))
    /// #         .field("size", Value::Uint(1))
    /// #         .build()?;
    /// #     Ok((Cid::of(&bytes, HashAlg::Sha2_256), bytes))
    /// # }
    ///
    /// // `manifest_for` builds a domain manifest whose snapshot covers
    /// // `members`, as the example of `Store::declare` does in full.
    /// let dir = tempfile::tempdir()?;
    /// let store = Store::open(&dir.path().join("objects.redb"))?;
    /// let (kept, loose) = (b"a member".to_vec(), b"a loose object".to_vec());
    /// let (kept_cid, loose_cid) = (Cid::of(&kept, HashAlg::Sha2_256), Cid::of(&loose, HashAlg::Sha2_256));
    /// store.put(&kept_cid, &kept)?;
    /// store.put(&loose_cid, &loose)?;
    /// let (domain, manifest) = manifest_for(&[kept_cid.to_string()])?;
    /// store.put(&domain, &manifest)?;
    /// store.declare(&domain, &[kept_cid.to_string()])?;
    ///
    /// // The loose object goes. The member and its domain's manifest stay.
    /// assert_eq!(store.collect_garbage()?, vec![loose_cid.to_string()]);
    /// assert!(store.contains(&kept_cid)? && store.contains(&domain)?);
    /// assert!(store.collect_garbage()?.is_empty());
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    ///
    /// # Errors
    ///
    /// Returns [`StoreError::Database`] on a read or write failure.
    ///
    /// # Complexity
    ///
    /// Reads every object identifier and the membership of every declared domain,
    /// then removes the objects collected in one write.
    pub fn collect_garbage(&self) -> Result<Vec<String>, StoreError> {
        let declared = self.declared_members()?;
        let candidates: Vec<String> = self
            .cids()?
            .into_iter()
            .filter(|c| !declared.contains(c))
            .collect();

        if candidates.is_empty() {
            return Ok(Vec::new());
        }
        let tx = self.db.begin_write()?;
        {
            let mut table = tx.open_table(OBJECTS)?;
            let mut signatures = tx.open_table(SIGNATURES)?;
            for cid in &candidates {
                let gone = table.remove(cid.as_str())?.map(|v| v.value().to_vec());
                if let Some((target, _)) = gone.as_deref().and_then(signed) {
                    signatures.remove(signature_key(&target, cid).as_str())?;
                }
            }
        }
        tx.commit()?;
        Ok(candidates)
    }

    /// Re-hash every stored object and blob and report those that no
    /// longer match.
    ///
    /// The store verifies on write, so a mismatch found here means the
    /// bytes changed underneath it -- disk corruption, or tampering with
    /// the database file. Either way the object must not be served.
    ///
    /// # Examples
    ///
    /// ```
    /// use publet_core::{Cid, HashAlg};
    /// use publet_store::Store;
    ///
    /// let dir = tempfile::tempdir()?;
    /// let store = Store::open(&dir.path().join("objects.redb"))?;
    /// for text in ["one object", "another object"] {
    ///     store.put(&Cid::of(text.as_bytes(), HashAlg::Sha2_256), text.as_bytes())?;
    /// }
    /// store.put_blob(&Cid::of(b"a dataset", HashAlg::Sha2_256), b"a dataset")?;
    ///
    /// // Every write was verified, so nothing has changed since.
    /// assert!(store.scan()?.is_empty());
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    ///
    /// # Errors
    ///
    /// Returns [`StoreError::Database`] on a read failure.
    ///
    /// # Complexity
    ///
    /// Reads and hashes every object and blob held.
    pub fn scan(&self) -> Result<Vec<Corruption>, StoreError> {
        let mut out = self.scan_table(OBJECTS)?;
        out.extend(self.scan_table(BLOBS)?);
        Ok(out)
    }

    fn scan_table(
        &self,
        definition: TableDefinition<'_, &str, &[u8]>,
    ) -> Result<Vec<Corruption>, StoreError> {
        let tx = self.db.begin_read()?;
        let table = tx.open_table(definition)?;
        let mut out = Vec::new();
        for entry in table.iter()? {
            let (key, value) = entry?;
            let stored_as = key.value().to_owned();
            let Ok(cid) = stored_as.parse::<Cid>() else {
                out.push(Corruption {
                    stored_as: stored_as.clone(),
                    actual: "<unparseable key>".to_owned(),
                });
                continue;
            };
            if !cid.verifies(value.value()) {
                out.push(Corruption {
                    actual: Cid::of(value.value(), cid.alg()).to_string(),
                    stored_as,
                });
            }
        }
        Ok(out)
    }
}

/// For a `sig` object, the identifier it signs and its author's. For a key
/// link, the key in its `to` and its author's.
fn signed(bytes: &[u8]) -> Option<(String, String)> {
    let parsed = Object::parse(bytes).ok()?;
    let object = parsed.peek();
    // A key link (Section 10.5) is indexed under the key it links, `to`, so
    // a key's entries lead to the earlier key it continues.
    let field = match object.kind() {
        "sig" => "target",
        kind if kind == publet_graph::KEY_LINK => "to",
        _ => return None,
    };
    let target = object.body().get(field).and_then(Value::as_text)?;
    Some((target.to_owned(), object.author().to_string()))
}

/// Key a signature by what it signs, so one target's are one range.
fn signature_key(target: &str, sig: &str) -> String {
    format!("{target}\u{0}{sig}")
}

/// Key a generation so that lexicographic order matches numeric order.
fn generation_key(domain: &Cid, index: u64) -> String {
    format!("{domain}\u{0}{index:020}")
}
