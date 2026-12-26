# publet-domain

Domains of the
[Publet Protocol](https://github.com/Sustenaut/publet/blob/main/design/spec/specification.md):
a bounded collection of objects that a reader holds in full, and the signed
history of its membership. It checks a history that someone else sent, so the
sender need not be trusted.

Licensed under Apache-2.0.

### Documentation

[docs.rs/publet-domain](https://docs.rs/publet-domain): every public item,
with an example for each public function, and [`TESTING.md`](TESTING.md)
for how each is tested.

### Usage

```toml
[dependencies]
publet-domain = "0.6"
# Its identifiers and objects are publet-core's.
publet-core = "0.3"
```

### Example

A record that says a member was removed, without saying why, is refused:

```rust
use std::collections::BTreeMap;

use publet_core::{Cid, HashAlg, Object, cbor::Value};
use publet_domain::{Generation, GenerationError};

let name = |text: &str| Cid::of(text.as_bytes(), HashAlg::Sha2_256).to_string();
let bytes = Object::builder("generation", &name("the publisher's key"))
    .created("2026-10-05T00:00:00Z")
    .field("domain", Value::Text(name("the domain's manifest")))
    .field("index", Value::Uint(1))
    .field("parent", Value::Text(name("the record before")))
    .field("snapshot", Value::Text(name("the membership root")))
    .field("removed", Value::Array(vec![Value::Map(BTreeMap::from([
        ("cid".to_owned(), Value::Text(name("a member"))),
        ("cause".to_owned(), Value::Text("tombstone".into())),
    ]))]))
    .build()?;
let read = Generation::from_object(Object::parse(&bytes)?.peek());
assert!(matches!(read, Err(GenerationError::UnaccountedRemoval { .. })));
# Ok::<(), Box<dyn std::error::Error>>(())
```

### Minimum Rust version

Rust 1.88, tested in CI. The minimum may rise in a release that bumps the
minor version, and never in a patch release.

### Security

Report a vulnerability privately through the repository's Security tab.
[`SECURITY.md`](SECURITY.md) describes what is checked, and
[`SUPPLY-CHAIN.md`](SUPPLY-CHAIN.md) how each dependency is vouched for.
