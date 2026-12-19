//! Role newtypes over Aequitas quantities.
//!
//! A single [`ElasticModulus`](aequitas::systems::si::quantities::ElasticModulus)
//! separates a modulus from pressure and stress. It does not separate one
//! modulus from another, or Poisson's ratio from any other dimensionless
//! value, or one wave speed from the other. These newtypes are that role
//! boundary. Each is `repr(transparent)` over the quantity it names, so the
//! stored scalar is the canonical SI value with no extra conversion.

use aequitas::systems::si::quantities::{
    AbsolutePressure, Dimensionless, ElasticModulus, Pressure, PressureDifference, Velocity,
};
use eunomia::{NumericElement, RealField, UnitScalar};

use super::{ElasticConstraint, ElasticQuantity, InvalidElasticModuli};

// `ElasticModulus` carries pressure units with its own semantic marker.
// Typed pressure kinds from `aequitas#230` (`PressureDifference` /
// `GaugePressure` and `AbsolutePressure`) route through the dedicated bridges
// below; `from_pressure` stays for untagged `Pressure` compatibility. Each
// conversion replaces only the semantic marker and keeps the pascal scalar.
#[inline]
fn pressure_as_modulus<T: RealField + UnitScalar>(pressure: Pressure<T>) -> ElasticModulus<T> {
    ElasticModulus::from_pressure(pressure)
}

#[inline]
pub(crate) fn admit_finite<T: RealField>(value: &T) -> bool {
    value.is_finite()
}

#[inline]
fn admit_finite_positive<T: RealField>(value: &T) -> bool {
    value.is_finite() && *value > <T as NumericElement>::ZERO
}

#[inline]
fn admit_poisson<T: RealField>(value: &T) -> bool {
    // `aequitas::systems::si::quantities::VolumeFraction` (aequitas#232) is
    // bounded to the closed unit interval `[0, 1]`, which excludes auxetic
    // solids (`nu < 0`) and admits the incompressible endpoint `nu = 1/2`.
    // Isotropic Poisson's ratio spans the open interval `(-1, 1/2)`, so
    // `PoissonsRatio` stays a proteus-validated wrapper over `Dimensionless`.
    let one = <T as NumericElement>::ONE;
    let two = one + one;
    value.is_finite() && *value > -one && *value < one / two
}

macro_rules! elastic_role {
    (
        $(#[$meta:meta])*
        $name:ident,
        $inner:ty,
        $quantity:ident,
        $constraint:ident,
        $admit:ident
    ) => {
        $(#[$meta])*
        #[derive(Clone, Copy, Debug, PartialEq, PartialOrd)]
        #[repr(transparent)]
        pub struct $name<T>($inner);

        impl<T: RealField> $name<T> {
            /// Validate a quantity and wrap it in this role.
            ///
            /// # Errors
            ///
            /// Returns [`InvalidElasticModuli`] when the canonical-SI scalar
            /// violates this role's constraint.
            #[inline]
            pub fn new(value: $inner) -> Result<Self, InvalidElasticModuli<T>> {
                let scalar = value.into_base();
                if $admit(&scalar) {
                    Ok(Self(<$inner>::from_base(scalar)))
                } else {
                    Err(InvalidElasticModuli::new(
                        ElasticQuantity::$quantity,
                        scalar,
                        ElasticConstraint::$constraint,
                    ))
                }
            }

            /// Wrap a scalar the isotropic identities already admitted.
            ///
            /// Derived accessors use this for results the identity can round
            /// to a non-finite value. [`new`](Self::new) still rejects that
            /// value when it is offered again as an input.
            #[inline]
            #[must_use]
            pub(crate) const fn from_admitted(value: $inner) -> Self {
                Self(value)
            }
        }

        impl<T> $name<T> {
            /// Borrow the Aequitas quantity without conversion.
            #[inline]
            #[must_use]
            pub const fn quantity(&self) -> &$inner {
                &self.0
            }

            /// Move out the Aequitas quantity.
            #[inline]
            #[must_use]
            pub fn into_quantity(self) -> $inner {
                self.0
            }

            /// Borrow the canonical-SI scalar.
            #[inline]
            #[must_use]
            pub const fn as_base(&self) -> &T {
                self.0.as_base()
            }

            /// Move out the canonical-SI scalar.
            #[inline]
            #[must_use]
            pub fn into_base(self) -> T {
                self.0.into_base()
            }
        }
    };
}

macro_rules! pressure_bridge {
    ($($name:ident),+ $(,)?) => {$(
        impl<T: RealField + UnitScalar> $name<T> {
            /// Reinterpret an untagged pressure's pascal scalar as this modulus.
            ///
            /// Prefer [`Self::from_pressure_difference`] or
            /// [`Self::from_absolute_pressure`] when the caller already tracks
            /// gauge/difference versus absolute pressure.
            ///
            /// # Errors
            ///
            /// Returns [`InvalidElasticModuli`] when the pascal scalar violates
            /// this role's constraint.
            #[inline]
            pub fn from_pressure(pressure: Pressure<T>) -> Result<Self, InvalidElasticModuli<T>> {
                Self::new(pressure_as_modulus(pressure))
            }

            /// Reinterpret a gauge or differential pressure's pascal scalar as
            /// this modulus.
            ///
            /// Because [`GaugePressure`](aequitas::systems::si::quantities::GaugePressure)
            /// is a type alias for [`PressureDifference`], this bridge accepts
            /// both names. Only the semantic marker changes; the pascal scalar
            /// is preserved.
            ///
            /// # Errors
            ///
            /// Returns [`InvalidElasticModuli`] when the pascal scalar violates
            /// this role's constraint.
            #[inline]
            pub fn from_pressure_difference(
                pressure: PressureDifference<T>,
            ) -> Result<Self, InvalidElasticModuli<T>> {
                Self::from_pressure(pressure.pressure())
            }

            /// Reinterpret an absolute pressure's pascal scalar as this modulus.
            ///
            /// Only the semantic marker changes; the pascal scalar is preserved.
            ///
            /// # Errors
            ///
            /// Returns [`InvalidElasticModuli`] when the pascal scalar violates
            /// this role's constraint.
            #[inline]
            pub fn from_absolute_pressure(
                pressure: AbsolutePressure<T>,
            ) -> Result<Self, InvalidElasticModuli<T>> {
                Self::from_pressure(pressure.pressure())
            }

            /// This modulus as an untagged pressure, pascal for pascal.
            #[inline]
            #[must_use]
            pub fn pressure(self) -> Pressure<T> {
                self.into_quantity().pressure()
            }
        }
    )+};
}

elastic_role! {
    /// Lamé's first parameter `lambda`.
    ///
    /// The value is finite and may be negative. Auxetic solids have
    /// `lambda < 0`. Positive definiteness is a property of the `(lambda, mu)`
    /// pair and is checked by [`IsotropicModuli::from_lame`](crate::IsotropicModuli::from_lame).
    LameLambda,
    ElasticModulus<T>,
    LameLambda,
    Finite,
    admit_finite
}

elastic_role! {
    /// Shear modulus `mu`, Lamé's second parameter.
    ///
    /// The value is finite and strictly positive.
    ShearModulus,
    ElasticModulus<T>,
    ShearModulus,
    FinitePositive,
    admit_finite_positive
}

elastic_role! {
    /// Young's modulus `E`.
    ///
    /// The value is finite and strictly positive.
    YoungsModulus,
    ElasticModulus<T>,
    YoungsModulus,
    FinitePositive,
    admit_finite_positive
}

elastic_role! {
    /// Bulk modulus `K`.
    ///
    /// The value is finite and strictly positive.
    BulkModulus,
    ElasticModulus<T>,
    BulkModulus,
    FinitePositive,
    admit_finite_positive
}

elastic_role! {
    /// P-wave (longitudinal) modulus `M = lambda + 2 mu`.
    ///
    /// The value is finite and strictly positive.
    PWaveModulus,
    ElasticModulus<T>,
    PWaveModulus,
    FinitePositive,
    admit_finite_positive
}

elastic_role! {
    /// Poisson's ratio `nu`.
    ///
    /// Construction admits the open interval `(-1, 1/2)`. A bare
    /// [`Dimensionless`](aequitas::systems::si::quantities::Dimensionless)
    /// is not a Poisson ratio.
    ///
    /// ```compile_fail,E0308
    /// use aequitas::systems::si::quantities::Dimensionless;
    /// use proteus::PoissonsRatio;
    ///
    /// fn require_poisson(_: PoissonsRatio<f64>) {}
    ///
    /// fn pass_dimensionless(value: Dimensionless<f64>) {
    ///     require_poisson(value);
    /// }
    /// ```
    PoissonsRatio,
    Dimensionless<T>,
    PoissonsRatio,
    PoissonRatioRange,
    admit_poisson
}

elastic_role! {
    /// Compressional (P) wave speed `c_p`.
    ///
    /// The value is finite and strictly positive.
    CompressionalWaveSpeed,
    Velocity<T>,
    CompressionalWaveSpeed,
    FinitePositive,
    admit_finite_positive
}

elastic_role! {
    /// Shear (S) wave speed `c_s`.
    ///
    /// The value is finite and strictly positive.
    ShearWaveSpeed,
    Velocity<T>,
    ShearWaveSpeed,
    FinitePositive,
    admit_finite_positive
}

pressure_bridge!(
    LameLambda,
    ShearModulus,
    YoungsModulus,
    BulkModulus,
    PWaveModulus
);

const _: [(); core::mem::size_of::<LameLambda<f64>>()] =
    [(); core::mem::size_of::<ElasticModulus<f64>>()];
const _: [(); core::mem::align_of::<LameLambda<f64>>()] =
    [(); core::mem::align_of::<ElasticModulus<f64>>()];
const _: [(); core::mem::size_of::<PoissonsRatio<f64>>()] =
    [(); core::mem::size_of::<Dimensionless<f64>>()];
const _: [(); core::mem::size_of::<CompressionalWaveSpeed<f64>>()] =
    [(); core::mem::size_of::<Velocity<f64>>()];
const _: [(); core::mem::size_of::<ShearModulus<f32>>()] =
    [(); core::mem::size_of::<ElasticModulus<f32>>()];

pub(crate) use elastic_role;
