use aequitas::systems::si::quantities::{
    MassDensity as DensityQuantity, SpecificHeatCapacity as HeatCapacityQuantity,
    ThermalConductivity as ConductivityQuantity, ThermalDiffusivity,
};
use eunomia::{NumericElement, RealField};

use crate::property::{
    InvalidProperty, MassDensity, PropertyConstraint, PropertyKind, SpecificHeatCapacity,
    ThermalConductivity,
};

/// Cohesive isotropic thermophysical material properties.
///
/// Construction requires positive density and specific heat, and non-negative
/// conductivity. The thermal-diffusivity law is therefore total.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ThermophysicalProperties<T> {
    density: MassDensity<T>,
    specific_heat_capacity: SpecificHeatCapacity<T>,
    thermal_conductivity: ThermalConductivity<T>,
}

impl<T: RealField> ThermophysicalProperties<T> {
    /// Validate canonical dimensional quantities and compose their property
    /// bundle in one boundary operation.
    ///
    /// # Errors
    ///
    /// Returns [`InvalidProperty`] naming the first invalid component.
    pub fn try_from_quantities(
        density: DensityQuantity<T>,
        specific_heat_capacity: HeatCapacityQuantity<T>,
        thermal_conductivity: ConductivityQuantity<T>,
    ) -> Result<Self, InvalidProperty<T>> {
        Self::new(
            MassDensity::new(density)?,
            SpecificHeatCapacity::new(specific_heat_capacity)?,
            ThermalConductivity::new(thermal_conductivity)?,
        )
    }

    /// Construct a thermophysical property bundle.
    ///
    /// # Errors
    ///
    /// Returns [`InvalidProperty`] when density is zero. The component
    /// newtypes have already rejected every other invalid state.
    pub fn new(
        density: MassDensity<T>,
        specific_heat_capacity: SpecificHeatCapacity<T>,
        thermal_conductivity: ThermalConductivity<T>,
    ) -> Result<Self, InvalidProperty<T>> {
        if *density.quantity().as_base() == <T as NumericElement>::ZERO {
            return Err(InvalidProperty::new(
                PropertyKind::MassDensity,
                <T as NumericElement>::ZERO,
                PropertyConstraint::FinitePositive,
            ));
        }
        Ok(Self {
            density,
            specific_heat_capacity,
            thermal_conductivity,
        })
    }

    /// Derive thermal diffusivity `alpha = k / (rho c_p)`.
    ///
    /// # Theorem
    ///
    /// For finite `rho > 0`, `c_p > 0`, and `k >= 0`, `alpha` is non-negative
    /// and never `NaN`. When `k == 0`, its signed zero is returned directly so
    /// an underflowing capacity product cannot produce `0 / 0`. On ordinary
    /// inputs where `rho * c_p` is finite and normal and the quotient lies
    /// strictly inside `(least_subnormal, 2^emax)`, the legacy native operation
    /// order `k / (rho * c_p)` is preserved bit-for-bit. Outside that band,
    /// binary scaling prevents premature intermediate underflow or overflow,
    /// and native residual comparisons preserve final zero/overflow
    /// classification without wider scalars or heap allocation. Zero
    /// conductivity retains its sign; finite values on the scaled path stay
    /// within a few ULPs of the exact quotient. Aequitas proves the result
    /// dimension is `L^2 / T`.
    #[must_use]
    pub fn thermal_diffusivity(&self) -> ThermalDiffusivity<T> {
        let density = self.density.into_quantity();
        let heat_capacity = self.specific_heat_capacity.into_quantity();
        let conductivity = self.thermal_conductivity.into_quantity();
        let k = *conductivity.as_base();
        if k == <T as NumericElement>::ZERO {
            return ThermalDiffusivity::from_base(k);
        }
        let capacity = density * heat_capacity;
        let denom = *capacity.as_base();
        let minimum = minimum_normal::<T>();
        if denom.is_finite() && denom >= minimum {
            let result = conductivity / capacity;
            let value = *result.as_base();
            // Preserve the legacy operation order in the interior. Even a
            // normal capacity can round across a final zero/overflow midpoint,
            // so those extremes use the original-input comparison below.
            if value > minimum * T::EPSILON && value < T::INFINITY.bitxor(minimum) {
                return result;
            }
        }
        diffusivity_scaled(*density.as_base(), *heat_capacity.as_base(), k)
    }
}

/// Binary32/binary64 encodings have an odd exponent bias, so `1.0 ^ 0.5`
/// yields the minimum normal power of two for native floats and wrappers.
#[inline]
fn minimum_normal<T: RealField>() -> T {
    let one = <T as NumericElement>::ONE;
    one.bitxor(one / (one + one))
}

/// Split a finite nonzero scalar exactly into a significand in `[1, 2)` and a
/// binary exponent.
#[inline]
fn split_binary<T: RealField>(value: T) -> (T, i32) {
    let exponent = value.binary_exponent().unwrap_or(0);
    (value.scale_binary(-exponent), exponent)
}

/// Scale `rho`, `c_p`, and `k` into `[1, 2)` so the capacity product lies in
/// `[1, 4)` and the quotient lies in `(1/4, 2)`. Only final rescaling can
/// underflow or overflow.
#[cold]
#[inline(never)]
fn diffusivity_scaled<T: RealField>(rho: T, cp: T, k: T) -> ThermalDiffusivity<T> {
    let (rho_s, rho_exp) = split_binary(rho);
    let (cp_s, cp_exp) = split_binary(cp);
    let (k_s, k_exp) = split_binary(k);
    let exponent = k_exp - rho_exp - cp_exp;
    let quotient = k_s / (rho_s * cp_s);
    let approximation = quotient.scale_binary(exponent);
    ThermalDiffusivity::from_base(classify_diffusivity_boundaries(
        k_s,
        rho_s,
        cp_s,
        exponent,
        approximation,
    ))
}

/// Compare the exact normalized quotient against the zero and overflow
/// midpoints so rounding before final rescaling cannot misclassify extremes.
fn classify_diffusivity_boundaries<T: RealField>(
    k: T,
    rho: T,
    cp: T,
    exponent: i32,
    value: T,
) -> T {
    let minimum = minimum_normal::<T>();
    let minimum_exp = minimum.binary_exponent().unwrap_or(0);
    let subnormal_exp = minimum_exp + T::EPSILON.binary_exponent().unwrap_or(0);
    let least = minimum * T::EPSILON;
    if value <= least {
        // Test k/(rho*cp) * 2^exponent > 2^(subnormal_exp - 1).
        // Equality rounds to zero (even significand).
        let numerator = k.scale_binary(exponent - subnormal_exp + 1);
        return if (-rho).scalar_fmadd(cp, numerator) <= <T as NumericElement>::ZERO {
            <T as NumericElement>::ZERO
        } else if value == <T as NumericElement>::ZERO {
            least
        } else {
            value
        };
    }

    let maximum_exp = 1 - minimum_exp;
    let largest_power = <T as NumericElement>::ONE.scale_binary(maximum_exp);
    if value >= largest_power {
        // Overflow midpoint is (2 - eps/2) * 2^emax. Divide by 2 to test:
        // k * 2^(exponent - emax - 1) - rho*cp + (eps/4) * rho*cp >= 0.
        // Equality rounds to +inf (MAX has an odd significand).
        let one = <T as NumericElement>::ONE;
        let two = one + one;
        let offset = T::EPSILON / (two + two);
        let numerator = k.scale_binary(exponent - maximum_exp - 1);
        let residual = (-rho).scalar_fmadd(cp, numerator);
        let product = rho * cp;
        let product_error = rho.scalar_fmadd(cp, -product);
        let difference = (residual + offset * product) + offset * product_error;
        if difference >= <T as NumericElement>::ZERO {
            return T::INFINITY;
        }
        if !value.is_finite() {
            return (two - T::EPSILON) * largest_power;
        }
    }
    value
}

impl<T> ThermophysicalProperties<T> {
    /// Borrow mass density.
    #[must_use]
    pub const fn density(&self) -> &MassDensity<T> {
        &self.density
    }

    /// Borrow specific heat capacity.
    #[must_use]
    pub const fn specific_heat_capacity(&self) -> &SpecificHeatCapacity<T> {
        &self.specific_heat_capacity
    }

    /// Borrow thermal conductivity.
    #[must_use]
    pub const fn thermal_conductivity(&self) -> &ThermalConductivity<T> {
        &self.thermal_conductivity
    }
}
