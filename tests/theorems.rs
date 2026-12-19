//! Executable evidence for thermophysical laws.

use eunomia::{FloatElement, RealField};

mod common;

fn assert_diffusivity_law<T: RealField>() {
    let material = common::reference::<T>();
    let actual = material.thermal_diffusivity().into_base();
    let expected = T::from_f64(0.6) / (T::from_f64(1_000.0) * T::from_f64(4_000.0));
    assert_eq!(actual, expected);
}

#[test]
fn diffusivity_definition_holds_for_every_supported_real_scalar() {
    assert_diffusivity_law::<f32>();
    assert_diffusivity_law::<f64>();
}

proptest::proptest! {
    #[test]
    fn diffusivity_is_non_negative(
        density in 1e-3_f64..2e4,
        heat_capacity in 1e-3_f64..1e5,
        conductivity in 0.0_f64..1e4,
    ) {
        let actual = common::properties(density, heat_capacity, conductivity)
            .thermal_diffusivity()
            .into_base();
        proptest::prop_assert!(actual.is_finite());
        proptest::prop_assert!(actual >= 0.0);
    }

    #[test]
    fn diffusivity_scales_linearly_with_conductivity(
        density in 1.0_f64..2e4,
        heat_capacity in 1.0_f64..1e5,
        conductivity in 0.0_f64..1e3,
        factor in 0.0_f64..10.0,
    ) {
        let base = common::properties(density, heat_capacity, conductivity)
            .thermal_diffusivity()
            .into_base();
        let scaled = common::properties(density, heat_capacity, conductivity * factor)
            .thermal_diffusivity()
            .into_base();
        let expected = base * factor;
        let rounding = 8.0 * f64::EPSILON * expected.abs().max(1.0);
        proptest::prop_assert!((scaled - expected).abs() <= rounding);
    }
}

fn assert_zero_conductivity_underflow<T: RealField>(exponent: i32) {
    let small = T::ONE.scale_binary(-exponent);
    for zero in [T::ZERO, -T::ZERO] {
        let actual = common::properties(small, small, zero)
            .thermal_diffusivity()
            .into_base();
        assert_eq!(actual, T::ZERO);
        assert!(!actual.is_nan());
        assert_eq!(actual.is_sign_negative(), zero.is_sign_negative());
    }
}

fn assert_extreme_quotients<T: RealField>(exponent: i32) {
    let small = T::ONE.scale_binary(-exponent);
    let actual_small = common::properties(small, small, small)
        .thermal_diffusivity()
        .into_base();
    assert!(actual_small.is_finite());
    assert_eq!(actual_small, T::ONE.scale_binary(exponent));

    let large = T::ONE.scale_binary(exponent);
    let actual_large = common::properties(large, large, large)
        .thermal_diffusivity()
        .into_base();
    assert_eq!(actual_large, T::ONE.scale_binary(-exponent));
}

fn assert_rounded_subnormal_product<T: RealField>(first: i32, second: i32, minimum: i32) {
    // rho * c_p = 3/4 of least subnormal; exact quotient k / (rho * c_p) = 4/3.
    let actual = common::properties(
        T::ONE.scale_binary(first),
        T::from_f64(1.5).scale_binary(second),
        T::ONE.scale_binary(minimum),
    )
    .thermal_diffusivity()
    .into_base();
    let expected = T::from_f64(4.0) / T::from_f64(3.0);
    assert!((actual - expected).abs() <= T::EPSILON * expected);
}

fn assert_subnormal_and_overflow_boundaries<T: RealField>(maximum: i32, subnormal: i32) {
    let first = maximum / 2 + 1;
    let second = maximum - first + 2;
    let rho = T::ONE.scale_binary(first);
    let cp = T::ONE.scale_binary(second);
    let midpoint = T::ONE.scale_binary(first + second + subnormal - 1);
    let eval = |k| {
        common::properties(rho, cp, k)
            .thermal_diffusivity()
            .into_base()
    };
    let least = T::ONE.scale_binary(subnormal);
    assert_eq!(eval(midpoint), T::ZERO);
    assert_eq!(eval(midpoint * (T::ONE + T::EPSILON)), least);
    assert_eq!(eval(midpoint * (T::ONE + T::ONE)), least);
    assert_eq!(
        common::properties(least, least, T::ONE)
            .thermal_diffusivity()
            .into_base(),
        T::INFINITY
    );

    // Exact MAX stays finite; a half-ULP decrease in cp pushes past the
    // overflow midpoint into +inf.
    let one = T::ONE;
    let two = one + one;
    let half_eps = T::EPSILON / two;
    let max_val = (two - T::EPSILON) * one.scale_binary(maximum);
    assert_eq!(
        common::properties(one, one, max_val)
            .thermal_diffusivity()
            .into_base(),
        max_val
    );
    assert_eq!(
        common::properties(one, one - half_eps, max_val)
            .thermal_diffusivity()
            .into_base(),
        T::INFINITY
    );
    // Exact product (1 + eps) * (1 - eps) = 1 - eps^2 keeps MAX finite.
    assert_eq!(
        common::properties(one + T::EPSILON, one - T::EPSILON, max_val)
            .thermal_diffusivity()
            .into_base(),
        max_val
    );
    // Exact product (1 + eps) * (1 - 2*eps) < 1 - eps pushes above MAX + ULP/2.
    assert_eq!(
        common::properties(one + T::EPSILON, one - two * T::EPSILON, max_val)
            .thermal_diffusivity()
            .into_base(),
        T::INFINITY
    );
}

#[test]
fn diffusivity_underflow_overflow_and_subnormal_regressions() {
    assert_zero_conductivity_underflow::<f32>(100);
    assert_zero_conductivity_underflow::<f64>(600);
    assert_zero_conductivity_underflow::<eunomia::F32>(100);
    assert_zero_conductivity_underflow::<eunomia::F64>(600);

    assert_extreme_quotients::<f32>(100);
    assert_extreme_quotients::<f64>(600);
    assert_extreme_quotients::<eunomia::F32>(100);
    assert_extreme_quotients::<eunomia::F64>(600);

    assert_rounded_subnormal_product::<f32>(-75, -75, -149);
    assert_rounded_subnormal_product::<f64>(-538, -537, -1074);
    assert_rounded_subnormal_product::<eunomia::F32>(-75, -75, -149);
    assert_rounded_subnormal_product::<eunomia::F64>(-538, -537, -1074);

    assert_subnormal_and_overflow_boundaries::<f32>(127, -149);
    assert_subnormal_and_overflow_boundaries::<f64>(1023, -1074);
    assert_subnormal_and_overflow_boundaries::<eunomia::F32>(127, -149);
    assert_subnormal_and_overflow_boundaries::<eunomia::F64>(1023, -1074);
}

#[test]
fn diffusivity_normal_range_keeps_legacy_bit_exact_parity() {
    let ref_f64 = common::reference::<f64>().thermal_diffusivity().into_base();
    assert_eq!(ref_f64.to_bits(), (0.6_f64 / (1_000.0 * 4_000.0)).to_bits());
    let ref_f32 = common::reference::<f32>().thermal_diffusivity().into_base();
    assert_eq!(ref_f32.to_bits(), (0.6_f32 / (1_000.0 * 4_000.0)).to_bits());
}

#[test]
fn diffusivity_overflow_midpoint_residual_overrides_rounded_product() {
    // Exact k / (rho * c_p) lies below MAX + ULP/2 (must stay finite MAX),
    // while dividing by rounded rho * c_p crosses above it into +inf.
    let res_f32 = common::properties(
        f32::from_bits(0x3f80_0001).scale_binary(-1),
        f32::from_bits(0x3fbf_fff6),
        f32::from_bits(0x3fbf_fff7).scale_binary(127),
    )
    .thermal_diffusivity()
    .into_base();
    assert_eq!(res_f32.to_bits(), f32::MAX.to_bits());

    let res_f64 = common::properties(
        f64::from_bits(0x3ff0_0000_0000_0001).scale_binary(-1),
        f64::from_bits(0x3ff7_ffff_ffff_fff6),
        f64::from_bits(0x3ff7_ffff_ffff_fff7).scale_binary(1023),
    )
    .thermal_diffusivity()
    .into_base();
    assert_eq!(res_f64.to_bits(), f64::MAX.to_bits());
}
