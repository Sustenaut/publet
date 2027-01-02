//! The trust policy object (Section 11.1).
//!
//! A viewpoint is fully specified by a signed, content-addressed policy, so
//! that any evaluation can be reproduced by anyone holding the policy, the
//! snapshot, and the specification.

use publet_core::{Cid, Object, cbor::Value};
use thiserror::Error;

use crate::Fixed6;

/// Upper bound on iterations, from Section 11.2.
pub const MAX_ITERATIONS: u32 = 200;

/// Why a policy could not be read.
#[derive(Debug, Error, PartialEq, Eq, Clone)]
#[non_exhaustive]
pub enum PolicyError {
    /// A required field was absent.
    #[error("policy is missing `{field}`")]
    MissingField {
        /// The absent field.
        field: &'static str,
    },
    /// A field had the wrong type.
    #[error("policy field `{field}` must be {expected}")]
    BadField {
        /// The offending field.
        field: &'static str,
        /// What is required.
        expected: &'static str,
    },
    /// No trust roots were declared.
    #[error(
        "a policy must declare at least one root; a viewpoint with no anchors assigns zero weight to everything"
    )]
    NoRoots,
    /// Iterations exceeded the protocol ceiling.
    #[error(
        "iterations {found} exceeds the limit of {MAX_ITERATIONS}; unbounded iteration is a denial-of-service vector"
    )]
    TooManyIterations {
        /// The value declared.
        found: u32,
    },
}

/// One trust root and the weight the viewpoint seeds it with.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Root {
    /// The key trusted a priori.
    pub key: Cid,
    /// Relative seed weight.
    pub weight: Fixed6,
}

/// A fully specified viewpoint.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Policy {
    /// Keys trusted a priori, and their seed weights.
    pub roots: Vec<Root>,
    /// Damping, scaled by 10^6.
    pub damping: Fixed6,
    /// Exactly how many iterations to run. Never a convergence criterion.
    pub iterations: u32,
    /// Base systemic threshold.
    pub tau: Fixed6,
    /// Ceiling on the divergence factor.
    pub delta_max: Fixed6,
    /// Minimum independent consistent reproductions for `accepted`.
    pub replication_floor: u32,
    /// Minimum trust-path distance for two reproductions to be independent.
    pub independence_distance: u32,
    /// Half-life for edge decay, in days. `None` disables decay.
    pub decay_half_life_days: Option<u64>,
    /// Whether equivalence classes are computed from trusted edges.
    pub use_equivalence: bool,
}

impl Policy {
    /// Read a policy from a verified object.
    ///
    /// `damping`, `tau` and `delta_max` are whole numbers already scaled by
    /// 10^6, and a root's `weight` is a whole number. A `replication_floor`
    /// or `independence_distance` above `u32::MAX` is read as `u32::MAX`.
    /// `decay_half_life_days` is optional, and leaves decay off unless it
    /// is a whole number. Equivalence classes are used unless `equivalence`
    /// is `"none"`.
    ///
    /// # Errors
    ///
    /// Returns the first of these that applies, checked in this order:
    ///
    /// - [`PolicyError::MissingField`] or [`PolicyError::BadField`] if
    ///   `roots` is absent or not an array, or if an entry of it has no
    ///   `key` that parses as a [`Cid`] or no whole-number `weight`.
    /// - [`PolicyError::NoRoots`] if `roots` is empty or every weight in it
    ///   is zero.
    /// - [`PolicyError::MissingField`] or [`PolicyError::BadField`] if
    ///   `iterations` is absent or not a whole number.
    /// - [`PolicyError::TooManyIterations`] if `iterations` is above
    ///   [`MAX_ITERATIONS`]. Above `u32::MAX`, `found` is `u32::MAX`.
    /// - [`PolicyError::MissingField`] or [`PolicyError::BadField`] if
    ///   `damping`, `tau`, `delta_max`, `replication_floor` or
    ///   `independence_distance` is absent or not a whole number, in that
    ///   order.
    ///
    /// # Examples
    ///
    /// ```
    /// use publet_core::{Cid, HashAlg, Object, cbor::Value};
    /// use publet_eval::{Fixed6, MAX_ITERATIONS, Policy, PolicyError};
    ///
    /// let author = Cid::of(b"the viewpoint's key", HashAlg::DEFAULT);
    /// let root = Cid::of(b"a trusted key", HashAlg::DEFAULT);
    /// // A verified policy object with one root, running `iterations` rounds.
    /// let policy_object = |iterations: u64| -> Result<Object, Box<dyn std::error::Error>> {
    ///     let bytes = Object::builder("policy", &author.to_string())
    ///         .created("2026-10-05T00:00:00Z")
    ///         .field("roots", Value::Array(vec![Value::Map([
    ///             ("key".to_owned(), Value::Text(root.to_string())),
    ///             ("weight".to_owned(), Value::Uint(1)),
    ///         ].into())]))
    ///         .field("damping", Value::Uint(850_000))
    ///         .field("iterations", Value::Uint(iterations))
    ///         .field("tau", Value::Uint(660_000))
    ///         .field("delta_max", Value::Uint(290_000))
    ///         .field("replication_floor", Value::Uint(2))
    ///         .field("independence_distance", Value::Uint(2))
    ///         .build()?;
    ///     let cid = Cid::of(&bytes, HashAlg::DEFAULT);
    ///     Ok(Object::parse(&bytes)?.verify(&cid)?.into_inner())
    /// };
    ///
    /// let policy = Policy::from_object(&policy_object(20)?)?;
    /// assert_eq!(policy.roots[0].key, root);
    /// assert_eq!(policy.damping, Fixed6::from_scaled(850_000));
    /// // Optional fields left out: no decay, and equivalence classes used.
    /// assert_eq!(policy.decay_half_life_days, None);
    /// assert!(policy.use_equivalence);
    ///
    /// // Unbounded iteration is refused.
    /// assert_eq!(
    ///     Policy::from_object(&policy_object(u64::from(MAX_ITERATIONS) + 1)?),
    ///     Err(PolicyError::TooManyIterations { found: MAX_ITERATIONS + 1 }),
    /// );
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    pub fn from_object(object: &Object) -> Result<Self, PolicyError> {
        let body = object.body();

        let roots = match body.get("roots") {
            Some(Value::Array(items)) => items
                .iter()
                .map(|item| {
                    let key = item
                        .get("key")
                        .and_then(Value::as_text)
                        .and_then(|t| t.parse::<Cid>().ok())
                        .ok_or(PolicyError::BadField {
                            field: "roots.key",
                            expected: "a CID string",
                        })?;
                    let weight = item.get("weight").and_then(Value::as_uint).ok_or(
                        PolicyError::BadField {
                            field: "roots.weight",
                            expected: "a non-negative integer",
                        },
                    )?;
                    Ok(Root {
                        key,
                        weight: Fixed6::from_scaled(i128::from(weight) * crate::SCALE),
                    })
                })
                .collect::<Result<Vec<_>, PolicyError>>()?,
            Some(_) => {
                return Err(PolicyError::BadField {
                    field: "roots",
                    expected: "an array",
                });
            }
            None => return Err(PolicyError::MissingField { field: "roots" }),
        };
        if roots.is_empty() || roots.iter().all(|r| r.weight.is_zero()) {
            return Err(PolicyError::NoRoots);
        }

        let iterations = u32::try_from(uint(body.get("iterations"), "iterations")?)
            .map_err(|_| PolicyError::TooManyIterations { found: u32::MAX })?;
        if iterations > MAX_ITERATIONS {
            return Err(PolicyError::TooManyIterations { found: iterations });
        }

        Ok(Self {
            roots,
            damping: scaled(body.get("damping"), "damping")?,
            iterations,
            tau: scaled(body.get("tau"), "tau")?,
            delta_max: scaled(body.get("delta_max"), "delta_max")?,
            replication_floor: u32::try_from(uint(
                body.get("replication_floor"),
                "replication_floor",
            )?)
            .unwrap_or(u32::MAX),
            independence_distance: u32::try_from(uint(
                body.get("independence_distance"),
                "independence_distance",
            )?)
            .unwrap_or(u32::MAX),
            decay_half_life_days: match body.get("decay_half_life_days") {
                Some(Value::Uint(n)) => Some(*n),
                _ => None,
            },
            use_equivalence: !matches!(
                body.get("equivalence").and_then(Value::as_text),
                Some("none")
            ),
        })
    }
}

fn uint(value: Option<&Value>, field: &'static str) -> Result<u64, PolicyError> {
    match value {
        Some(Value::Uint(n)) => Ok(*n),
        Some(_) => Err(PolicyError::BadField {
            field,
            expected: "a non-negative integer",
        }),
        None => Err(PolicyError::MissingField { field }),
    }
}

/// Read a field already expressed in units of 10^-6.
fn scaled(value: Option<&Value>, field: &'static str) -> Result<Fixed6, PolicyError> {
    Ok(Fixed6::from_scaled(i128::from(uint(value, field)?)))
}
