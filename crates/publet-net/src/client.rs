//! The retrieval client (Section 14.4).
//!
//! Two properties are enforced here rather than left to callers:
//!
//! * **Retrieved bytes are verified against the identifier requested**
//!   before they are returned. A peer that serves the wrong object is
//!   otherwise indistinguishable from one that serves the right one.
//! * **Nothing the client holds is ever transmitted during
//!   synchronization.** A sync request carries a domain identifier and two
//!   integers. There is no code path that sends a list of held objects,
//!   because Section 14.3.2 forbids one and because partial holdings are a
//!   fingerprint of what a reader has been working with.

use std::time::Duration;

use publet_algorithms::membership::{Proof, verify};
use publet_core::Cid;
use publet_core::cbor::MAX_OBJECT_BYTES;
use thiserror::Error;

use crate::{proof, wire};

/// Why a fetch failed.
#[derive(Debug, Error)]
#[non_exhaustive]
pub enum ClientError {
    /// The request could not be completed.
    #[error("request failed: {0}")]
    Transport(String),

    /// The peer answered with a status the protocol does not define here.
    #[error("peer returned {status} for {path}")]
    Status {
        /// The status returned.
        status: u16,
        /// What was requested.
        path: String,
    },

    /// The bytes returned do not hash to the identifier requested.
    ///
    /// This is the check that makes trusting the peer unnecessary rather
    /// than merely unwise.
    #[error("peer returned bytes for {requested} that hash to {actual}")]
    WrongObject {
        /// What was asked for.
        requested: String,
        /// What arrived.
        actual: String,
    },

    /// The peer sent more than the client takes in one answer.
    #[error("peer sent more than {limit} bytes for {path}")]
    TooLarge {
        /// The most the client takes, in bytes (see [`Limits`]).
        limit: usize,
        /// What was requested.
        path: String,
    },

    /// The peer's answer to a request for a proof is not one.
    #[error("peer sent no proof about {member}: {reason}")]
    NoProof {
        /// The member asked about.
        member: String,
        /// What is wrong with the answer.
        reason: String,
    },

    /// The peer's proof does not hold against the membership root given.
    ///
    /// The peer is at another generation than the one with that root, or what
    /// it says of the member is not so.
    #[error("the peer's proof about {member} does not hold against the membership root {root}")]
    Unproven {
        /// The member asked about.
        member: String,
        /// The root it was checked against.
        root: String,
    },

    /// A pack could not be decoded.
    #[error(transparent)]
    Wire(#[from] wire::WireError),
}

/// How long a [`Client`] waits for its peer, and how much it takes from it.
///
/// A peer that stops answering would otherwise hold a client open for ever,
/// and one that never stops sending would fill its memory.
///
/// # Examples
///
/// ```
/// use publet_net::Limits;
///
/// let mut limits = Limits::default();
/// assert_eq!(limits.pack, 256 * 1024 * 1024);
/// // To follow a domain that is larger than that.
/// limits.pack = 1024 * 1024 * 1024;
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub struct Limits {
    /// How long to wait for a connection: 10 seconds by default.
    pub connect: Duration,
    /// How long to wait for the next piece of an answer: 60 seconds by
    /// default. It starts again with each piece, so it does not limit how long
    /// a large domain may take.
    pub read: Duration,
    /// The most bytes to take in a pack or a delta: 256 MiB by default. Every
    /// other answer is at most an object, which Section 4.5 limits to 1 MiB.
    ///
    /// The domain's own `bound` does not serve here. It limits the members
    /// and not the history, and it is in the manifest, which a new replica
    /// gets in the pack.
    pub pack: usize,
}

impl Default for Limits {
    fn default() -> Self {
        Self {
            connect: Duration::from_secs(10),
            read: Duration::from_mins(1),
            pack: 256 * 1024 * 1024,
        }
    }
}

/// A client for one peer.
///
/// Nothing is sent until one of its methods is called.
#[derive(Debug, Clone)]
pub struct Client {
    base: String,
    http: reqwest::Client,
    limits: Limits,
}

impl Client {
    /// Connect to a peer at `base`, for example `http://127.0.0.1:8080`.
    ///
    /// # Errors
    ///
    /// Returns [`ClientError::Transport`] if the HTTP client cannot be built.
    ///
    /// # Examples
    ///
    /// ```
    /// # use std::sync::Arc;
    /// #
    /// # use publet_algorithms::membership::Membership;
    /// # use publet_core::{Cid, HashAlg, Object, cbor::Value};
    /// # use publet_net::{Client, Node, router};
    /// # use publet_store::Store;
    /// # /// Stores a domain with one claim, and returns its name and the claim's.
    /// # fn publish(store: &Store) -> Result<(Cid, Cid), Box<dyn std::error::Error>> {
    /// #     let alice = Cid::of(b"alice's key", HashAlg::Sha2_256).to_string();
    /// #     let object = |kind| Object::builder(kind, &alice).created("2026-10-05T00:00:00Z");
    /// #     let text = |value: &str| Value::Text(value.to_owned());
    /// #
    /// #     let claim = object("claim.prose")
    /// #         .field("class", text("definitional"))
    /// #         .field("lang", text("en"))
    /// #         .field("content", text("spring tide: a tide of greatest range"))
    /// #         .build()?;
    /// #     let member = Cid::of(&claim, HashAlg::DEFAULT);
    /// #     let root = Membership::new([member.to_string()]).root();
    /// #     let snapshot = Cid::from_digest(HashAlg::Sha2_256, &root).ok_or("no digest")?;
    /// #     let manifest = object("domain")
    /// #         .field("label", text("tides"))
    /// #         .field("snapshot", text(&snapshot.to_string()))
    /// #         .field("bound", Value::Uint(1_000_000))
    /// #         .field("size", Value::Uint(claim.len() as u64))
    /// #         .build()?;
    /// #     let domain = Cid::of(&manifest, HashAlg::Sha2_256);
    /// #     let genesis = object("generation")
    /// #         .field("domain", text(&domain.to_string()))
    /// #         .field("index", Value::Uint(0))
    /// #         .field("snapshot", text(&snapshot.to_string()))
    /// #         .field("added", Value::Array(vec![text(&member.to_string())]))
    /// #         .build()?;
    /// #
    /// #     store.put(&member, &claim)?;
    /// #     store.put(&domain, &manifest)?;
    /// #     store.declare(&domain, &[member.to_string()])?;
    /// #     store.put_generation(&domain, 0, &genesis)?;
    /// #     Ok((domain, member))
    /// # }
    /// # /// Serves a store on a free port, and returns its address.
    /// # async fn serve(store: Store) -> Result<String, Box<dyn std::error::Error>> {
    /// #     let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await?;
    /// #     let peer = format!("http://{}", listener.local_addr()?);
    /// #     let app = router(Node::new(Arc::new(store)));
    /// #     tokio::spawn(async move { axum::serve(listener, app).await });
    /// #     Ok(peer)
    /// # }
    /// # #[tokio::main]
    /// # async fn main() -> Result<(), Box<dyn std::error::Error>> {
    /// # let dir = tempfile::tempdir()?;
    /// # let store = Store::open(&dir.path().join("peer.redb"))?;
    /// // `publish` and `serve` are in the crate's own example.
    /// let (_, claim) = publish(&store)?;
    /// let client = Client::new(&serve(store).await?)?;
    /// assert!(client.object(&claim).await.is_ok());
    /// # Ok(())
    /// # }
    /// ```
    pub fn new(base: &str) -> Result<Self, ClientError> {
        Self::with_limits(base, None, Limits::default())
    }

    /// Connect through a proxy.
    ///
    /// Section 14.3 requires support for an anonymizing transport: which
    /// domains a reader follows is visible to whoever serves them, and
    /// routing through a proxy is what separates that from who they are.
    ///
    /// # Errors
    ///
    /// Returns [`ClientError::Transport`] if the proxy cannot be configured.
    ///
    /// # Examples
    ///
    /// ```
    /// use publet_net::Client;
    ///
    /// // Tor's local proxy. `socks5h` has the proxy look the name up too, so
    /// // the reader's own name server does not learn of the peer.
    /// let client = Client::with_proxy("http://peer.example", "socks5h://127.0.0.1:9050")?;
    /// # let _ = client;
    /// // Nothing is sent until the client is asked for something. An address
    /// // that no proxy could have is refused here.
    /// assert!(Client::with_proxy("http://peer.example", "not a proxy").is_err());
    /// # Ok::<(), publet_net::ClientError>(())
    /// ```
    pub fn with_proxy(base: &str, proxy: &str) -> Result<Self, ClientError> {
        Self::with_limits(base, Some(proxy), Limits::default())
    }

    /// Connect with other limits than the default ones, through `proxy` if one
    /// is given.
    ///
    /// # Errors
    ///
    /// Returns [`ClientError::Transport`] if the HTTP client cannot be built,
    /// or the proxy cannot be configured.
    ///
    /// # Examples
    ///
    /// ```
    /// use std::time::Duration;
    ///
    /// use publet_net::{Client, Limits};
    ///
    /// let mut patient = Limits::default();
    /// patient.read = Duration::from_secs(600);
    /// let client = Client::with_limits("http://peer.example", None, patient)?;
    /// # let _ = client;
    /// # Ok::<(), publet_net::ClientError>(())
    /// ```
    pub fn with_limits(
        base: &str,
        proxy: Option<&str>,
        limits: Limits,
    ) -> Result<Self, ClientError> {
        let transport = |e: reqwest::Error| ClientError::Transport(e.to_string());
        let mut http = reqwest::Client::builder()
            .connect_timeout(limits.connect)
            .read_timeout(limits.read);
        if let Some(proxy) = proxy {
            http = http.proxy(reqwest::Proxy::all(proxy).map_err(transport)?);
        }
        Ok(Self {
            base: base.trim_end_matches('/').to_owned(),
            http: http.build().map_err(transport)?,
            limits,
        })
    }

    /// What the peer answers a request for `path` with, if it is at most
    /// `limit` bytes. No more than that is kept of an answer that is larger.
    async fn get(&self, path: &str, limit: usize) -> Result<Vec<u8>, ClientError> {
        let url = format!("{}{path}", self.base);
        let mut response = self
            .http
            .get(&url)
            .send()
            .await
            .map_err(|e| ClientError::Transport(e.to_string()))?;
        let status = response.status();
        if !status.is_success() {
            return Err(ClientError::Status {
                status: status.as_u16(),
                path: path.to_owned(),
            });
        }
        let mut bytes = Vec::new();
        while let Some(piece) = response
            .chunk()
            .await
            .map_err(|e| ClientError::Transport(e.to_string()))?
        {
            if piece.len() > limit - bytes.len() {
                return Err(ClientError::TooLarge {
                    limit,
                    path: path.to_owned(),
                });
            }
            bytes.extend_from_slice(&piece);
        }
        Ok(bytes)
    }

    /// Fetch one object, verifying it against the identifier requested.
    ///
    /// # Errors
    ///
    /// Returns [`ClientError::WrongObject`] if the bytes do not hash to
    /// `cid`, [`ClientError::TooLarge`] if they are more than an object may be
    /// (1 MiB), or [`ClientError`] on a transport or status failure.
    ///
    /// # Examples
    ///
    /// ```
    /// # use std::sync::Arc;
    /// #
    /// # use publet_algorithms::membership::Membership;
    /// # use publet_core::{Cid, HashAlg, Object, cbor::Value};
    /// # use publet_net::{Client, Node, router};
    /// # use publet_store::Store;
    /// # use publet_net::ClientError;
    /// # /// Stores a domain with one claim, and returns its name and the claim's.
    /// # fn publish(store: &Store) -> Result<(Cid, Cid), Box<dyn std::error::Error>> {
    /// #     let alice = Cid::of(b"alice's key", HashAlg::Sha2_256).to_string();
    /// #     let object = |kind| Object::builder(kind, &alice).created("2026-10-05T00:00:00Z");
    /// #     let text = |value: &str| Value::Text(value.to_owned());
    /// #
    /// #     let claim = object("claim.prose")
    /// #         .field("class", text("definitional"))
    /// #         .field("lang", text("en"))
    /// #         .field("content", text("spring tide: a tide of greatest range"))
    /// #         .build()?;
    /// #     let member = Cid::of(&claim, HashAlg::DEFAULT);
    /// #     let root = Membership::new([member.to_string()]).root();
    /// #     let snapshot = Cid::from_digest(HashAlg::Sha2_256, &root).ok_or("no digest")?;
    /// #     let manifest = object("domain")
    /// #         .field("label", text("tides"))
    /// #         .field("snapshot", text(&snapshot.to_string()))
    /// #         .field("bound", Value::Uint(1_000_000))
    /// #         .field("size", Value::Uint(claim.len() as u64))
    /// #         .build()?;
    /// #     let domain = Cid::of(&manifest, HashAlg::Sha2_256);
    /// #     let genesis = object("generation")
    /// #         .field("domain", text(&domain.to_string()))
    /// #         .field("index", Value::Uint(0))
    /// #         .field("snapshot", text(&snapshot.to_string()))
    /// #         .field("added", Value::Array(vec![text(&member.to_string())]))
    /// #         .build()?;
    /// #
    /// #     store.put(&member, &claim)?;
    /// #     store.put(&domain, &manifest)?;
    /// #     store.declare(&domain, &[member.to_string()])?;
    /// #     store.put_generation(&domain, 0, &genesis)?;
    /// #     Ok((domain, member))
    /// # }
    /// # /// Serves a store on a free port, and returns its address.
    /// # async fn serve(store: Store) -> Result<String, Box<dyn std::error::Error>> {
    /// #     let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await?;
    /// #     let peer = format!("http://{}", listener.local_addr()?);
    /// #     let app = router(Node::new(Arc::new(store)));
    /// #     tokio::spawn(async move { axum::serve(listener, app).await });
    /// #     Ok(peer)
    /// # }
    /// # #[tokio::main]
    /// # async fn main() -> Result<(), Box<dyn std::error::Error>> {
    /// # let dir = tempfile::tempdir()?;
    /// # let store = Store::open(&dir.path().join("peer.redb"))?;
    /// // `publish` and `serve` are in the crate's own example.
    /// let (_, claim) = publish(&store)?;
    /// let client = Client::new(&serve(store).await?)?;
    /// let bytes = client.object(&claim).await?;
    /// assert!(claim.verifies(&bytes));
    ///
    /// // An object that the peer does not hold is a 404.
    /// let absent = Cid::of(b"something else", HashAlg::DEFAULT);
    /// let error = client.object(&absent).await;
    /// assert!(matches!(error, Err(ClientError::Status { status: 404, .. })));
    /// # Ok(())
    /// # }
    /// ```
    pub async fn object(&self, cid: &Cid) -> Result<Vec<u8>, ClientError> {
        let bytes = self
            .get(&format!("/pub/v1/object/{cid}"), MAX_OBJECT_BYTES)
            .await?;
        if !cid.verifies(&bytes) {
            return Err(ClientError::WrongObject {
                requested: cid.to_string(),
                actual: Cid::of(&bytes, cid.alg()).to_string(),
            });
        }
        Ok(bytes)
    }

    /// The domains the peer has declared it serves.
    ///
    /// # Errors
    ///
    /// Returns [`ClientError::TooLarge`] if the answer is over 1 MiB, or
    /// [`ClientError`] on a transport or status failure.
    ///
    /// # Examples
    ///
    /// ```
    /// # use std::sync::Arc;
    /// #
    /// # use publet_algorithms::membership::Membership;
    /// # use publet_core::{Cid, HashAlg, Object, cbor::Value};
    /// # use publet_net::{Client, Node, router};
    /// # use publet_store::Store;
    /// # /// Stores a domain with one claim, and returns its name and the claim's.
    /// # fn publish(store: &Store) -> Result<(Cid, Cid), Box<dyn std::error::Error>> {
    /// #     let alice = Cid::of(b"alice's key", HashAlg::Sha2_256).to_string();
    /// #     let object = |kind| Object::builder(kind, &alice).created("2026-10-05T00:00:00Z");
    /// #     let text = |value: &str| Value::Text(value.to_owned());
    /// #
    /// #     let claim = object("claim.prose")
    /// #         .field("class", text("definitional"))
    /// #         .field("lang", text("en"))
    /// #         .field("content", text("spring tide: a tide of greatest range"))
    /// #         .build()?;
    /// #     let member = Cid::of(&claim, HashAlg::DEFAULT);
    /// #     let root = Membership::new([member.to_string()]).root();
    /// #     let snapshot = Cid::from_digest(HashAlg::Sha2_256, &root).ok_or("no digest")?;
    /// #     let manifest = object("domain")
    /// #         .field("label", text("tides"))
    /// #         .field("snapshot", text(&snapshot.to_string()))
    /// #         .field("bound", Value::Uint(1_000_000))
    /// #         .field("size", Value::Uint(claim.len() as u64))
    /// #         .build()?;
    /// #     let domain = Cid::of(&manifest, HashAlg::Sha2_256);
    /// #     let genesis = object("generation")
    /// #         .field("domain", text(&domain.to_string()))
    /// #         .field("index", Value::Uint(0))
    /// #         .field("snapshot", text(&snapshot.to_string()))
    /// #         .field("added", Value::Array(vec![text(&member.to_string())]))
    /// #         .build()?;
    /// #
    /// #     store.put(&member, &claim)?;
    /// #     store.put(&domain, &manifest)?;
    /// #     store.declare(&domain, &[member.to_string()])?;
    /// #     store.put_generation(&domain, 0, &genesis)?;
    /// #     Ok((domain, member))
    /// # }
    /// # /// Serves a store on a free port, and returns its address.
    /// # async fn serve(store: Store) -> Result<String, Box<dyn std::error::Error>> {
    /// #     let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await?;
    /// #     let peer = format!("http://{}", listener.local_addr()?);
    /// #     let app = router(Node::new(Arc::new(store)));
    /// #     tokio::spawn(async move { axum::serve(listener, app).await });
    /// #     Ok(peer)
    /// # }
    /// # #[tokio::main]
    /// # async fn main() -> Result<(), Box<dyn std::error::Error>> {
    /// # let dir = tempfile::tempdir()?;
    /// # let store = Store::open(&dir.path().join("peer.redb"))?;
    /// // `publish` and `serve` are in the crate's own example.
    /// let (domain, _) = publish(&store)?;
    /// let client = Client::new(&serve(store).await?)?;
    /// assert_eq!(client.declared_set().await?, [domain.to_string()]);
    /// # Ok(())
    /// # }
    /// ```
    pub async fn declared_set(&self) -> Result<Vec<String>, ClientError> {
        let bytes = self.get("/pub/v1/set", MAX_OBJECT_BYTES).await?;
        Ok(String::from_utf8_lossy(&bytes)
            .lines()
            .map(str::trim)
            .filter(|l| !l.is_empty())
            .map(ToOwned::to_owned)
            .collect())
    }

    /// Fetch a whole domain as one pack: its manifest, generation records,
    /// their signatures and keys, and its objects.
    ///
    /// Nothing about the pack is checked here: [`crate::sync`] checks it
    /// against the domain asked for before it stores anything.
    ///
    /// # Errors
    ///
    /// Returns [`ClientError::TooLarge`] if the answer is over [`Limits::pack`],
    /// or [`ClientError`] on a transport, status, or framing failure.
    ///
    /// # Examples
    ///
    /// ```
    /// # use std::sync::Arc;
    /// #
    /// # use publet_algorithms::membership::Membership;
    /// # use publet_core::{Cid, HashAlg, Object, cbor::Value};
    /// # use publet_net::{Client, Node, router};
    /// # use publet_store::Store;
    /// # /// Stores a domain with one claim, and returns its name and the claim's.
    /// # fn publish(store: &Store) -> Result<(Cid, Cid), Box<dyn std::error::Error>> {
    /// #     let alice = Cid::of(b"alice's key", HashAlg::Sha2_256).to_string();
    /// #     let object = |kind| Object::builder(kind, &alice).created("2026-10-05T00:00:00Z");
    /// #     let text = |value: &str| Value::Text(value.to_owned());
    /// #
    /// #     let claim = object("claim.prose")
    /// #         .field("class", text("definitional"))
    /// #         .field("lang", text("en"))
    /// #         .field("content", text("spring tide: a tide of greatest range"))
    /// #         .build()?;
    /// #     let member = Cid::of(&claim, HashAlg::DEFAULT);
    /// #     let root = Membership::new([member.to_string()]).root();
    /// #     let snapshot = Cid::from_digest(HashAlg::Sha2_256, &root).ok_or("no digest")?;
    /// #     let manifest = object("domain")
    /// #         .field("label", text("tides"))
    /// #         .field("snapshot", text(&snapshot.to_string()))
    /// #         .field("bound", Value::Uint(1_000_000))
    /// #         .field("size", Value::Uint(claim.len() as u64))
    /// #         .build()?;
    /// #     let domain = Cid::of(&manifest, HashAlg::Sha2_256);
    /// #     let genesis = object("generation")
    /// #         .field("domain", text(&domain.to_string()))
    /// #         .field("index", Value::Uint(0))
    /// #         .field("snapshot", text(&snapshot.to_string()))
    /// #         .field("added", Value::Array(vec![text(&member.to_string())]))
    /// #         .build()?;
    /// #
    /// #     store.put(&member, &claim)?;
    /// #     store.put(&domain, &manifest)?;
    /// #     store.declare(&domain, &[member.to_string()])?;
    /// #     store.put_generation(&domain, 0, &genesis)?;
    /// #     Ok((domain, member))
    /// # }
    /// # /// Serves a store on a free port, and returns its address.
    /// # async fn serve(store: Store) -> Result<String, Box<dyn std::error::Error>> {
    /// #     let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await?;
    /// #     let peer = format!("http://{}", listener.local_addr()?);
    /// #     let app = router(Node::new(Arc::new(store)));
    /// #     tokio::spawn(async move { axum::serve(listener, app).await });
    /// #     Ok(peer)
    /// # }
    /// # #[tokio::main]
    /// # async fn main() -> Result<(), Box<dyn std::error::Error>> {
    /// # let dir = tempfile::tempdir()?;
    /// # let store = Store::open(&dir.path().join("peer.redb"))?;
    /// // `publish` and `serve` are in the crate's own example.
    /// let (domain, claim) = publish(&store)?;
    /// let client = Client::new(&serve(store).await?)?;
    /// let objects = client.pack(&domain).await?;
    /// // The manifest, the genesis record and the claim.
    /// assert_eq!(objects.len(), 3);
    /// assert!(objects.iter().any(|bytes| claim.verifies(bytes)));
    /// # Ok(())
    /// # }
    /// ```
    pub async fn pack(&self, domain: &Cid) -> Result<Vec<Vec<u8>>, ClientError> {
        let bytes = self
            .get(&format!("/pub/v1/domain/{domain}/pack"), self.limits.pack)
            .await?;
        Ok(wire::unpack(&bytes)?)
    }

    /// Fetch the generation records and objects between two indices.
    ///
    /// The request carries the domain and two integers. **It carries
    /// nothing about what the client holds**, which is the whole of what
    /// Section 14.3.2 requires of a synchronizing client.
    ///
    /// # Errors
    ///
    /// Returns [`ClientError::TooLarge`] if the answer is over [`Limits::pack`],
    /// or [`ClientError`] on a transport, status, or framing failure.
    ///
    /// # Examples
    ///
    /// ```
    /// # use std::sync::Arc;
    /// #
    /// # use publet_algorithms::membership::Membership;
    /// # use publet_core::{Cid, HashAlg, Object, cbor::Value};
    /// # use publet_net::{Client, Node, router};
    /// # use publet_store::Store;
    /// # use publet_net::ClientError;
    /// # /// Stores a domain with one claim, and returns its name and the claim's.
    /// # fn publish(store: &Store) -> Result<(Cid, Cid), Box<dyn std::error::Error>> {
    /// #     let alice = Cid::of(b"alice's key", HashAlg::Sha2_256).to_string();
    /// #     let object = |kind| Object::builder(kind, &alice).created("2026-10-05T00:00:00Z");
    /// #     let text = |value: &str| Value::Text(value.to_owned());
    /// #
    /// #     let claim = object("claim.prose")
    /// #         .field("class", text("definitional"))
    /// #         .field("lang", text("en"))
    /// #         .field("content", text("spring tide: a tide of greatest range"))
    /// #         .build()?;
    /// #     let member = Cid::of(&claim, HashAlg::DEFAULT);
    /// #     let root = Membership::new([member.to_string()]).root();
    /// #     let snapshot = Cid::from_digest(HashAlg::Sha2_256, &root).ok_or("no digest")?;
    /// #     let manifest = object("domain")
    /// #         .field("label", text("tides"))
    /// #         .field("snapshot", text(&snapshot.to_string()))
    /// #         .field("bound", Value::Uint(1_000_000))
    /// #         .field("size", Value::Uint(claim.len() as u64))
    /// #         .build()?;
    /// #     let domain = Cid::of(&manifest, HashAlg::Sha2_256);
    /// #     let genesis = object("generation")
    /// #         .field("domain", text(&domain.to_string()))
    /// #         .field("index", Value::Uint(0))
    /// #         .field("snapshot", text(&snapshot.to_string()))
    /// #         .field("added", Value::Array(vec![text(&member.to_string())]))
    /// #         .build()?;
    /// #
    /// #     store.put(&member, &claim)?;
    /// #     store.put(&domain, &manifest)?;
    /// #     store.declare(&domain, &[member.to_string()])?;
    /// #     store.put_generation(&domain, 0, &genesis)?;
    /// #     Ok((domain, member))
    /// # }
    /// # /// Serves a store on a free port, and returns its address.
    /// # async fn serve(store: Store) -> Result<String, Box<dyn std::error::Error>> {
    /// #     let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await?;
    /// #     let peer = format!("http://{}", listener.local_addr()?);
    /// #     let app = router(Node::new(Arc::new(store)));
    /// #     tokio::spawn(async move { axum::serve(listener, app).await });
    /// #     Ok(peer)
    /// # }
    /// # #[tokio::main]
    /// # async fn main() -> Result<(), Box<dyn std::error::Error>> {
    /// # let dir = tempfile::tempdir()?;
    /// # let store = Store::open(&dir.path().join("peer.redb"))?;
    /// // `publish` and `serve` are in the crate's own example.
    /// let (domain, _) = publish(&store)?;
    /// let client = Client::new(&serve(store).await?)?;
    /// // The peer is at the genesis, so there is nothing after it.
    /// assert!(client.delta(&domain, 0, 0).await?.is_empty());
    /// // A generation that the peer has no record of is a 404.
    /// let error = client.delta(&domain, 0, 1).await;
    /// assert!(matches!(error, Err(ClientError::Status { status: 404, .. })));
    /// # Ok(())
    /// # }
    /// ```
    pub async fn delta(
        &self,
        domain: &Cid,
        from: u64,
        to: u64,
    ) -> Result<Vec<Vec<u8>>, ClientError> {
        let bytes = self
            .get(
                &format!("/pub/v1/domain/{domain}/delta/{from}/{to}"),
                self.limits.pack,
            )
            .await?;
        Ok(wire::unpack(&bytes)?)
    }

    /// Whether `member` is in `domain`, proved against `snapshot`: the
    /// membership root that a generation record of the domain names.
    ///
    /// The answer is checked here, so the peer need not be trusted: a
    /// [`Proof::Present`] or [`Proof::Absent`] that this returns is so. The
    /// peer proves its latest generation, so `snapshot` must be that one's.
    ///
    /// The request tells the peer which object is asked about (Section
    /// 14.3.2). A reader that holds a replica of the domain has no need of it.
    ///
    /// # Errors
    ///
    /// Returns [`ClientError::Unproven`] if the proof does not hold against
    /// `snapshot`, [`ClientError::NoProof`] if the answer is none,
    /// [`ClientError::TooLarge`] if it is over 1 MiB, or [`ClientError`] on a
    /// transport or status failure.
    ///
    /// # Examples
    ///
    /// ```
    /// # use std::sync::Arc;
    /// #
    /// # use publet_algorithms::membership::{Membership, Proof};
    /// # use publet_core::{Cid, HashAlg, Object, cbor::Value};
    /// # use publet_net::{Client, ClientError, Node, router};
    /// # use publet_store::Store;
    /// # /// Stores a domain with one claim, and returns its name and the claim's.
    /// # fn publish(store: &Store) -> Result<(Cid, Cid), Box<dyn std::error::Error>> {
    /// #     let alice = Cid::of(b"alice's key", HashAlg::Sha2_256).to_string();
    /// #     let object = |kind| Object::builder(kind, &alice).created("2026-10-05T00:00:00Z");
    /// #     let text = |value: &str| Value::Text(value.to_owned());
    /// #
    /// #     let claim = object("claim.prose")
    /// #         .field("class", text("definitional"))
    /// #         .field("lang", text("en"))
    /// #         .field("content", text("spring tide: a tide of greatest range"))
    /// #         .build()?;
    /// #     let member = Cid::of(&claim, HashAlg::DEFAULT);
    /// #     let root = Membership::new([member.to_string()]).root();
    /// #     let snapshot = Cid::from_digest(HashAlg::Sha2_256, &root).ok_or("no digest")?;
    /// #     let manifest = object("domain")
    /// #         .field("label", text("tides"))
    /// #         .field("snapshot", text(&snapshot.to_string()))
    /// #         .field("bound", Value::Uint(1_000_000))
    /// #         .field("size", Value::Uint(claim.len() as u64))
    /// #         .build()?;
    /// #     let domain = Cid::of(&manifest, HashAlg::Sha2_256);
    /// #     let genesis = object("generation")
    /// #         .field("domain", text(&domain.to_string()))
    /// #         .field("index", Value::Uint(0))
    /// #         .field("snapshot", text(&snapshot.to_string()))
    /// #         .field("added", Value::Array(vec![text(&member.to_string())]))
    /// #         .build()?;
    /// #
    /// #     store.put(&member, &claim)?;
    /// #     store.put(&domain, &manifest)?;
    /// #     store.declare(&domain, &[member.to_string()])?;
    /// #     store.put_generation(&domain, 0, &genesis)?;
    /// #     Ok((domain, member))
    /// # }
    /// # /// Serves a store on a free port, and returns its address.
    /// # async fn serve(store: Store) -> Result<String, Box<dyn std::error::Error>> {
    /// #     let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await?;
    /// #     let peer = format!("http://{}", listener.local_addr()?);
    /// #     let app = router(Node::new(Arc::new(store)));
    /// #     tokio::spawn(async move { axum::serve(listener, app).await });
    /// #     Ok(peer)
    /// # }
    /// # #[tokio::main]
    /// # async fn main() -> Result<(), Box<dyn std::error::Error>> {
    /// # let dir = tempfile::tempdir()?;
    /// # let store = Store::open(&dir.path().join("peer.redb"))?;
    /// // `publish` and `serve` are in the crate's own example.
    /// let (domain, claim) = publish(&store)?;
    /// let client = Client::new(&serve(store).await?)?;
    ///
    /// // The root that the domain's latest generation record names.
    /// let root = Membership::new([claim.to_string()]).root();
    /// let snapshot = Cid::from_digest(HashAlg::Sha2_256, &root).ok_or("no digest")?;
    /// let proof = client.proof(&domain, &claim, &snapshot).await?;
    /// assert!(matches!(proof, Proof::Present { .. }));
    ///
    /// // Against another root, the peer's answer proves nothing.
    /// let refused = client.proof(&domain, &claim, &domain).await;
    /// assert!(matches!(refused, Err(ClientError::Unproven { .. })));
    /// # Ok(())
    /// # }
    /// ```
    pub async fn proof(
        &self,
        domain: &Cid,
        member: &Cid,
        snapshot: &Cid,
    ) -> Result<Proof, ClientError> {
        let bytes = self
            .get(
                &format!("/pub/v1/domain/{domain}/proof/{member}"),
                MAX_OBJECT_BYTES,
            )
            .await?;
        let member = member.to_string();
        let proof = proof::read(&bytes).map_err(|reason| ClientError::NoProof {
            member: member.clone(),
            reason,
        })?;
        let holds = snapshot
            .digest()
            .try_into()
            .is_ok_and(|root| verify(&member, &proof, root));
        if !holds {
            return Err(ClientError::Unproven {
                member,
                root: snapshot.to_string(),
            });
        }
        Ok(proof)
    }

    /// The checkpoint origins the peer offers.
    ///
    /// # Errors
    ///
    /// Returns [`ClientError::TooLarge`] if the answer is over 1 MiB, or
    /// [`ClientError`] on a transport or status failure.
    ///
    /// # Examples
    ///
    /// ```
    /// # use std::sync::Arc;
    /// #
    /// # use publet_algorithms::membership::Membership;
    /// # use publet_core::{Cid, HashAlg, Object, cbor::Value};
    /// # use publet_net::{Client, Node, router};
    /// # use publet_store::Store;
    /// # /// Stores a domain with one claim, and returns its name and the claim's.
    /// # fn publish(store: &Store) -> Result<(Cid, Cid), Box<dyn std::error::Error>> {
    /// #     let alice = Cid::of(b"alice's key", HashAlg::Sha2_256).to_string();
    /// #     let object = |kind| Object::builder(kind, &alice).created("2026-10-05T00:00:00Z");
    /// #     let text = |value: &str| Value::Text(value.to_owned());
    /// #
    /// #     let claim = object("claim.prose")
    /// #         .field("class", text("definitional"))
    /// #         .field("lang", text("en"))
    /// #         .field("content", text("spring tide: a tide of greatest range"))
    /// #         .build()?;
    /// #     let member = Cid::of(&claim, HashAlg::DEFAULT);
    /// #     let root = Membership::new([member.to_string()]).root();
    /// #     let snapshot = Cid::from_digest(HashAlg::Sha2_256, &root).ok_or("no digest")?;
    /// #     let manifest = object("domain")
    /// #         .field("label", text("tides"))
    /// #         .field("snapshot", text(&snapshot.to_string()))
    /// #         .field("bound", Value::Uint(1_000_000))
    /// #         .field("size", Value::Uint(claim.len() as u64))
    /// #         .build()?;
    /// #     let domain = Cid::of(&manifest, HashAlg::Sha2_256);
    /// #     let genesis = object("generation")
    /// #         .field("domain", text(&domain.to_string()))
    /// #         .field("index", Value::Uint(0))
    /// #         .field("snapshot", text(&snapshot.to_string()))
    /// #         .field("added", Value::Array(vec![text(&member.to_string())]))
    /// #         .build()?;
    /// #
    /// #     store.put(&member, &claim)?;
    /// #     store.put(&domain, &manifest)?;
    /// #     store.declare(&domain, &[member.to_string()])?;
    /// #     store.put_generation(&domain, 0, &genesis)?;
    /// #     Ok((domain, member))
    /// # }
    /// # /// Serves a store on a free port, and returns its address.
    /// # async fn serve(store: Store) -> Result<String, Box<dyn std::error::Error>> {
    /// #     let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await?;
    /// #     let peer = format!("http://{}", listener.local_addr()?);
    /// #     let app = router(Node::new(Arc::new(store)));
    /// #     tokio::spawn(async move { axum::serve(listener, app).await });
    /// #     Ok(peer)
    /// # }
    /// # #[tokio::main]
    /// # async fn main() -> Result<(), Box<dyn std::error::Error>> {
    /// # let dir = tempfile::tempdir()?;
    /// # let store = Store::open(&dir.path().join("peer.redb"))?;
    /// // `publish` and `serve` are in the crate's own example.
    /// let (domain, _) = publish(&store)?;
    /// let client = Client::new(&serve(store).await?)?;
    /// // A domain at its genesis has no earlier generation to start from.
    /// assert!(client.checkpoints(&domain).await?.is_empty());
    /// # Ok(())
    /// # }
    /// ```
    pub async fn checkpoints(&self, domain: &Cid) -> Result<Vec<u64>, ClientError> {
        let bytes = self
            .get(
                &format!("/pub/v1/domain/{domain}/checkpoints"),
                MAX_OBJECT_BYTES,
            )
            .await?;
        Ok(String::from_utf8_lossy(&bytes)
            .lines()
            .filter_map(|l| l.trim().parse().ok())
            .collect())
    }

    /// Offer one object to the peer, and say whether it was new there.
    ///
    /// A peer that already holds the object answers `409`, which is `false`
    /// here and not an error.
    ///
    /// # Errors
    ///
    /// Returns [`ClientError`] on a transport failure, or a status other than
    /// `202` and `409`, such as the `400` for bytes that are no object.
    ///
    /// # Examples
    ///
    /// ```
    /// # use std::sync::Arc;
    /// #
    /// # use publet_core::{Cid, HashAlg};
    /// # use publet_net::{Client, Node, router};
    /// # use publet_store::Store;
    /// # use publet_core::{Object, cbor::Value};
    /// # /// Serves a store on a free port, and returns its address.
    /// # async fn serve(store: Store) -> Result<String, Box<dyn std::error::Error>> {
    /// #     let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await?;
    /// #     let peer = format!("http://{}", listener.local_addr()?);
    /// #     let app = router(Node::new(Arc::new(store)));
    /// #     tokio::spawn(async move { axum::serve(listener, app).await });
    /// #     Ok(peer)
    /// # }
    /// # #[tokio::main]
    /// # async fn main() -> Result<(), Box<dyn std::error::Error>> {
    /// # let dir = tempfile::tempdir()?;
    /// # let store = Store::open(&dir.path().join("peer.redb"))?;
    /// // `serve` is in the crate's own example.
    /// let client = Client::new(&serve(store).await?)?;
    /// let bytes = Object::builder("claim.prose", &Cid::of(b"alice's key", HashAlg::DEFAULT).to_string())
    ///     .created("2026-10-05T00:00:00Z")
    ///     .field("class", Value::Text("definitional".into()))
    ///     .field("lang", Value::Text("en".into()))
    ///     .field("content", Value::Text("spring tide: a tide of greatest range".into()))
    ///     .build()?;
    /// assert!(client.offer(&bytes).await?, "the peer took it");
    /// assert!(!client.offer(&bytes).await?, "the peer already held it");
    /// # Ok(())
    /// # }
    /// ```
    pub async fn offer(&self, bytes: &[u8]) -> Result<bool, ClientError> {
        let response = self
            .http
            .post(format!("{}/pub/v1/object", self.base))
            .body(bytes.to_vec())
            .send()
            .await
            .map_err(|e| ClientError::Transport(e.to_string()))?;
        match response.status().as_u16() {
            202 => Ok(true),
            409 => Ok(false),
            status => Err(ClientError::Status {
                status,
                path: "/pub/v1/object".to_owned(),
            }),
        }
    }
}
