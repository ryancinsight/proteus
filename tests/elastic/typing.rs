//! Role boundaries and unit conversion: the typed surface matches the scalar oracle.

use aequitas::systems::si::quantities::{
    Dimensionless, ElasticModulus, Pressure, TemperatureDifference,
};
use aequitas::systems::si::units::Pascal;
use aequitas::unit::{Prefixed, prefixes::Giga};
use eunomia::FloatElement;
use proteus::{
    LinearExpansionCoefficient, NamedIsotropicSolid, PoissonsRatio, TemperatureResponse,
    YoungsModulus,
};

use super::{moduli, try_young};

#[test]
fn gigapascal_matches_the_pascal_scalar() {
    for (gigapascal, pascal) in [(200.0_f64, 200e9_f64), (68.9, 68.9e9), (0.001, 1e6)] {
        let from_unit = ElasticModulus::from_unit::<Prefixed<Giga, Pascal>>(gigapascal);
        let from_base = ElasticModulus::from_base(pascal);
        assert_eq!(
            from_unit.into_base().to_bits(),
            from_base.into_base().to_bits(),
            "GPa and Pa scalars differ for {gigapascal}"
        );
    }
}

#[test]
fn pressure_bridge_preserves_bits() {
    let pressure = Pressure::from_base(200e9_f64);
    let young = YoungsModulus::from_pressure(pressure).expect("positive modulus");
    assert_eq!(young.into_base().to_bits(), 200e9_f64.to_bits());
    assert_eq!(young.pressure().into_base().to_bits(), 200e9_f64.to_bits());
}

#[test]
fn steel_role_api_matches_the_base_scalar_api() {
    let via_unit = try_young(
        ElasticModulus::from_unit::<Prefixed<Giga, Pascal>>(200.0_f64).into_base(),
        0.3,
    )
    .expect("steel");
    let via_base = moduli::<f64>(200e9, 0.3);
    assert_eq!(via_unit, via_base);
    for (role, scalar) in [
        (
            via_unit.youngs_modulus().into_base().to_bits(),
            via_base.youngs_modulus().into_base().to_bits(),
        ),
        (
            via_unit.poissons_ratio().into_base().to_bits(),
            via_base.poissons_ratio().into_base().to_bits(),
        ),
        (
            via_unit.bulk_modulus().into_base().to_bits(),
            via_base.bulk_modulus().into_base().to_bits(),
        ),
        (
            via_unit.p_wave_modulus().into_base().to_bits(),
            via_base.p_wave_modulus().into_base().to_bits(),
        ),
        (
            via_unit.lame_lambda().as_base().to_bits(),
            via_base.lame_lambda().as_base().to_bits(),
        ),
        (
            via_unit.shear_modulus().as_base().to_bits(),
            via_base.shear_modulus().as_base().to_bits(),
        ),
    ] {
        assert_eq!(role, scalar);
    }

    let young = via_base.youngs_modulus().into_base();
    let nu = via_base.poissons_ratio().into_base();
    assert!((young - 200e9).abs() <= 200e9 * 1e-12);
    assert!((nu - 0.3).abs() <= 1e-12);

    // The untyped swap of this Lamé pair is a different material. The typed
    // call cannot express it; the admitted state stays on the published modulus.
    let lambda = *via_base.lame_lambda().as_base();
    let mu = *via_base.shear_modulus().as_base();
    let swapped_young = lambda * (3.0 * mu + 2.0 * lambda) / (mu + lambda);
    assert!((young - swapped_young).abs() > 1.0e9);
}

#[test]
fn f32_gigapascal_matches_from_f64() {
    let from_unit = ElasticModulus::<f32>::from_unit::<Prefixed<Giga, Pascal>>(200.0);
    let narrowed = ElasticModulus::from_base(f32::from_f64(200e9_f64));
    assert_eq!(
        from_unit.into_base().to_bits(),
        narrowed.into_base().to_bits()
    );
}

#[test]
fn isotropic_density_response_is_minus_three_alpha() {
    let alpha = NamedIsotropicSolid::CarbonSteel.thermal_expansion::<f64>();
    assert_eq!(alpha.into_base().to_bits(), 12e-6_f64.to_bits());
    let response = alpha.density_response().expect("finite coefficient");
    let one = 1.0_f64;
    let three = one + one + one;
    let beta = -(three * alpha.into_base());
    assert_eq!(response.coefficient().as_base().to_bits(), beta.to_bits());

    let delta = 100.0_f64;
    let factor = response
        .factor(TemperatureDifference::from_base(delta))
        .into_base();
    assert_eq!(factor.to_bits(), beta.mul_add(delta, one).to_bits());
    assert!(factor < one);

    let rejected = LinearExpansionCoefficient::new(
        aequitas::systems::si::quantities::ReciprocalTemperature::from_base(f64::NAN),
    );
    assert!(rejected.is_err());
}

#[test]
fn poisson_constructor_rejects_a_bare_out_of_range_ratio() {
    let rejected = PoissonsRatio::new(Dimensionless::from_base(0.5_f64));
    let error = rejected.expect_err("the endpoint is outside the open interval");
    assert_eq!(error.quantity(), proteus::ElasticQuantity::PoissonsRatio);
    assert_eq!(
        error.constraint(),
        proteus::ElasticConstraint::PoissonRatioRange
    );
}
