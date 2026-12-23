//! Constitutive parameters for isotropic linear Ohmic media.

use aequitas::systems::si::{
    constants::{VACUUM_PERMEABILITY, VACUUM_PERMITTIVITY},
    quantities::{ElectricalConductivity, MagneticPermeability, Permittivity},
};
use eunomia::RealField;

/// Validated parameters for `D = εE`, `B = μH` and `J = σE`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct OhmicMedium<T> {
    permittivity: Permittivity<T>,
    permeability: MagneticPermeability<T>,
    conductivity: ElectricalConductivity<T>,
}

/// An invalid coefficient in an isotropic, nondispersive Ohmic law.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InvalidOhmicMedium {
    /// Permittivity must be finite and strictly positive.
    Permittivity,
    /// Permeability must be finite and strictly positive.
    Permeability,
    /// Conductivity must be finite and nonnegative.
    Conductivity,
}

impl core::fmt::Display for InvalidOhmicMedium {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::Permittivity => f.write_str("permittivity must be finite and strictly positive"),
            Self::Permeability => f.write_str("permeability must be finite and strictly positive"),
            Self::Conductivity => f.write_str("conductivity must be finite and nonnegative"),
        }
    }
}

impl core::error::Error for InvalidOhmicMedium {}

impl<T: RealField> OhmicMedium<T> {
    /// Construct from absolute SI quantities.
    ///
    /// # Errors
    /// Returns the first coefficient that does not satisfy its constraints.
    pub fn new(
        permittivity: Permittivity<T>,
        permeability: MagneticPermeability<T>,
        conductivity: ElectricalConductivity<T>,
    ) -> Result<Self, InvalidOhmicMedium> {
        let e = *permittivity.as_base();
        let m = *permeability.as_base();
        let s = *conductivity.as_base();
        if !e.is_finite() || e <= T::ZERO {
            return Err(InvalidOhmicMedium::Permittivity);
        }
        if !m.is_finite() || m <= T::ZERO {
            return Err(InvalidOhmicMedium::Permeability);
        }
        if !s.is_finite() || s < T::ZERO {
            return Err(InvalidOhmicMedium::Conductivity);
        }
        Ok(Self {
            permittivity,
            permeability,
            conductivity,
        })
    }

    /// Free space with zero electric conductivity.
    #[must_use]
    pub fn vacuum() -> Self {
        Self {
            permittivity: Permittivity::from_base(T::from_f64(*VACUUM_PERMITTIVITY.as_base())),
            permeability: MagneticPermeability::from_base(T::from_f64(
                *VACUUM_PERMEABILITY.as_base(),
            )),
            conductivity: ElectricalConductivity::from_base(T::ZERO),
        }
    }

    /// Absolute permittivity.
    #[must_use]
    pub const fn permittivity(&self) -> Permittivity<T> {
        self.permittivity
    }

    /// Absolute magnetic permeability.
    #[must_use]
    pub const fn permeability(&self) -> MagneticPermeability<T> {
        self.permeability
    }

    /// Electric conductivity.
    #[must_use]
    pub const fn conductivity(&self) -> ElectricalConductivity<T> {
        self.conductivity
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn assert_boundaries<T: RealField + core::fmt::Debug>() {
        let vacuum = OhmicMedium::<T>::vacuum();
        assert_eq!(
            vacuum.conductivity(),
            ElectricalConductivity::from_base(T::ZERO)
        );
        assert!(vacuum.permittivity().into_base() > T::ZERO);
        assert!(vacuum.permeability().into_base() > T::ZERO);
        assert_eq!(
            OhmicMedium::new(
                vacuum.permittivity(),
                vacuum.permeability(),
                vacuum.conductivity(),
            ),
            Ok(vacuum)
        );

        let sub_vacuum_eps =
            Permittivity::from_base(T::from_f64(0.8) * vacuum.permittivity().into_base());
        assert!(
            OhmicMedium::new(
                sub_vacuum_eps,
                vacuum.permeability(),
                ElectricalConductivity::from_base(T::from_f64(10.0)),
            )
            .is_ok()
        );

        let zero = T::ZERO;
        let neg = T::from_f64(-1.0);
        let nan = T::from_f64(f64::NAN);
        let inf = T::from_f64(f64::INFINITY);

        for bad_eps in [zero, neg, nan, inf] {
            assert_eq!(
                OhmicMedium::new(
                    Permittivity::from_base(bad_eps),
                    vacuum.permeability(),
                    vacuum.conductivity(),
                ),
                Err(InvalidOhmicMedium::Permittivity)
            );
        }
        for bad_mu in [zero, neg, nan, inf] {
            assert_eq!(
                OhmicMedium::new(
                    vacuum.permittivity(),
                    MagneticPermeability::from_base(bad_mu),
                    vacuum.conductivity(),
                ),
                Err(InvalidOhmicMedium::Permeability)
            );
        }
        for bad_sigma in [neg, nan, inf] {
            assert_eq!(
                OhmicMedium::new(
                    vacuum.permittivity(),
                    vacuum.permeability(),
                    ElectricalConductivity::from_base(bad_sigma),
                ),
                Err(InvalidOhmicMedium::Conductivity)
            );
        }

        // First-error ordering: permittivity before permeability before conductivity.
        assert_eq!(
            OhmicMedium::new(
                Permittivity::from_base(neg),
                MagneticPermeability::from_base(neg),
                ElectricalConductivity::from_base(neg),
            ),
            Err(InvalidOhmicMedium::Permittivity)
        );
        assert_eq!(
            OhmicMedium::new(
                vacuum.permittivity(),
                MagneticPermeability::from_base(neg),
                ElectricalConductivity::from_base(neg),
            ),
            Err(InvalidOhmicMedium::Permeability)
        );
    }

    #[test]
    fn admissible_nondispersive_coefficients_f32_and_f64() {
        assert_boundaries::<f32>();
        assert_boundaries::<f64>();

        let vacuum = OhmicMedium::<f64>::vacuum();
        assert_eq!(vacuum.permittivity(), VACUUM_PERMITTIVITY);
        assert_eq!(vacuum.permeability(), VACUUM_PERMEABILITY);
        assert_eq!(
            vacuum.conductivity(),
            ElectricalConductivity::from_base(0.0)
        );
    }
}
