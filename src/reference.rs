//! Typed, explicitly selected engineering reference materials.
//!
//! Reference snapshots are frozen approximations, not temperature-dependent laws.
//! A composite snapshot does not imply that its properties were measured together.

use aequitas::systems::si::quantities::{
    AcousticImpedance, Dimensionless, MassDensity, Pressure, SpecificHeatCapacity,
    ThermalConductivity, ThermodynamicTemperature, Velocity,
};
use eunomia::{NumericElement, RealField};

use crate::{InvalidProperty, ThermophysicalProperties};

/// Versioned engineering reference selection.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub enum ReferenceMaterial {
    /// Nominal whole blood; hematocrit and measurement conditions are not established.
    WholeBloodNominal,
    /// Explicit historical CFDrs reference, not the default.
    WholeBloodLegacyCfd,
    /// Composite plasma reference: Treeby acoustic data plus historical thermal inputs.
    Plasma37C,
    /// Liquid water near atmospheric pressure, 20 degrees Celsius.
    Water20C,
    /// Liquid water near atmospheric pressure, 37 degrees Celsius.
    Water37C,
    /// Generic numerical soft-tissue phantom, not an anatomical tissue.
    SoftTissuePhantom,
    /// Nominal adipose tissue engineering approximation.
    AdiposeNominal,
    /// Dry air near atmospheric pressure, 20 degrees Celsius.
    DryAir20C,
}

/// Source status for an individual reference property.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Evidence {
    /// Historical source attribution needs original-page verification.
    LegacyUnverified,
    /// Deliberate engineering assumption, not a measurement.
    EngineeringAssumption,
    /// Rounded reference model; exact tabulation must be qualified.
    RoundedReference,
    /// Direct measurement reported in the cited original study.
    Measured,
}

/// Source and qualification status of one property.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Provenance {
    /// Bibliographic or pinned source identifier.
    pub source: &'static str,
    /// Evidence classification, not a claim of experimental accuracy.
    pub evidence: Evidence,
}

const KW_BLOOD: Provenance = Provenance {
    source: "Kwavers b16c3363bc09c009b19298c25065d9d6e2d267ab, tissue constants; Duck (1990) attribution unverified",
    evidence: Evidence::LegacyUnverified,
};
const CFD_BLOOD: Provenance = Provenance {
    source: "CFDrs 297a10d926896674ac40f1c12fc6760d01442807, blood/constants.rs; Fung (1993) attribution unverified",
    evidence: Evidence::LegacyUnverified,
};
const TREEBY: Provenance = Provenance {
    source: "Treeby et al. (2011), Table 3, doi:10.1016/j.ultrasmedbio.2010.10.020",
    evidence: Evidence::Measured,
};
const PLASMA_THERMAL: Provenance = Provenance {
    source: "Kwavers b16c3363bc09c009b19298c25065d9d6e2d267ab, plasma thermal constants; original pages unverified",
    evidence: Evidence::LegacyUnverified,
};
const WATER: Provenance = Provenance {
    source: "IAPWS-95 (2018), IAPWS conductivity release (2011); rounded engineering input",
    evidence: Evidence::RoundedReference,
};
const PHANTOM: Provenance = Provenance {
    source: "Kwavers b16c3363bc09c009b19298c25065d9d6e2d267ab, generic tissue constants",
    evidence: Evidence::EngineeringAssumption,
};
const ADIPOSE: Provenance = Provenance {
    source: "Kwavers b16c3363bc09c009b19298c25065d9d6e2d267ab, adipose constants",
    evidence: Evidence::LegacyUnverified,
};
const AIR: Provenance = Provenance {
    source: "Rounded dry-air engineering approximation at 293.15 K and 101325 Pa",
    evidence: Evidence::EngineeringAssumption,
};

/// Fixed reference conditions. Temperature describes nominal use, not necessarily
/// the temperature of every underlying measurement.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ReferenceConditions {
    /// Nominal absolute temperature.
    pub temperature: ThermodynamicTemperature,
    /// Absolute pressure when known.
    pub pressure: Option<Pressure>,
    /// Nominal red-cell volume fraction when specified; None means unknown or inapplicable.
    pub hematocrit: Option<Dimensionless>,
}

/// Typed reference snapshot. Provenance order is density, heat capacity,
/// conductivity and sound speed.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ReferenceSnapshot {
    /// Reference identity.
    material: ReferenceMaterial,
    /// Conditions of intended use.
    conditions: ReferenceConditions,
    /// Reference mass density.
    density: MassDensity,
    /// Reference isobaric specific heat.
    specific_heat: SpecificHeatCapacity,
    /// Reference thermal conductivity.
    conductivity: ThermalConductivity,
    /// Reference small-signal sound speed.
    sound_speed: Velocity,
    /// Per-property source information.
    provenance: [Provenance; 4],
}

impl ReferenceMaterial {
    /// Explicitly select a frozen reference. No interpolation is implied.
    #[must_use]
    pub const fn snapshot(self) -> ReferenceSnapshot {
        use ReferenceMaterial::{
            AdiposeNominal, DryAir20C, Plasma37C, SoftTissuePhantom, Water20C, Water37C,
            WholeBloodLegacyCfd, WholeBloodNominal,
        };
        let (temperature, pressure, density, specific_heat, conductivity, sound_speed, source) =
            match self {
                WholeBloodNominal => (
                    ThermodynamicTemperature::from_base(310.15),
                    None,
                    MassDensity::from_base(1060.0),
                    SpecificHeatCapacity::from_base(3617.0),
                    ThermalConductivity::from_base(0.52),
                    Velocity::from_base(1584.0),
                    KW_BLOOD,
                ),
                WholeBloodLegacyCfd => (
                    ThermodynamicTemperature::from_base(310.15),
                    None,
                    MassDensity::from_base(1060.0),
                    SpecificHeatCapacity::from_base(3770.0),
                    ThermalConductivity::from_base(0.52),
                    Velocity::from_base(1570.0),
                    CFD_BLOOD,
                ),
                Plasma37C => (
                    ThermodynamicTemperature::from_base(310.15),
                    None,
                    MassDensity::from_base(1022.0),
                    SpecificHeatCapacity::from_base(3840.0),
                    ThermalConductivity::from_base(0.55),
                    Velocity::from_base(1553.0),
                    PLASMA_THERMAL,
                ),
                Water20C => (
                    ThermodynamicTemperature::from_base(293.15),
                    Some(Pressure::from_base(101325.0)),
                    MassDensity::from_base(998.2),
                    SpecificHeatCapacity::from_base(4184.0),
                    ThermalConductivity::from_base(0.598),
                    Velocity::from_base(1482.0),
                    WATER,
                ),
                Water37C => (
                    ThermodynamicTemperature::from_base(310.15),
                    Some(Pressure::from_base(101325.0)),
                    MassDensity::from_base(993.3),
                    SpecificHeatCapacity::from_base(4179.0),
                    ThermalConductivity::from_base(0.628),
                    Velocity::from_base(1524.0),
                    WATER,
                ),
                SoftTissuePhantom => (
                    ThermodynamicTemperature::from_base(310.15),
                    None,
                    MassDensity::from_base(1050.0),
                    SpecificHeatCapacity::from_base(3600.0),
                    ThermalConductivity::from_base(0.5),
                    Velocity::from_base(1540.0),
                    PHANTOM,
                ),
                AdiposeNominal => (
                    ThermodynamicTemperature::from_base(310.15),
                    None,
                    MassDensity::from_base(928.0),
                    SpecificHeatCapacity::from_base(2348.0),
                    ThermalConductivity::from_base(0.21),
                    Velocity::from_base(1450.0),
                    ADIPOSE,
                ),
                DryAir20C => (
                    ThermodynamicTemperature::from_base(293.15),
                    Some(Pressure::from_base(101325.0)),
                    MassDensity::from_base(1.204),
                    SpecificHeatCapacity::from_base(1005.0),
                    ThermalConductivity::from_base(0.0257),
                    Velocity::from_base(343.0),
                    AIR,
                ),
            };
        ReferenceSnapshot {
            material: self,
            conditions: ReferenceConditions {
                temperature,
                pressure,
                hematocrit: match self {
                    Plasma37C => Some(Dimensionless::from_base(0.0)),
                    _ => None,
                },
            },
            density,
            specific_heat,
            conductivity,
            sound_speed,
            provenance: match self {
                Plasma37C => [TREEBY, PLASMA_THERMAL, PLASMA_THERMAL, TREEBY],
                _ => [source; 4],
            },
        }
    }
}

/// Explicit caller overrides in canonical SI quantities. None selects the reference.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct MaterialOverrides<T> {
    /// Override density.
    pub density: Option<MassDensity<T>>,
    /// Override isobaric specific heat.
    pub specific_heat: Option<SpecificHeatCapacity<T>>,
    /// Override conductivity.
    pub conductivity: Option<ThermalConductivity<T>>,
    /// Override small-signal sound speed.
    pub sound_speed: Option<Velocity<T>>,
}

/// Rejected resolved property.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ResolveError<T> {
    /// Invalid thermophysical property.
    Thermophysical(InvalidProperty<T>),
    /// Sound speed must be finite and strictly positive.
    SoundSpeed(Velocity<T>),
}

/// Resolved numeric properties; metadata is kept out of per-cell storage.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ResolvedMaterial<T> {
    thermal: ThermophysicalProperties<T>,
    sound_speed: Velocity<T>,
}

impl<T: RealField> ResolvedMaterial<T> {
    /// Borrow validated thermal properties.
    #[must_use]
    pub const fn thermal(&self) -> &ThermophysicalProperties<T> {
        &self.thermal
    }

    /// Borrow validated sound speed.
    #[must_use]
    pub const fn sound_speed(&self) -> &Velocity<T> {
        &self.sound_speed
    }

    /// Derive plane-wave acoustic impedance from the same density and speed.
    #[must_use]
    pub fn acoustic_impedance(&self) -> AcousticImpedance<T> {
        self.thermal.density().into_quantity() * self.sound_speed
    }
}

impl ReferenceSnapshot {
    /// Reference identity.
    #[must_use]
    pub const fn material(&self) -> ReferenceMaterial {
        self.material
    }
    /// Nominal use conditions.
    #[must_use]
    pub const fn conditions(&self) -> ReferenceConditions {
        self.conditions
    }
    /// Typed reference density.
    #[must_use]
    pub const fn density(&self) -> MassDensity {
        self.density
    }
    /// Typed reference heat capacity.
    #[must_use]
    pub const fn specific_heat(&self) -> SpecificHeatCapacity {
        self.specific_heat
    }
    /// Typed reference conductivity.
    #[must_use]
    pub const fn conductivity(&self) -> ThermalConductivity {
        self.conductivity
    }
    /// Typed reference sound speed.
    #[must_use]
    pub const fn sound_speed(&self) -> Velocity {
        self.sound_speed
    }
    /// Per-property evidence.
    #[must_use]
    pub const fn provenance(&self) -> &[Provenance; 4] {
        &self.provenance
    }

    /// Resolve this explicit frozen snapshot and preserve every supplied override.
    ///
    /// # Errors
    /// Rejects invalid thermal properties and nonpositive or nonfinite sound speed.
    pub fn resolve_frozen<T: RealField>(
        &self,
        overrides: MaterialOverrides<T>,
    ) -> Result<ResolvedMaterial<T>, ResolveError<T>> {
        let thermal = ThermophysicalProperties::try_from_quantities(
            overrides
                .density
                .unwrap_or_else(|| MassDensity::from_base(T::from_f64(*self.density.as_base()))),
            overrides.specific_heat.unwrap_or_else(|| {
                SpecificHeatCapacity::from_base(T::from_f64(*self.specific_heat.as_base()))
            }),
            overrides.conductivity.unwrap_or_else(|| {
                ThermalConductivity::from_base(T::from_f64(*self.conductivity.as_base()))
            }),
        )
        .map_err(ResolveError::Thermophysical)?;
        let sound_speed = overrides
            .sound_speed
            .unwrap_or_else(|| Velocity::from_base(T::from_f64(*self.sound_speed.as_base())));
        let speed = *sound_speed.as_base();
        if !speed.is_finite() || speed <= <T as NumericElement>::ZERO {
            return Err(ResolveError::SoundSpeed(sound_speed));
        }
        Ok(ResolvedMaterial {
            thermal,
            sound_speed,
        })
    }
}
