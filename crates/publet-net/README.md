# publet-net

Retrieval for the
[Publet Protocol](https://github.com/Sustenaut/publet/blob/main/design/spec/specification.md):
an HTTP client and server for signed, content-addressed objects. Its `sync`
copies a bounded collection of them from a peer that need not be trusted, and
tells the peer which generation the reader is at and nothing else about what it
holds.

Licensed under Apache-2.0.

### Documentation

[docs.rs/publet-net](https://docs.rs/publet-net): every public item,
with an example for each public function, and [`TESTING.md`](TESTING.md)
for how each is tested.

### Usage

```toml
[dependencies]
publet-net = "0.6"
# The store it serves from and copies into.
publet-store = "0.6"
# Its identifiers and objects are publet-core's.
publet-core = "0.3"
```

### Example

Bring a replica of a domain up to date, through a proxy that hides who is
asking:

```rust,no_run
use publet_core::Cid;
use publet_net::{Client, SyncError, sync};
use publet_store::Store;

async fn update(replica: &Store, domain: &Cid) -> Result<(), Box<dyn std::error::Error>> {
    let client = Client::with_proxy("https://peer.example", "socks5h://127.0.0.1:9050")?;
    match sync(&client, replica, domain, None).await {
        Ok(synced) => println!("at generation {}, {} new", synced.to, synced.stored),
        Err(SyncError::Refused(why)) => println!("not the domain, nothing stored: {why}"),
        Err(other) => return Err(other.into()),
    }
    Ok(())
}
```

### Minimum Rust version

Rust 1.98, which publet is developed and tested with. The minimum may rise in a
release that bumps the minor version, and never in a patch release.

### Security

Report a vulnerability privately through the repository's Security tab.
[`SECURITY.md`](SECURITY.md) describes what is checked, and
[`SUPPLY-CHAIN.md`](SUPPLY-CHAIN.md) how each dependency is vouched for.
