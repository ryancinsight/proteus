//! Constitutive parameters for isotropic linear Ohmic media.

use aequitas::systems::si::{
    constants::{VACUUM_PERMEABILITY, VACUUM_PERMITTIVITY},
    quantities::{ElectricalConductivity, MagneticPermeability, Permittivity},
};
use eunomia::RealField;

/// Validated parameters for `D = εE`, `B = μH` and `J = σE`.
#[derive(Clone, Copy, Debug)]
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

    #[test]
    fn admissible_nondispersive_coefficients() {
        let vacuum = OhmicMedium::<f64>::vacuum();
        assert_eq!(vacuum.permittivity(), VACUUM_PERMITTIVITY);
        assert_eq!(vacuum.permeability(), VACUUM_PERMEABILITY);
        assert_eq!(
            vacuum.conductivity(),
            ElectricalConductivity::from_base(0.0)
        );
        assert!(
            OhmicMedium::new(
                Permittivity::from_base(0.8 * vacuum.permittivity().into_base()),
                vacuum.permeability(),
                ElectricalConductivity::from_base(10.0),
            )
            .is_ok()
        );
        assert!(matches!(
            OhmicMedium::new(
                vacuum.permittivity(),
                MagneticPermeability::from_base(f64::NAN),
                vacuum.conductivity(),
            ),
            Err(InvalidOhmicMedium::Permeability)
        ));
        assert!(matches!(
            OhmicMedium::new(
                vacuum.permittivity(),
                vacuum.permeability(),
                ElectricalConductivity::from_base(-1.0),
            ),
            Err(InvalidOhmicMedium::Conductivity)
        ));
    }
}
