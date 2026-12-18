//! `pub make-public`: publish one signed record, and check what a project
//! has published.
//!
//! A project keeps everything it signs in a private storage tenant and
//! what it publishes in a public one. A record is published once every
//! record it links to directly is published; nothing is published as a
//! side effect of publishing something else. The links that block are the
//! ones inside the record, which its own hash covers:
//!
//! | In the record | Must be published first? |
//! |---|---|
//! | `depends` | yes |
//! | `evidence` naming a claim or a blob | yes |
//! | `evidence` naming something external | no |
//! | a claim's `data` blob | yes |
//! | a claim's `medium` blob | no: it may be the paper itself |
//! | a document's items | yes |
//! | a relation's `from` and `to` | yes, both |
//! | an annotation's `target` | yes, except a `published` one's |
//! | `basis` | no |
//!
//! A document's renders, and the record's signatures and its author's key
//! object, go public with it.
//!
//! `pub make-public RECORD` lists the record's direct links and stops,
//! naming them, if any is not published. Otherwise it shows what becomes
//! public, asks, and writes a signed `published` annotation (Section 7.1):
//! which record, when, by whom. It adds the record to the project's list
//! and carries the record, its signatures, the key objects and the
//! annotation in the checkout, for the pull request that publishes them.
//!
//! `pub make-public --verify` is what CI on that pull request runs, and
//! what the copy workflow runs again before it writes anything: each
//! carried file against its name, each `published` annotation's signature
//! by a publisher the project lists, and the link rule against the list.
//! It reads nothing but the checkout. A link the list does not settle is
//! printed for the caller to look up in the public tenant, or in another
//! corpus's public tenant, which `pub` itself never contacts.
//!
//! The project's settings are the `publishing` block of its
//! `pubrules.json`, whose shape and version publet owns ([`VERSION`]).
//!
//! Exit codes follow the pub* command-line rules (pubcli's RULES.md,
//! CLI-03): 0 done or passed, 1 the answer is no (an unpublished link, a
//! failed check), 2 usage, 65 a file that is there but wrong, 66 a record
//! or file not found, 77 a question with no terminal to ask on, 78 the
//! `publishing` block missing or wrong.

use std::collections::{BTreeMap, BTreeSet};
use std::io::{BufRead, IsTerminal, Write};
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use publet_core::{Cid, HashAlg, Object, SigAlg, cbor::Value};

/// The `publishing` block's version this pub reads.
pub(crate) const VERSION: u64 = 1;
/// The block's name in `pubrules.json`.
const BLOCK: &str = "publishing";
/// The project configuration file the block lives in.
const CONFIG: &str = "pubrules.json";
/// The list file's schema.
const LIST_SCHEMA: &str = "publet.published/1";
/// What `--verify --json` prints.
const VERIFY_SCHEMA: &str = "pub.make-public/1";
/// The annotation kind that flags a record as published.
pub(crate) const KIND: &str = "published";
/// The purpose a record's author signs it for.
const AUTHORED: &str = "authored";

/// A failure, by its pubcli kind (CLI-03).
#[derive(Debug)]
enum Failure {
    No(String),
    Usage(String),
    BadData(String),
    NoInput(String),
    Denied(String),
    Config(String),
}

impl Failure {
    fn code(&self) -> u8 {
        match self {
            Self::No(_) => 1,
            Self::Usage(_) => 2,
            Self::BadData(_) => 65,
            Self::NoInput(_) => 66,
            Self::Denied(_) => 77,
            Self::Config(_) => 78,
        }
    }

    fn message(&self) -> &str {
        match self {
            Self::No(m)
            | Self::Usage(m)
            | Self::BadData(m)
            | Self::NoInput(m)
            | Self::Denied(m)
            | Self::Config(m) => m,
        }
    }
}

const USAGE: &str = "usage: pub make-public RECORD [-n|--dry-run] [-y|--yes] [--no-input] [--key-file FILE]\n       pub make-public --verify [--json]";

/// `pub make-public`.
pub(crate) fn run(args: &[String]) -> ExitCode {
    match dispatch(args) {
        Ok(code) => ExitCode::from(code),
        Err(failure) => {
            eprintln!("pub make-public: {}", failure.message());
            ExitCode::from(failure.code())
        }
    }
}

#[derive(Default)]
#[allow(clippy::struct_excessive_bools)] // one per flag of the command line
struct Options {
    record: Option<String>,
    verify: bool,
    json: bool,
    dry_run: bool,
    yes: bool,
    no_input: bool,
    key_file: Option<PathBuf>,
}

fn parse(args: &[String]) -> Result<Options, Failure> {
    let mut o = Options::default();
    let mut rest = args.iter();
    while let Some(arg) = rest.next() {
        match arg.as_str() {
            "--verify" => o.verify = true,
            "--json" => o.json = true,
            "-n" | "--dry-run" => o.dry_run = true,
            "-y" | "--yes" => o.yes = true,
            "--no-input" => o.no_input = true,
            "-h" | "--help" => return Err(Failure::Usage(USAGE.to_owned())),
            "--key-file" => {
                let file = rest
                    .next()
                    .ok_or_else(|| Failure::Usage("--key-file needs a FILE".to_owned()))?;
                o.key_file = Some(PathBuf::from(file));
            }
            other if other.starts_with("--key-file=") => {
                o.key_file = other.strip_prefix("--key-file=").map(PathBuf::from);
            }
            other if other.starts_with('-') => {
                return Err(Failure::Usage(format!("unknown option {other}\n{USAGE}")));
            }
            other => {
                if o.record.is_some() {
                    return Err(Failure::Usage(format!(
                        "name one record; {other} is a second\n{USAGE}"
                    )));
                }
                o.record = Some(other.to_owned());
            }
        }
    }
    if o.verify == o.record.is_some() {
        return Err(Failure::Usage(format!(
            "name a RECORD to publish, or --verify the list\n{USAGE}"
        )));
    }
    if o.verify && (o.dry_run || o.yes || o.key_file.is_some()) {
        return Err(Failure::Usage(
            "--verify only reads: it takes --json and nothing else".to_owned(),
        ));
    }
    Ok(o)
}

fn dispatch(args: &[String]) -> Result<u8, Failure> {
    let options = parse(args)?;
    let here = std::env::current_dir().map_err(|e| Failure::NoInput(e.to_string()))?;
    let project = Project::find(&here)?;
    if options.verify {
        verify(&project, options.json)
    } else {
        publish(&project, &options)
    }
}

// ---------------------------------------------------------------- the block

/// Another corpus whose public files count as published here.
struct Elsewhere {
    url: String,
    objects: Option<PathBuf>,
}

/// A project: its root, and its `publishing` block.
struct Project {
    root: PathBuf,
    publishers: BTreeSet<String>,
    public_tenant: String,
    list: PathBuf,
    carried: PathBuf,
    objects: Vec<PathBuf>,
    blobs: Vec<PathBuf>,
    elsewhere: Vec<Elsewhere>,
}

/// A path from the block: `~/` is the home directory, anything else is
/// relative to the project's root.
fn resolve(root: &Path, raw: &str) -> PathBuf {
    match (raw.strip_prefix("~/"), std::env::var_os("HOME")) {
        (Some(rest), Some(home)) => PathBuf::from(home).join(rest),
        _ => root.join(raw),
    }
}

impl Project {
    /// The nearest `pubrules.json` at or above `start` with a
    /// `publishing` block.
    fn find(start: &Path) -> Result<Self, Failure> {
        let mut dir = Some(start);
        while let Some(d) = dir {
            let path = d.join(CONFIG);
            if path.is_file() {
                let json = crate::payload::read_json(&path).map_err(Failure::Config)?;
                return Self::read(d, &json);
            }
            dir = d.parent();
        }
        Err(Failure::Config(format!(
            "no {CONFIG} here or above: run in a project whose {CONFIG} has a `{BLOCK}` block"
        )))
    }

    fn read(root: &Path, config: &serde_json::Value) -> Result<Self, Failure> {
        let bad = |what: &str| Failure::Config(format!("{CONFIG}: {BLOCK}: {what}"));
        let block = config.get(BLOCK).ok_or_else(|| {
            Failure::Config(format!(
                "{CONFIG} has no `{BLOCK}` block: it names the project's tenants and publishers"
            ))
        })?;
        if block.get("version").and_then(serde_json::Value::as_u64) != Some(VERSION) {
            return Err(bad(&format!(
                "version must be {VERSION}, the one this pub reads"
            )));
        }
        let texts = |key: &str| -> Vec<String> {
            block
                .get(key)
                .and_then(serde_json::Value::as_array)
                .into_iter()
                .flatten()
                .filter_map(|v| v.as_str().map(str::to_owned))
                .collect()
        };
        let publishers: BTreeSet<String> = texts("publishers").into_iter().collect();
        if publishers.is_empty() {
            return Err(bad(
                "publishers must list the key objects allowed to sign a published record",
            ));
        }
        for p in &publishers {
            if p.parse::<Cid>().is_err() {
                return Err(bad(&format!("publishers: {p} is not an identifier")));
            }
        }
        let tenants = block
            .get("tenants")
            .and_then(serde_json::Value::as_array)
            .ok_or_else(|| bad("tenants must list the private tenant and the public one"))?;
        let mut public = Vec::new();
        let mut private = 0_usize;
        for t in tenants {
            let name = t.get("name").and_then(serde_json::Value::as_str);
            match (name, t.get("private").and_then(serde_json::Value::as_bool)) {
                (Some(n), Some(false)) if !n.is_empty() => public.push(n.to_owned()),
                (Some(n), Some(true)) if !n.is_empty() => private = private.saturating_add(1),
                _ => {
                    return Err(bad(
                        "each tenant is {\"name\": \"...\", \"private\": true|false}",
                    ));
                }
            }
        }
        let ([public_tenant], 1) = (public.as_slice(), private) else {
            return Err(bad(
                "tenants must list exactly one private tenant and one public one",
            ));
        };
        let path = |key: &str, default: &str| {
            resolve(
                root,
                block
                    .get(key)
                    .and_then(serde_json::Value::as_str)
                    .unwrap_or(default),
            )
        };
        let mut elsewhere = Vec::new();
        for e in block
            .get("elsewhere")
            .and_then(serde_json::Value::as_array)
            .into_iter()
            .flatten()
        {
            let url = e
                .get("url")
                .and_then(serde_json::Value::as_str)
                .filter(|u| u.starts_with("https://"))
                .ok_or_else(|| {
                    bad("each of elsewhere is {\"url\": \"https://...\", \"objects\": DIR}")
                })?;
            elsewhere.push(Elsewhere {
                url: url.trim_end_matches('/').to_owned(),
                objects: e
                    .get("objects")
                    .and_then(serde_json::Value::as_str)
                    .map(|o| resolve(root, o)),
            });
        }
        Ok(Self {
            root: root.to_path_buf(),
            publishers,
            public_tenant: public_tenant.clone(),
            list: path("list", "published.json"),
            carried: path("carried", "published/objects"),
            objects: texts("objects").iter().map(|o| resolve(root, o)).collect(),
            blobs: texts("blobs").iter().map(|o| resolve(root, o)).collect(),
            elsewhere,
        })
    }

    fn shown(&self, path: &Path) -> String {
        path.strip_prefix(&self.root)
            .unwrap_or(path)
            .display()
            .to_string()
    }
}

// ----------------------------------------------------------------- the list

/// One file that goes public with an entry, in the order the copy writes.
#[derive(Clone, Debug, PartialEq, Eq)]
struct File {
    cid: String,
    role: Role,
    /// Its file name in the public tenant, under its SHA-256: an object's
    /// identifier as a corpus names it, and a blob's the same with the
    /// extension its media type gives, so either is found from its CID.
    name: String,
}

impl File {
    fn object(cid: &str, role: Role) -> Self {
        Self {
            cid: cid.to_owned(),
            role,
            name: file_name(cid),
        }
    }

    fn blob(cid: &str, role: Role, ext: &str) -> Self {
        Self {
            cid: cid.to_owned(),
            role,
            name: blob_name(cid, ext),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Role {
    /// The record itself when it is a blob.
    Content,
    /// A document's rendering output.
    Render,
    /// A key object a signature needs.
    Key,
    /// The record.
    Record,
    /// A signature.
    Signature,
    /// The `published` annotation, always last.
    Published,
}

impl Role {
    fn name(self) -> &'static str {
        match self {
            Self::Content => "content",
            Self::Render => "render",
            Self::Key => "key",
            Self::Record => "record",
            Self::Signature => "signature",
            Self::Published => "published",
        }
    }

    fn parse(text: &str) -> Option<Self> {
        Some(match text {
            "content" => Self::Content,
            "render" => Self::Render,
            "key" => Self::Key,
            "record" => Self::Record,
            "signature" => Self::Signature,
            "published" => Self::Published,
            _ => return None,
        })
    }

    /// Whether the file is in the checkout: everything but the content
    /// and renders, which stay in the private tenant until the copy.
    fn carried(self) -> bool {
        !matches!(self, Self::Content | Self::Render)
    }
}

struct Entry {
    record: String,
    published: String,
    files: Vec<File>,
}

fn read_list(project: &Project) -> Result<Vec<Entry>, Failure> {
    if !project.list.exists() {
        return Ok(Vec::new());
    }
    let shown = project.shown(&project.list);
    let json = crate::payload::read_json(&project.list).map_err(Failure::BadData)?;
    let bad = |what: &str| Failure::BadData(format!("{shown}: {what}"));
    if json.get("schema").and_then(serde_json::Value::as_str) != Some(LIST_SCHEMA) {
        return Err(bad(&format!("schema must be {LIST_SCHEMA}")));
    }
    let mut out = Vec::new();
    for (i, e) in json
        .get("published")
        .and_then(serde_json::Value::as_array)
        .ok_or_else(|| bad("published must be a list"))?
        .iter()
        .enumerate()
    {
        let text = |k: &str| {
            e.get(k)
                .and_then(serde_json::Value::as_str)
                .map(str::to_owned)
                .ok_or_else(|| bad(&format!("published[{i}] has no {k}")))
        };
        let mut files = Vec::new();
        for f in e
            .get("files")
            .and_then(serde_json::Value::as_array)
            .ok_or_else(|| bad(&format!("published[{i}] has no files")))?
        {
            let cid = f.get("cid").and_then(serde_json::Value::as_str);
            let role = f
                .get("role")
                .and_then(serde_json::Value::as_str)
                .and_then(Role::parse);
            let name = f.get("name").and_then(serde_json::Value::as_str);
            let (Some(cid), Some(role), Some(name)) = (cid, role, name) else {
                return Err(bad(&format!(
                    "published[{i}]: each file is {{cid, role, name}}"
                )));
            };
            files.push(File {
                cid: cid.to_owned(),
                role,
                name: name.to_owned(),
            });
        }
        out.push(Entry {
            record: text("record")?,
            published: text("published")?,
            files,
        });
    }
    Ok(out)
}

fn write_list(project: &Project, entries: &[Entry]) -> Result<(), Failure> {
    let published: Vec<serde_json::Value> = entries
        .iter()
        .map(|e| {
            serde_json::json!({
                "record": e.record,
                "published": e.published,
                "files": e.files.iter().map(|f| serde_json::json!({"cid": f.cid, "role": f.role.name(), "name": f.name})).collect::<Vec<_>>(),
            })
        })
        .collect();
    let doc = serde_json::json!({"schema": LIST_SCHEMA, "published": published});
    let text = serde_json::to_string_pretty(&doc).map_err(|e| Failure::BadData(e.to_string()))?;
    if let Some(parent) = project.list.parent() {
        std::fs::create_dir_all(parent).map_err(|e| Failure::BadData(e.to_string()))?;
    }
    std::fs::write(&project.list, format!("{text}\n")).map_err(|e| Failure::BadData(e.to_string()))
}

/// A carried or stored object's file name: its identifier, which is the
/// SHA-256 of its bytes, so storage files it under the same hash.
pub(crate) fn file_name(cid: &str) -> String {
    format!("{}.cbor", cid.replace(':', "_"))
}

/// A blob's file name in a public tenant: its identifier, as an object's,
/// with the extension of what it is.
pub(crate) fn blob_name(cid: &str, ext: &str) -> String {
    format!("{}.{ext}", cid.replace(':', "_"))
}

/// The extension a blob of `media` is stored under.
fn media_ext(media: &str) -> Option<&'static str> {
    Some(match media.split(';').next().unwrap_or(media).trim() {
        "application/pdf" => "pdf",
        "application/json" => "json",
        "application/cbor" => "cbor",
        "text/csv" => "csv",
        "text/plain" => "txt",
        "image/png" => "png",
        "image/jpeg" => "jpg",
        "image/svg+xml" => "svg",
        _ => return None,
    })
}

/// The SHA-256 of a file named by `cid`, as storage names it (hex).
fn storage_id(cid: &Cid) -> String {
    cid.digest()
        .iter()
        .fold(String::with_capacity(64), |mut acc, b| {
            use std::fmt::Write as _;
            let _ = write!(acc, "{b:02x}");
            acc
        })
}

// -------------------------------------------------------------------- links

/// A direct link: what it names, and its file name in a public tenant
/// where its identifier gives one: always for an object, and for a blob
/// whose citing record states its media type. A blob cited as evidence
/// states none, so only the project's own list can settle it.
pub(crate) struct Link {
    pub(crate) cid: String,
    pub(crate) name: Option<String>,
}

/// A record's direct links that must be published first, per the table in
/// this module's documentation: and the blob a claim's `data` names, which a
/// reader needs to check the claim as much as `depends`. A claim's `medium`
/// never blocks: an extract's medium may be the paper itself, which a
/// project may not publish.
pub(crate) fn links(object: &Object) -> Vec<Link> {
    let body = object.body();
    let mut out: Vec<Link> = Vec::new();
    let object_link = |v: Option<&Value>, out: &mut Vec<Link>| {
        if let Some(cid) = v.and_then(Value::as_text) {
            out.push(Link {
                cid: cid.to_owned(),
                name: Some(file_name(cid)),
            });
        }
    };
    match object.kind() {
        "claim.prose" => {
            if let Some(Value::Array(depends)) = body.get("depends") {
                for d in depends {
                    object_link(Some(d), &mut out);
                }
            }
            if let Some(Value::Array(evidence)) = body.get("evidence") {
                for e in evidence {
                    match e.get("kind").and_then(Value::as_text) {
                        Some("claim") => object_link(e.get("ref"), &mut out),
                        Some("blob") => {
                            out.extend(e.get("ref").and_then(Value::as_text).map(|c| Link {
                                cid: c.to_owned(),
                                name: None,
                            }));
                        }
                        _ => {}
                    }
                }
            }
            if let Some(file) = body.get("data")
                && let Some(cid) = file.get("ref").and_then(Value::as_text)
            {
                let name = file
                    .get("media")
                    .and_then(Value::as_text)
                    .and_then(media_ext)
                    .map(|ext| blob_name(cid, ext));
                out.push(Link {
                    cid: cid.to_owned(),
                    name,
                });
            }
        }
        "doc" => {
            if let Some(Value::Array(sections)) = body.get("sections") {
                for s in sections {
                    if let Some(Value::Array(items)) = s.get("items") {
                        for i in items {
                            object_link(i.get("ref"), &mut out);
                        }
                    }
                }
            }
        }
        "claim.relation" => {
            object_link(body.get("from"), &mut out);
            object_link(body.get("to"), &mut out);
        }
        "claim.annotation" if body.get("kind").and_then(Value::as_text) != Some(KIND) => {
            object_link(body.get("target"), &mut out);
        }
        _ => {}
    }
    let mut seen = BTreeSet::new();
    out.retain(|l| seen.insert(l.cid.clone()));
    out
}

// ------------------------------------------------------------------ finding

/// Where `pub make-public` finds what it publishes: the project's
/// `objects` directories, for objects named as a corpus names them, and its
/// `blobs` directories, for any file whose bytes hash to the identifier.
struct Finder<'a> {
    project: &'a Project,
    /// Every object in the `objects` directories, read once.
    objects: BTreeMap<String, Vec<u8>>,
}

impl<'a> Finder<'a> {
    fn new(project: &'a Project) -> Result<Self, Failure> {
        let mut objects = BTreeMap::new();
        for dir in project
            .objects
            .iter()
            .chain(std::iter::once(&project.carried))
        {
            let Ok(read) = std::fs::read_dir(dir) else {
                continue;
            };
            for entry in read.flatten() {
                let name = entry.file_name().to_string_lossy().into_owned();
                let Some(cid) = name.strip_suffix(".cbor").map(|s| s.replacen('_', ":", 2)) else {
                    continue;
                };
                let Ok(parsed) = cid.parse::<Cid>() else {
                    continue;
                };
                let bytes =
                    std::fs::read(entry.path()).map_err(|e| Failure::NoInput(e.to_string()))?;
                if !parsed.verifies(&bytes) {
                    return Err(Failure::BadData(format!(
                        "{} does not hash to its name",
                        project.shown(&entry.path())
                    )));
                }
                objects.insert(cid, bytes);
            }
        }
        Ok(Self { project, objects })
    }

    fn object(&self, cid: &str) -> Option<Object> {
        let bytes = self.objects.get(cid)?;
        let parsed: Cid = cid.parse().ok()?;
        Some(
            Object::parse(bytes)
                .ok()?
                .verify(&parsed)
                .ok()?
                .into_inner(),
        )
    }

    /// The extension of a local file holding `cid`'s bytes, if one does.
    fn blob(&self, cid: &Cid) -> Option<String> {
        self.project.blobs.iter().find_map(|dir| {
            std::fs::read_dir(dir)
                .into_iter()
                .flatten()
                .flatten()
                .find_map(|e| {
                    let path = e.path();
                    (path.is_file() && std::fs::read(&path).is_ok_and(|b| cid.verifies(&b))).then(
                        || {
                            path.extension().map_or_else(
                                || "bin".to_owned(),
                                |x| x.to_string_lossy().to_lowercase(),
                            )
                        },
                    )
                })
        })
    }

    /// The signatures over `cid` that its author made.
    fn signatures(&self, cid: &str, author: &str) -> Vec<String> {
        let mut out = Vec::new();
        for sig in self.objects.keys() {
            let Some(o) = self.object(sig) else { continue };
            if o.kind() == "sig"
                && o.author().to_string() == author
                && o.body().get("target").and_then(Value::as_text) == Some(cid)
            {
                out.push(sig.clone());
            }
        }
        out
    }
}

// ---------------------------------------------------------------- publishing

#[allow(clippy::too_many_lines)] // the four steps, in the order a reader checks them
fn publish(project: &Project, options: &Options) -> Result<u8, Failure> {
    let raw = options.record.clone().unwrap_or_default();
    let cid: Cid = raw
        .parse()
        .map_err(|_| Failure::Usage(format!("{raw} is not an identifier")))?;
    let record = cid.to_string();
    let entries = read_list(project)?;
    if entries.iter().any(|e| e.record == record) {
        println!(
            "{record} is already published ({})",
            project.shown(&project.list)
        );
        return Ok(0);
    }
    let finder = Finder::new(project)?;
    let listed: BTreeSet<&str> = entries.iter().map(|e| e.record.as_str()).collect();

    // What goes public, in the order the copy writes it.
    let mut files = Vec::new();
    let mut links_of = Vec::new();
    if let Some(object) = finder.object(&record) {
        links_of = links(&object);
        if object.kind() == "doc" {
            files.extend(renders(&cid).into_iter().map(|(path, c)| {
                let ext = Path::new(&path)
                    .extension()
                    .map_or_else(|| "bin".to_owned(), |x| x.to_string_lossy().to_lowercase());
                File::blob(&c, Role::Render, &ext)
            }));
        }
        let author = object.author().to_string();
        let key_found = finder.object(&author).is_some_and(|k| k.kind() == "key");
        if !key_found {
            return Err(Failure::NoInput(format!(
                "{record}'s author key {author} is not in the project's objects; \
                 a reader needs it to check the record's signature"
            )));
        }
        files.push(File::object(&author, Role::Key));
        files.push(File::object(&record, Role::Record));
        let sigs = finder.signatures(&record, &author);
        if sigs.is_empty() {
            return Err(Failure::No(format!(
                "{record} has no signature by its author in the project's objects; sign it first"
            )));
        }
        files.extend(sigs.iter().map(|s| File::object(s, Role::Signature)));
    } else if let Some(ext) = finder.blob(&cid) {
        files.push(File::blob(&record, Role::Content, &ext));
    } else {
        return Err(Failure::NoInput(format!(
            "{record} is in none of the project's objects or blobs directories"
        )));
    }

    // Step 1: every direct link must be published already.
    let mut unpublished = Vec::new();
    println!("{record} links to {} record(s):", links_of.len());
    for link in &links_of {
        let state = if listed.contains(link.cid.as_str()) {
            "published here".to_owned()
        } else if let Some(e) = published_elsewhere(project, link) {
            format!("public at {}", e.url)
        } else {
            unpublished.push(link.cid.clone());
            "NOT PUBLISHED".to_owned()
        };
        println!("  {}  {state}", link.cid);
    }
    if !unpublished.is_empty() {
        return Err(Failure::No(format!(
            "{} link(s) of {record} are not published yet: {}. Publish each first, on its own; \
             nothing is published as a side effect of publishing something else",
            unpublished.len(),
            unpublished.join(", ")
        )));
    }

    // Step 2: what becomes public, and the question.
    println!(
        "This becomes public in {}, for good:",
        project.public_tenant
    );
    for f in &files {
        println!("  {:<9}  {}", f.role.name(), f.cid);
    }
    println!(
        "  {:<9}  a `published` annotation of {record}, signed by you",
        "published"
    );
    if options.dry_run {
        println!("dry run: nothing written");
        return Ok(0);
    }
    if !options.yes {
        if options.no_input || !std::io::stdin().is_terminal() {
            return Err(Failure::Denied(
                "publishing needs a yes: run at a terminal, or pass --yes".to_owned(),
            ));
        }
        print!("Publish it? Copies spread, and this cannot be undone. [y/N] ");
        let _ = std::io::stdout().flush();
        let mut answer = String::new();
        let _ = std::io::stdin().lock().read_line(&mut answer);
        if !matches!(answer.trim(), "y" | "Y" | "yes") {
            println!("nothing written");
            return Ok(1);
        }
    }

    // Step 3: the signed `published` annotation.
    let (seed, key, alg) = publisher(project, &finder, options.key_file.as_deref())?;
    let created = crate::sign::created();
    let bytes = Object::builder("claim.annotation", &key)
        .created(&created)
        .field("kind", Value::Text(KIND.to_owned()))
        .field("target", Value::Text(record.clone()))
        .field("scope", crate::compose::scope_value("unconditional"))
        .field("value", Value::Map(BTreeMap::new()))
        .build()
        .map_err(|e| Failure::BadData(e.to_string()))?;
    let published = Cid::of(&bytes, HashAlg::DEFAULT);
    let sig_value = match &seed {
        Secret::Seed(seed) => crate::sign::sign_value(alg, seed, AUTHORED, &bytes)
            .map_err(|e| Failure::BadData(e.to_string()))?,
        Secret::Held {
            key_ref,
            public,
            program,
        } => crate::sign::held_value(program, key_ref, public, AUTHORED, &published, &bytes)
            .map_err(Failure::BadData)?,
    };
    let sig_bytes = Object::builder("sig", &key)
        .created(&created)
        .field("target", Value::Text(published.to_string()))
        .field("alg", Value::Text(alg.id().to_owned()))
        .field("value", Value::Bytes(sig_value))
        .field("purpose", Value::Text(AUTHORED.to_owned()))
        .build()
        .map_err(|e| Failure::BadData(e.to_string()))?;
    let sig = Cid::of(&sig_bytes, HashAlg::DEFAULT);

    // Step 4: carry the files in the checkout, and list the record.
    std::fs::create_dir_all(&project.carried).map_err(|e| Failure::BadData(e.to_string()))?;
    let write = |cid: &str, bytes: &[u8]| {
        std::fs::write(project.carried.join(file_name(cid)), bytes)
            .map_err(|e| Failure::BadData(e.to_string()))
    };
    for f in files.iter().filter(|f| f.role.carried()) {
        if let Some(b) = finder.objects.get(&f.cid) {
            write(&f.cid, b)?;
        }
    }
    if let Some(b) = finder.objects.get(&key) {
        write(&key, b)?;
    }
    write(&published.to_string(), &bytes)?;
    write(&sig.to_string(), &sig_bytes)?;
    let mut all = files;
    if !all.iter().any(|f| f.cid == key) {
        all.push(File::object(&key, Role::Key));
    }
    all.push(File::object(&sig.to_string(), Role::Signature));
    all.push(File::object(&published.to_string(), Role::Published));
    let mut entries = entries;
    entries.push(Entry {
        record: record.clone(),
        published: published.to_string(),
        files: all,
    });
    write_list(project, &entries)?;

    println!("published  {published}");
    println!();
    println!(
        "Prepared in the checkout: {} and {}.",
        project.shown(&project.list),
        project.shown(&project.carried)
    );
    println!("Open the pull request that publishes it:");
    println!("  git switch -c make-public/{}", short(&record));
    println!(
        "  git add {} {}",
        project.shown(&project.list),
        project.shown(&project.carried)
    );
    println!("  git commit -m \"Make {} public\"", short(&record));
    println!("  then push the branch and open its pull request");
    println!(
        "CI checks it again; on merge, the copy workflow copies it to {}.",
        project.public_tenant
    );
    Ok(0)
}

fn short(cid: &str) -> String {
    cid.rsplit(':')
        .next()
        .unwrap_or(cid)
        .chars()
        .take(12)
        .collect()
}

/// How the publisher signs: with a secret here, or with a key a KMS holds,
/// through the program `$PUB_SIGNER` names.
enum Secret {
    Seed([u8; 32]),
    Held {
        key_ref: String,
        public: Vec<u8>,
        program: String,
    },
}

/// The publisher's secret, key object and the algorithm it states:
/// `--key-file`, or this workspace's key, local or held in a KMS. Its key
/// object must be one the project lists.
fn publisher(
    project: &Project,
    finder: &Finder<'_>,
    key_file: Option<&Path>,
) -> Result<(Secret, String, SigAlg), Failure> {
    if key_file.is_none()
        && let Some(found) = held_publisher(project, finder)?
    {
        return Ok(found);
    }
    let path = key_file.map_or_else(
        || project.root.join(crate::workspace::DIR).join("signing.key"),
        Path::to_path_buf,
    );
    let seed = crate::sign::read_seed(&path).map_err(|e| {
        Failure::NoInput(format!("{e}; pass --key-file FILE, a publisher's secret"))
    })?;
    for key in &project.publishers {
        if let Some(o) = finder.object(key)
            && let Some((alg, stated)) = publet_graph::key_of(&o)
            && publet_core::verifying_key(alg, &seed).is_ok_and(|held| held == stated)
        {
            crate::sign::warn_if_legacy(alg);
            return Ok((Secret::Seed(seed), key.clone(), alg));
        }
    }
    Err(Failure::Denied(format!(
        "{} is not the secret of a publisher {CONFIG} lists whose key object is in the \
         project's objects: only a listed publisher may sign a published record",
        path.display()
    )))
}

/// The workspace's KMS-held key, if a KMS holds it: refused unless the
/// project lists its key object as a publisher and `$PUB_SIGNER` is set.
fn held_publisher(
    project: &Project,
    finder: &Finder<'_>,
) -> Result<Option<(Secret, String, SigAlg)>, Failure> {
    let Ok(ws) = crate::workspace::Workspace::open(&project.root) else {
        return Ok(None);
    };
    let Some(key_ref) = crate::sign::key_ref(&ws) else {
        return Ok(None);
    };
    let author = ws.get("author").unwrap_or_default();
    let listed = project.publishers.iter().any(|k| *k == author);
    let key = finder.object(&author).filter(|_| listed).ok_or_else(|| {
        Failure::Denied(format!(
            "{author}, this workspace's KMS key, is not a publisher {CONFIG} lists whose key \
             object is in the project's objects: only a listed publisher may sign a published record"
        ))
    })?;
    let Some((SigAlg::MlDsa87, public)) = publet_graph::key_of(&key) else {
        return Err(Failure::BadData(format!(
            "{author} is not an ML-DSA-87 key"
        )));
    };
    let program = crate::sign::signer_program().ok_or_else(|| {
        Failure::NoInput(format!(
            "this workspace's key is held in a KMS ({key_ref}): set {} to a program that signs \
             a request's mu",
            crate::sign::SIGNER_VAR
        ))
    })?;
    Ok(Some((
        Secret::Held {
            key_ref,
            public: public.to_vec(),
            program,
        },
        author,
        SigAlg::MlDsa87,
    )))
}

/// The renders of a document pinned in this directory's workspace, if
/// there is one: they go public with it.
fn renders(doc: &Cid) -> Vec<(String, String)> {
    let Ok(here) = std::env::current_dir() else {
        return Vec::new();
    };
    let Ok(ws) = crate::workspace::Workspace::open(&here) else {
        return Vec::new();
    };
    let Ok(store) = ws.store() else {
        return Vec::new();
    };
    let Ok(graph) = crate::build::graph_of(&store) else {
        return Vec::new();
    };
    crate::render::active_rendering(&graph, doc)
        .map(|p| p.outputs)
        .unwrap_or_default()
}

/// The other corpus whose local copy of its public files holds `link`.
fn published_elsewhere<'p>(project: &'p Project, link: &Link) -> Option<&'p Elsewhere> {
    let name = link.name.as_ref()?;
    project.elsewhere.iter().find(|e| {
        e.objects
            .as_ref()
            .is_some_and(|dir| dir.join(name).is_file())
    })
}

// ----------------------------------------------------------------- verifying

/// A link the list does not settle, for the caller to look up.
struct Lookup {
    cid: String,
    needed_by: String,
    /// Where it would be in each public tenant to try: none for a blob
    /// whose name its identifier does not give.
    addresses: Vec<String>,
}

#[allow(clippy::too_many_lines)]
fn verify(project: &Project, json: bool) -> Result<u8, Failure> {
    let entries = read_list(project)?;
    let mut problems: Vec<String> = Vec::new();
    let mut lookups: Vec<Lookup> = Vec::new();
    let mut earlier: BTreeSet<String> = BTreeSet::new();
    let all: BTreeSet<&str> = entries.iter().map(|e| e.record.as_str()).collect();
    let carried = |cid: &str| -> Result<Vec<u8>, String> {
        let path = project.carried.join(file_name(cid));
        let bytes = std::fs::read(&path)
            .map_err(|_| format!("{} is not in the checkout", project.shown(&path)))?;
        let parsed: Cid = cid
            .parse()
            .map_err(|_| format!("{cid} is not an identifier"))?;
        if parsed.verifies(&bytes) {
            Ok(bytes)
        } else {
            Err(format!(
                "{} does not hash to its name",
                project.shown(&path)
            ))
        }
    };
    let object = |cid: &str| -> Result<Object, String> {
        let bytes = carried(cid)?;
        let parsed: Cid = cid
            .parse()
            .map_err(|_| format!("{cid} is not an identifier"))?;
        Object::parse(&bytes)
            .and_then(|u| u.verify(&parsed))
            .map(publet_core::Verified::into_inner)
            .map_err(|e| format!("{cid}: {e}"))
    };

    for entry in &entries {
        let record = &entry.record;
        let mut fail = |what: String| problems.push(format!("{record}: {what}"));
        if earlier.contains(record) {
            fail("listed twice".to_owned());
            continue;
        }
        // Each carried file is there and hashes to its name.
        for f in entry.files.iter().filter(|f| f.role.carried()) {
            if let Err(e) = carried(&f.cid) {
                fail(e);
            }
        }
        // The files end with the published annotation, and name the record.
        match entry.files.last() {
            Some(File {
                cid,
                role: Role::Published,
                ..
            }) if *cid == entry.published => {}
            _ => fail("its files must end with its published annotation".to_owned()),
        }
        let record_file = entry
            .files
            .iter()
            .find(|f| matches!(f.role, Role::Record | Role::Content));
        if record_file.map(|f| &f.cid) != Some(record) {
            fail("its files must name it, as its record or its content".to_owned());
        }

        // The published annotation: of this record, by a listed publisher,
        // and signed by that publisher's key.
        match object(&entry.published) {
            Err(e) => fail(e),
            Ok(p) => {
                let body = p.body();
                if p.kind() != "claim.annotation"
                    || body.get("kind").and_then(Value::as_text) != Some(KIND)
                    || body.get("target").and_then(Value::as_text) != Some(record.as_str())
                {
                    fail(format!(
                        "{} is not a `{KIND}` annotation of it",
                        entry.published
                    ));
                }
                let author = p.author().to_string();
                if !project.publishers.contains(&author) {
                    fail(format!(
                        "{} is signed by {author}, who is not a listed publisher",
                        entry.published
                    ));
                } else if let Err(e) = signed(entry, &entry.published, &author, &object, &carried) {
                    fail(e);
                }
            }
        }

        // The record's own signature, where it is an object.
        if let Some(File {
            role: Role::Record, ..
        }) = record_file
        {
            match object(record) {
                Err(e) => fail(e),
                Ok(r) => {
                    let author = r.author().to_string();
                    if let Err(e) = signed(entry, record, &author, &object, &carried) {
                        fail(e);
                    }
                    // The link rule, against the list.
                    for link in links(&r) {
                        if earlier.contains(&link.cid) {
                            continue;
                        }
                        if all.contains(link.cid.as_str()) {
                            fail(format!(
                                "links to {}, which the list publishes after it",
                                link.cid
                            ));
                            continue;
                        }
                        let id = link.cid.parse::<Cid>().ok().map(|c| storage_id(&c));
                        let addresses = match (id, &link.name) {
                            (Some(id), Some(name)) => {
                                std::iter::once(project.public_tenant.as_str())
                                    .chain(project.elsewhere.iter().map(|e| e.url.as_str()))
                                    .map(|t| format!("{t}/f/{id}/{name}"))
                                    .collect()
                            }
                            _ => Vec::new(),
                        };
                        lookups.push(Lookup {
                            cid: link.cid,
                            needed_by: record.clone(),
                            addresses,
                        });
                    }
                }
            }
        }
        earlier.insert(record.clone());
    }

    let ok = problems.is_empty();
    if json {
        let doc = serde_json::json!({
            "schema": VERIFY_SCHEMA,
            "ok": ok,
            "public_tenant": project.public_tenant,
            "published": entries.iter().map(|e| serde_json::json!({
                "record": e.record,
                "published": e.published,
                "files": e.files.iter().map(|f| serde_json::json!({
                    "cid": f.cid,
                    "role": f.role.name(),
                    "name": f.name,
                    "id": f.cid.parse::<Cid>().map(|c| storage_id(&c)).unwrap_or_default(),
                    "carried": f.role.carried().then(|| project.shown(&project.carried.join(&f.name))),
                })).collect::<Vec<_>>(),
            })).collect::<Vec<_>>(),
            "lookups": lookups.iter().map(|l| serde_json::json!({
                "cid": l.cid, "needed_by": l.needed_by, "addresses": l.addresses,
            })).collect::<Vec<_>>(),
            "problems": problems,
        });
        println!("{doc}");
    } else {
        for p in &problems {
            println!("problem  {p}");
        }
        for l in &lookups {
            println!(
                "look up  {}  (linked by {}): not on the list",
                l.cid, l.needed_by
            );
        }
        println!(
            "{} record(s) listed; {} problem(s); {} link(s) to look up in a public tenant",
            entries.len(),
            problems.len(),
            lookups.len()
        );
    }
    Ok(u8::from(!ok))
}

/// Whether `cid`'s files include a signature by `author`, for the purpose
/// its author signs it for, that verifies with `author`'s key object, also
/// among its files.
fn signed(
    entry: &Entry,
    cid: &str,
    author: &str,
    object: &dyn Fn(&str) -> Result<Object, String>,
    carried: &dyn Fn(&str) -> Result<Vec<u8>, String>,
) -> Result<(), String> {
    if !entry
        .files
        .iter()
        .any(|f| f.role == Role::Key && f.cid == author)
    {
        return Err(format!(
            "its files lack {author}, the key object that signs {cid}"
        ));
    }
    let key = object(author)?;
    if publet_graph::key_of(&key).is_none() {
        return Err(format!("{author} is not a key object"));
    }
    let target = carried(cid)?;
    for f in entry.files.iter().filter(|f| f.role == Role::Signature) {
        let Ok(sig) = object(&f.cid) else { continue };
        let body = sig.body();
        if sig.kind() != "sig"
            || sig.author().to_string() != author
            || body.get("target").and_then(Value::as_text) != Some(cid)
        {
            continue;
        }
        if publet_graph::signature_verifies(&key, &sig, AUTHORED, &target) {
            return Ok(());
        }
    }
    Err(format!(
        "no signature among its files by {author} verifies {cid}"
    ))
}
