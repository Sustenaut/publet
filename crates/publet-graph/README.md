# publet-graph

The object graph of the
[Publet Protocol](https://github.com/Sustenaut/publet/blob/main/design/spec/specification.md):
typed views of verified objects, edge indices, lineage, dependency
closures, equivalence classes, definitional divergence, and how each
signature stands under a reader's policy. It answers structural questions
and makes no judgements: whose assertions count is a parameter.

Licensed under Apache-2.0.

### Documentation

[docs.rs/publet-graph](https://docs.rs/publet-graph): every public item,
with an example for each public function, and [`TESTING.md`](TESTING.md)
for how each is tested.

### Usage

```toml
[dependencies]
publet-graph = "0.6"
# The objects it holds are publet-core's.
publet-core = "0.3"
```

### Example

A claim added to a graph, and found again by its identifier:

```rust
use publet_core::{Cid, HashAlg, Object, cbor::Value};
use publet_graph::Graph;

let author = Cid::of(b"the author's key object", HashAlg::DEFAULT).to_string();
let bytes = Object::builder("claim.prose", &author)
    .created("2026-10-05T00:00:00Z")
    .field("content", Value::Text("A litre is a cubic decimetre.".into()))
    .field("class", Value::Text("definitional".into()))
    .field("lang", Value::Text("en".into()))
    .build()?;
let cid = Cid::of(&bytes, HashAlg::DEFAULT);

let mut graph = Graph::new();
graph.insert(&cid, Object::parse(&bytes)?.verify(&cid)?)?;
assert_eq!(graph.object(&cid).map(Object::kind), Some("claim.prose"));
# Ok::<(), Box<dyn std::error::Error>>(())
```

### Minimum Rust version

Rust 1.88, tested in CI. The minimum may rise in a release that bumps the
minor version, and never in a patch release.

### Security

Report a vulnerability privately through the repository's Security tab.
[`SECURITY.md`](SECURITY.md) describes what is checked, and
[`SUPPLY-CHAIN.md`](SUPPLY-CHAIN.md) how each dependency is vouched for.
