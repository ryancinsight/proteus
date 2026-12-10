//! Independent reference material and override regressions.

use aequitas::systems::si::quantities::{SpecificHeatCapacity, Velocity};
use proteus::reference::{MaterialOverrides, ReferenceMaterial, ResolveError};

#[test]
fn blood_reference_oracles() {
    for (reference, diffusivity, impedance) in [
        (
            ReferenceMaterial::WholeBloodNominal,
            1.356_278_788_321_396_3e-7_f64,
            1_679_040.0_f64,
        ),
        (
            ReferenceMaterial::WholeBloodLegacyCfd,
            1.301_236_174_365_647_4e-7,
            1_664_200.0,
        ),
    ] {
        let state = reference
            .snapshot()
            .resolve_frozen(MaterialOverrides::<f64>::default())
            .expect("valid reference");
        assert!(
            (state.thermal().thermal_diffusivity().into_base() / diffusivity - 1.0).abs()
                <= 4.0 * f64::EPSILON
        );
        assert!((state.acoustic_impedance().into_base() / impedance - 1.0).abs() <= f64::EPSILON);
        let reduced = reference
            .snapshot()
            .resolve_frozen(MaterialOverrides::<f32>::default())
            .expect("valid f32 reference");
        assert!(
            (f64::from(reduced.thermal().thermal_diffusivity().into_base()) / diffusivity - 1.0)
                .abs()
                <= 4.0 * f64::from(f32::EPSILON)
        );
    }
}

#[test]
fn explicit_overrides_recompute_derived_properties() {
    let snapshot = ReferenceMaterial::WholeBloodNominal.snapshot();
    let state = snapshot
        .resolve_frozen(MaterialOverrides {
            specific_heat: Some(SpecificHeatCapacity::from_base(4000.0_f64)),
            sound_speed: Some(Velocity::from_base(1600.0)),
            ..MaterialOverrides::default()
        })
        .expect("valid override");
    assert!(
        (state.thermal().thermal_diffusivity().into_base() / 1.226_415_094_339_622_6e-7 - 1.0)
            .abs()
            <= 4.0 * f64::EPSILON
    );
    assert!((state.acoustic_impedance().into_base() / 1_696_000.0 - 1.0).abs() <= f64::EPSILON);
    for invalid in [0.0, -1.0, f64::NAN, f64::INFINITY] {
        assert!(matches!(
            snapshot.resolve_frozen(MaterialOverrides {
                sound_speed: Some(Velocity::from_base(invalid)),
                ..MaterialOverrides::default()
            }),
            Err(ResolveError::SoundSpeed(_))
        ));
    }
}

#[test]
fn every_catalog_entry_resolves() {
    for entry in [
        ReferenceMaterial::WholeBloodNominal,
        ReferenceMaterial::WholeBloodLegacyCfd,
        ReferenceMaterial::Plasma37C,
        ReferenceMaterial::Water20C,
        ReferenceMaterial::Water37C,
        ReferenceMaterial::SoftTissuePhantom,
        ReferenceMaterial::AdiposeNominal,
        ReferenceMaterial::DryAir20C,
    ] {
        assert!(
            entry
                .snapshot()
                .resolve_frozen(MaterialOverrides::<f64>::default())
                .is_ok()
        );
        assert!(
            entry
                .snapshot()
                .resolve_frozen(MaterialOverrides::<f32>::default())
                .is_ok()
        );
    }
}
