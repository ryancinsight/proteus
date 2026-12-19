use aequitas::systems::si::quantities::{
    Dimensionless, ElasticModulus, MassDensity as DensityQuantity, Velocity,
};
use eunomia::{NumericElement, RealField};

use super::{
    BulkModulus, CompressionalWaveSpeed, ElasticConstraint, ElasticQuantity, InvalidElasticModuli,
    LameLambda, PWaveModulus, PoissonsRatio, ShearModulus, ShearWaveSpeed, YoungsModulus, range,
};

/// Validated isotropic linear-elastic moduli.
///
/// The canonical state is the Lame pair `(lambda, mu)`; every other isotropic
/// description is derived from it, so the type carries one representation and
/// no redundant fields that could disagree.
///
/// # Validity domain
///
/// Construction admits exactly the positive-definite isotropic states:
///
/// ```text
/// mu > 0    and    K = lambda + 2mu/3 > 0
/// ```
///
/// This is equivalent to `E > 0` with `nu` in the open interval `(-1, 1/2)`,
/// and to `c_s > 0` with `c_p^2 > (4/3) c_s^2`. Auxetic solids (`nu < 0`,
/// hence `lambda < 0`) lie inside the domain: negative `lambda` is physical,
/// and rejecting it would exclude real materials.
///
/// Because `lambda > -2mu/3` on this domain, `lambda + mu > mu/3 > 0`, so the
/// derived [`youngs_modulus`](Self::youngs_modulus) and
/// [`poissons_ratio`](Self::poissons_ratio) divisions are total and every
/// derived accessor is infallible.
///
/// # Examples
///
/// ```
/// use aequitas::systems::si::quantities::{Dimensionless, ElasticModulus};
/// use aequitas::systems::si::units::Pascal;
/// use aequitas::unit::{Prefixed, prefixes::Giga};
/// use proteus::{IsotropicModuli, PoissonsRatio, YoungsModulus};
///
/// let steel = IsotropicModuli::from_young_poisson(
///     YoungsModulus::new(ElasticModulus::from_unit::<Prefixed<Giga, Pascal>>(200.0_f64))?,
///     PoissonsRatio::new(Dimensionless::from_base(0.3))?,
/// )?;
///
/// // mu = E / (2 (1 + nu))
/// let expected = 200e9 / (2.0 * 1.3);
/// assert!((*steel.shear_modulus().as_base() - expected).abs() <= expected * 1e-12);
/// # Ok::<(), proteus::InvalidElasticModuli<f64>>(())
/// ```
///
/// Swapping the two Lamé arguments is a type error, as is passing a bulk
/// modulus where a shear modulus is required.
///
/// ```compile_fail,E0308
/// use proteus::{IsotropicModuli, LameLambda, ShearModulus};
///
/// fn admit(lambda: LameLambda<f64>, mu: ShearModulus<f64>) {
///     let _ = IsotropicModuli::from_lame(mu, lambda);
/// }
/// ```
///
/// ```compile_fail,E0308
/// use proteus::{BulkModulus, ShearModulus};
///
/// fn require_shear(_: ShearModulus<f64>) {}
///
/// fn pass_bulk(bulk: BulkModulus<f64>) {
///     require_shear(bulk);
/// }
/// ```
///
/// ```compile_fail,E0308
/// use aequitas::systems::si::quantities::MassDensity;
/// use proteus::{CompressionalWaveSpeed, IsotropicModuli, ShearWaveSpeed};
///
/// fn admit(compressional: CompressionalWaveSpeed<f64>, shear: ShearWaveSpeed<f64>) {
///     let density = MassDensity::from_base(1.0_f64);
///     let _ = IsotropicModuli::from_wave_speeds(shear, compressional, density);
/// }
/// ```
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct IsotropicModuli<T> {
    lame_lambda: LameLambda<T>,
    shear_modulus: ShearModulus<T>,
}

const _: [(); core::mem::size_of::<IsotropicModuli<f64>>()] = [(); 2 * core::mem::size_of::<f64>()];

impl<T: RealField> IsotropicModuli<T> {
    #[inline]
    fn two() -> T {
        <T as NumericElement>::ONE + <T as NumericElement>::ONE
    }

    /// Construct from the Lame parameters `(lambda, mu)`.
    ///
    /// # Errors
    ///
    /// Returns [`InvalidElasticModuli`] when `lambda` is non-finite, when `mu`
    /// is not finite and positive, or when the bulk modulus
    /// `K = lambda + 2mu/3` is not positive.
    pub fn from_lame(
        lame_lambda: LameLambda<T>,
        shear_modulus: ShearModulus<T>,
    ) -> Result<Self, InvalidElasticModuli<T>> {
        let lambda = lame_lambda.into_base();
        let mu = shear_modulus.into_base();
        let zero = <T as NumericElement>::ZERO;

        if !lambda.is_finite() {
            return Err(InvalidElasticModuli::new(
                ElasticQuantity::LameLambda,
                lambda,
                ElasticConstraint::Finite,
            ));
        }
        if !mu.is_finite() || mu <= zero {
            return Err(InvalidElasticModuli::new(
                ElasticQuantity::ShearModulus,
                mu,
                ElasticConstraint::FinitePositive,
            ));
        }

        // For negative lambda, test the exact-sign linear combination rather
        // than a rounded quotient or an overflowing intermediate 2mu.
        if lambda < zero && range::bulk_numerator(lambda, mu).0 <= zero {
            return Err(InvalidElasticModuli::new(
                ElasticQuantity::LameLambda,
                lambda,
                ElasticConstraint::PositiveDefinite,
            ));
        }

        Ok(Self {
            lame_lambda: LameLambda::from_admitted(ElasticModulus::from_base(lambda)),
            shear_modulus: ShearModulus::from_admitted(ElasticModulus::from_base(mu)),
        })
    }

    /// Construct from the engineering pair `(E, nu)`.
    ///
    /// # Theorem
    ///
    /// `mu = E / (2(1 + nu))` and `lambda = E nu / ((1 + nu)(1 - 2nu))`. For
    /// `E > 0` and `nu` in `(-1, 1/2)` both denominators are positive, so
    /// `mu > 0`, and `K = E / (3(1 - 2nu)) > 0`. Whenever the rounded
    /// `(lambda, mu)` pair remains finite with `mu > 0`, any rounding loss
    /// across `3 lambda + 2 mu = 0` near `nu = -1` is repaired by stepping
    /// `lambda` upward by the fewest ULPs required to preserve positive
    /// definiteness.
    ///
    /// # Conditioning
    ///
    /// Because the canonical state is stored as `(lambda, mu)`, derived values
    /// that cancel `3 lambda + 2 mu` (notably [`youngs_modulus`](Self::youngs_modulus)
    /// and [`bulk_modulus`](Self::bulk_modulus)) lose precision as `nu -> -1`
    /// with condition number proportional to `1 / (1 + nu)`.
    ///
    /// # Errors
    ///
    /// Returns [`InvalidElasticModuli`] when `E` is not finite and positive,
    /// when `nu` lies outside `(-1, 1/2)`, or when deriving `mu` or `lambda`
    /// overflows or underflows native range (attributed to
    /// [`ElasticQuantity::YoungsModulus`] or [`ElasticQuantity::PoissonsRatio`],
    /// never a derived Lamé role).
    pub fn from_young_poisson(
        youngs_modulus: YoungsModulus<T>,
        poissons_ratio: PoissonsRatio<T>,
    ) -> Result<Self, InvalidElasticModuli<T>> {
        let young = youngs_modulus.into_base();
        let nu = poissons_ratio.into_base();
        let one = <T as NumericElement>::ONE;
        let zero = <T as NumericElement>::ZERO;
        let two = Self::two();

        if !young.is_finite() || young <= zero {
            return Err(InvalidElasticModuli::new(
                ElasticQuantity::YoungsModulus,
                young,
                ElasticConstraint::FinitePositive,
            ));
        }
        if !nu.is_finite() || nu <= -one || nu >= one / two {
            return Err(InvalidElasticModuli::new(
                ElasticQuantity::PoissonsRatio,
                nu,
                ElasticConstraint::PoissonRatioRange,
            ));
        }

        let mu = young / (two * (one + nu));
        if !mu.is_finite() || mu <= zero {
            return if mu <= zero || young > T::max_value() / two {
                Err(InvalidElasticModuli::new(
                    ElasticQuantity::YoungsModulus,
                    young,
                    ElasticConstraint::FinitePositive,
                ))
            } else {
                Err(InvalidElasticModuli::new(
                    ElasticQuantity::PoissonsRatio,
                    nu,
                    ElasticConstraint::PoissonRatioRange,
                ))
            };
        }
        let lambda = young * nu / ((one + nu) * (one - two * nu));
        if !lambda.is_finite() {
            return if young > T::max_value() / (two * two) {
                Err(InvalidElasticModuli::new(
                    ElasticQuantity::YoungsModulus,
                    young,
                    ElasticConstraint::FinitePositive,
                ))
            } else {
                Err(InvalidElasticModuli::new(
                    ElasticQuantity::PoissonsRatio,
                    nu,
                    ElasticConstraint::PoissonRatioRange,
                ))
            };
        }

        let lambda = range::nudge_positive_bulk(lambda, mu);
        Self::from_lame(
            LameLambda::from_admitted(ElasticModulus::from_base(lambda)),
            ShearModulus::from_admitted(ElasticModulus::from_base(mu)),
        )
    }

    /// Construct from isotropic wave speeds and density.
    ///
    /// # Theorem
    ///
    /// `mu = rho c_s^2` and `lambda = rho (c_p^2 - 2 c_s^2)` invert
    /// `c_s = sqrt(mu / rho)` and `c_p = sqrt((lambda + 2mu) / rho)`. The
    /// positive-definite condition `c_s > 0` and `c_p^2 > (4/3) c_s^2` is
    /// decided directly on `(c_p, c_s)` using the exact sign of
    /// `3 c_p^2 - 4 c_s^2` before rounding into `(lambda, mu)`. If the
    /// resulting finite pair rounds onto or below `3 lambda + 2 mu = 0`,
    /// `lambda` is stepped upward by the fewest ULPs needed to preserve the
    /// positive-definite invariant.
    ///
    /// # Errors
    ///
    /// Returns [`InvalidElasticModuli`] when density or either speed is not
    /// finite and positive, when `3 c_p^2 <= 4 c_s^2`, or when deriving `mu`
    /// or `lambda` overflows or underflows native range.
    pub fn from_wave_speeds(
        compressional_wave_speed: CompressionalWaveSpeed<T>,
        shear_wave_speed: ShearWaveSpeed<T>,
        density: DensityQuantity<T>,
    ) -> Result<Self, InvalidElasticModuli<T>> {
        let rho = Self::positive_density(density)?;
        let c_p = compressional_wave_speed.into_base();
        let c_s = shear_wave_speed.into_base();
        let zero = <T as NumericElement>::ZERO;

        if !c_p.is_finite() || c_p <= zero {
            return Err(InvalidElasticModuli::new(
                ElasticQuantity::CompressionalWaveSpeed,
                c_p,
                ElasticConstraint::FinitePositive,
            ));
        }
        if !c_s.is_finite() || c_s <= zero {
            return Err(InvalidElasticModuli::new(
                ElasticQuantity::ShearWaveSpeed,
                c_s,
                ElasticConstraint::FinitePositive,
            ));
        }
        if super::overflow_boundary::wave_speed_sign(c_p, c_s) != core::cmp::Ordering::Greater {
            return Err(InvalidElasticModuli::new(
                ElasticQuantity::CompressionalWaveSpeed,
                c_p,
                ElasticConstraint::PositiveDefinite,
            ));
        }

        let two = Self::two();
        let minimum = range::minimum_normal::<T>();
        let prod = rho * c_s;
        let mu = if prod.is_finite() && prod >= minimum {
            prod * c_s
        } else {
            range::scaled_wave_mu(rho, c_s)
        };
        if !mu.is_finite() || mu <= zero {
            return Err(InvalidElasticModuli::new(
                ElasticQuantity::ShearWaveSpeed,
                c_s,
                ElasticConstraint::FinitePositive,
            ));
        }
        let c_p_sq = c_p * c_p;
        let two_c_s_sq = two * c_s * c_s;
        let lambda = if c_p_sq.is_finite()
            && two_c_s_sq.is_finite()
            && c_p_sq >= minimum
            && two_c_s_sq >= minimum
        {
            rho * (c_p_sq - two_c_s_sq)
        } else {
            range::scaled_wave_lambda(c_p, c_s, rho)
        };
        if !lambda.is_finite() {
            return Err(InvalidElasticModuli::new(
                ElasticQuantity::CompressionalWaveSpeed,
                c_p,
                ElasticConstraint::Finite,
            ));
        }

        let lambda = range::nudge_positive_bulk(lambda, mu);
        Self::from_lame(
            LameLambda::from_admitted(ElasticModulus::from_base(lambda)),
            ShearModulus::from_admitted(ElasticModulus::from_base(mu)),
        )
    }

    /// Derive Young's modulus `E = mu (3 lambda + 2 mu) / (lambda + mu)`.
    ///
    /// The result is the identity's native rounding, including a non-finite
    /// value when the identity overflows. [`YoungsModulus::new`] rejects that
    /// value when it is offered again as an input.
    #[must_use]
    pub fn youngs_modulus(&self) -> YoungsModulus<T> {
        let lambda = *self.lame_lambda.as_base();
        let mu = *self.shear_modulus.as_base();
        YoungsModulus::from_admitted(ElasticModulus::from_base(range::young(lambda, mu)))
    }

    /// Derive Poisson's ratio `nu = lambda / (2 (lambda + mu))`.
    ///
    /// The result is the identity's native rounding. [`PoissonsRatio::new`]
    /// still requires the open interval `(-1, 1/2)` on input.
    #[must_use]
    pub fn poissons_ratio(&self) -> PoissonsRatio<T> {
        let lambda = *self.lame_lambda.as_base();
        let mu = *self.shear_modulus.as_base();
        PoissonsRatio::from_admitted(Dimensionless::from_base(range::poisson(lambda, mu)))
    }

    /// Derive the bulk modulus `K = lambda + 2 mu / 3`.
    ///
    /// The result is the identity's native rounding, including a non-finite
    /// value when the identity overflows. [`BulkModulus::new`] rejects that
    /// value when it is offered again as an input.
    #[must_use]
    pub fn bulk_modulus(&self) -> BulkModulus<T> {
        let lambda = *self.lame_lambda.as_base();
        let mu = *self.shear_modulus.as_base();
        BulkModulus::from_admitted(ElasticModulus::from_base(range::bulk(lambda, mu)))
    }

    /// Derive the P-wave (longitudinal) modulus `M = lambda + 2 mu`.
    ///
    /// The result follows the same overflow rounding as [`Self::bulk_modulus`].
    #[must_use]
    pub fn p_wave_modulus(&self) -> PWaveModulus<T> {
        let lambda = *self.lame_lambda.as_base();
        let mu = *self.shear_modulus.as_base();
        PWaveModulus::from_admitted(ElasticModulus::from_base(
            mu.scalar_fmadd(Self::two(), lambda),
        ))
    }

    /// Derive the compressional wave speed `c_p = sqrt((lambda + 2 mu) / rho)`.
    ///
    /// The radicand is positive on the validity domain because
    /// `lambda + 2mu = K + 4mu/3`.
    ///
    /// # Errors
    ///
    /// Returns [`InvalidElasticModuli`] when density is not finite and
    /// positive.
    pub fn compressional_wave_speed(
        &self,
        density: DensityQuantity<T>,
    ) -> Result<CompressionalWaveSpeed<T>, InvalidElasticModuli<T>> {
        let rho = Self::positive_density(density)?;
        Ok(CompressionalWaveSpeed::from_admitted(Velocity::from_base(
            (self.p_wave_modulus().into_base() / rho).sqrt(),
        )))
    }

    /// Derive the shear wave speed `c_s = sqrt(mu / rho)`.
    ///
    /// # Errors
    ///
    /// Returns [`InvalidElasticModuli`] when density is not finite and
    /// positive.
    pub fn shear_wave_speed(
        &self,
        density: DensityQuantity<T>,
    ) -> Result<ShearWaveSpeed<T>, InvalidElasticModuli<T>> {
        let rho = Self::positive_density(density)?;
        Ok(ShearWaveSpeed::from_admitted(Velocity::from_base(
            (*self.shear_modulus.as_base() / rho).sqrt(),
        )))
    }

    #[inline]
    fn positive_density(density: DensityQuantity<T>) -> Result<T, InvalidElasticModuli<T>> {
        let rho = density.into_base();
        if rho.is_finite() && rho > <T as NumericElement>::ZERO {
            Ok(rho)
        } else {
            Err(InvalidElasticModuli::new(
                ElasticQuantity::MassDensity,
                rho,
                ElasticConstraint::FinitePositive,
            ))
        }
    }
}

impl<T> IsotropicModuli<T> {
    /// Borrow Lame's first parameter `lambda`.
    #[must_use]
    pub const fn lame_lambda(&self) -> &LameLambda<T> {
        &self.lame_lambda
    }

    /// Borrow the shear modulus `mu`, Lame's second parameter.
    #[must_use]
    pub const fn shear_modulus(&self) -> &ShearModulus<T> {
        &self.shear_modulus
    }
}
