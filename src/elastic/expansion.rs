//! Linear thermal-expansion coefficient, distinct from a response coefficient.

use aequitas::systems::si::quantities::ReciprocalTemperature;
use eunomia::{NumericElement, RealField};

use super::role::{admit_finite, elastic_role};
use super::{ElasticConstraint, ElasticQuantity, InvalidElasticModuli};
use crate::constitutive::{InvalidTemperatureCoefficient, LinearResponse};

elastic_role! {
    /// Linear thermal-expansion coefficient `alpha`, in reciprocal kelvin.
    ///
    /// This is the material constant in `epsilon = alpha * Delta T`, not the
    /// coefficient of a temperature response. Passing it unchanged into
    /// [`LinearResponse::new`](crate::LinearResponse::new) is a type error:
    /// an isotropic solid's density changes as `rho(T) ≈ rho_0 (1 - 3 alpha Delta T)`.
    ///
    /// ```compile_fail,E0308
    /// use proteus::{LinearResponse, NamedIsotropicSolid};
    ///
    /// fn misuse() {
    ///     let alpha = NamedIsotropicSolid::CarbonSteel.thermal_expansion::<f64>();
    ///     let _response = LinearResponse::new(alpha);
    /// }
    /// ```
    LinearExpansionCoefficient,
    ReciprocalTemperature<T>,
    LinearExpansion,
    Finite,
    admit_finite
}

impl<T: RealField> LinearExpansionCoefficient<T> {
    /// Isotropic first-order density response `beta = -3 alpha`.
    ///
    /// The factor three counts the principal axes of isotropic strain, so the
    /// volumetric strain is `3 alpha Delta T` and the density factor is its
    /// negative. It is the continuum identity, not a unit conversion.
    ///
    /// # Errors
    ///
    /// Returns [`InvalidTemperatureCoefficient`] when `-3 alpha` is not finite.
    #[inline]
    pub fn density_response(&self) -> Result<LinearResponse<T>, InvalidTemperatureCoefficient<T>> {
        let alpha = *self.as_base();
        let one = <T as NumericElement>::ONE;
        let three = one + one + one;
        LinearResponse::new(ReciprocalTemperature::from_base(-(three * alpha)))
    }
}

const _: [(); core::mem::size_of::<LinearExpansionCoefficient<f64>>()] =
    [(); core::mem::size_of::<ReciprocalTemperature<f64>>()];
