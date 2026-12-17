//! Isotropic linear-elastic material state.
//!
//! Proteus owns the `(E, nu) <-> (lambda, mu) <-> (c_p, c_s)` conversion
//! contract and the named isotropic-solid catalog. Each elastic role is its
//! own newtype, so a Lamé parameter, a modulus, a Poisson ratio, and a wave
//! speed are not interchangeable. Consumers hold elastic *state* through
//! [`IsotropicModuli`] and keep their own kinematics, balance operators, and
//! discretization.

mod catalog;
mod error;
mod expansion;
mod moduli;
mod overflow_boundary;
mod range;
mod role;

pub use catalog::{IsotropicSolid, NamedIsotropicSolid};
pub use error::{ElasticConstraint, ElasticQuantity, InvalidElasticModuli};
pub use expansion::LinearExpansionCoefficient;
pub use moduli::IsotropicModuli;
pub use role::{
    BulkModulus, CompressionalWaveSpeed, LameLambda, PWaveModulus, PoissonsRatio, ShearModulus,
    ShearWaveSpeed, YoungsModulus,
};
