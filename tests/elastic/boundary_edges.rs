//! Exact boundary regressions for `from_wave_speeds` and `from_young_poisson`.

use super::*;

fn exact_wave_positive(p_bits: u64, s_bits: u64, mant: u32, bias: i32) -> bool {
    let ep = i32::try_from(p_bits >> mant).expect("exp") - bias;
    let es = i32::try_from(s_bits >> mant).expect("exp") - bias;
    if ep >= es + 2 {
        return true;
    }
    if ep < es {
        return false;
    }
    let mask = (1_u64 << mant) - 1;
    let pm = u128::from((p_bits & mask) | (1_u64 << mant)) << (ep - es);
    let sm = u128::from((s_bits & mask) | (1_u64 << mant));
    3 * pm * pm > 4 * sm * sm
}

fn check_wave<T: RealField>(c_p: T, c_s: T, rho: T, want: bool) {
    let got = try_speeds(c_p, c_s, DensityQuantity::from_base(rho));
    assert_eq!(got.is_ok(), want);
    match got {
        Ok(s) => assert!(s.bulk_modulus().into_base() > <T as NumericElement>::ZERO),
        Err(e) => {
            assert_eq!(e.quantity(), ElasticQuantity::CompressionalWaveSpeed);
            assert_eq!(e.constraint(), ElasticConstraint::PositiveDefinite);
        }
    }
}

#[test]
fn wave_speed_boundary_matches_exact_oracle() {
    for (p, s, r, w) in [
        (
            2_563.852_093_043_906_7_f64.to_bits(),
            2_220.361_044_121_927_5_f64.to_bits(),
            12_078.796_851_885_294_f64.to_bits(),
            false,
        ),
        (
            1_797.712_544_170_627_3_f64.to_bits(),
            1_556.864_731_953_717_9_f64.to_bits(),
            4_687.384_889_972_881_f64.to_bits(),
            true,
        ),
    ] {
        assert_eq!(exact_wave_positive(p, s, 52, 1023), w);
        check_wave(f64::from_bits(p), f64::from_bits(s), f64::from_bits(r), w);
    }
    for (p, s, r, w) in [
        (0x4517_fedc_u32, 0x4503_a1cb, 0x4636_d797, false),
        (0x45bc_f6d6, 0x45a3_a5d6, 0x445d_3073, true),
    ] {
        assert_eq!(exact_wave_positive(p.into(), s.into(), 23, 127), w);
        check_wave(f32::from_bits(p), f32::from_bits(s), f32::from_bits(r), w);
    }
}

#[test]
fn wave_speed_adjacent_sweep_agrees_with_integer_oracle() {
    let mut seed = 0x9e37_79b9_7f4a_7c15_u64;
    let mut next_u = || {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        f64::from_bits((0x3ff_u64 << 52) | (seed >> 12)) - 1.0
    };
    for _ in 0..512 {
        let (cs, rho) = (1.0 + 5999.0 * next_u(), 1.0 + 19_999.0 * next_u());
        let b64 = (cs * (4.0_f64 / 3.0).sqrt()).to_bits();
        for d in -3_i64..=3 {
            let p = f64::from_bits(b64.wrapping_add_signed(d));
            check_wave(
                p,
                cs,
                rho,
                exact_wave_positive(p.to_bits(), cs.to_bits(), 52, 1023),
            );
        }
        #[expect(clippy::cast_possible_truncation, reason = "sweep tests binary32")]
        let (cs32, rho32) = (cs as f32, rho as f32);
        let b32 = (cs32 * (4.0_f32 / 3.0).sqrt()).to_bits();
        for d in -3_i32..=3 {
            let p = f32::from_bits(b32.wrapping_add_signed(d));
            let w = exact_wave_positive(p.to_bits().into(), cs32.to_bits().into(), 23, 127);
            check_wave(p, cs32, rho32, w);
        }
    }
}

#[test]
fn wave_speed_scaling_and_young_poisson_edges() {
    let high = try_speeds(1.2e200_f64, 1e200, DensityQuantity::from_base(1e-200)).expect("hi");
    assert_close(*high.lame_lambda().as_base(), -0.56e200, "high lambda");
    let low = try_speeds(1.2e-200_f64, 1e-200, DensityQuantity::from_base(1e200)).expect("lo");
    assert_close(*low.lame_lambda().as_base(), -0.56e-200, "low lambda");
    let ovf = try_speeds(2e200_f64, 1e200, DensityQuantity::from_base(1e200)).expect_err("mu");
    assert_eq!(ovf.quantity(), ElasticQuantity::ShearWaveSpeed);
    let c = try_young(200e9_f64, -0.999_999_999_999_999_7).expect("issue #148 case c");
    assert!(c.bulk_modulus().into_base() > 0.0);
    assert!(
        try_young(f64::from_bits(1), (-1.0_f64).next_up())
            .expect("sub")
            .bulk_modulus()
            .into_base()
            > 0.0
    );
    for step in 1_u64..=4 {
        let (lo, hi) = (
            f64::from_bits((-1.0_f64).to_bits() - step),
            f64::from_bits(0.5_f64.to_bits() - step),
        );
        assert!(
            try_young(200e9_f64, lo)
                .expect("nu->-1")
                .bulk_modulus()
                .into_base()
                > 0.0
        );
        assert!(
            try_young(200e9_f64, hi)
                .expect("nu->0.5")
                .bulk_modulus()
                .into_base()
                > 0.0
        );
    }
    for step in 1_u32..=4 {
        let (lo, hi) = (
            f32::from_bits((-1.0_f32).to_bits() - step),
            f32::from_bits(0.5_f32.to_bits() - step),
        );
        assert!(
            try_young(200e9_f32, lo)
                .expect("f32 -1")
                .bulk_modulus()
                .into_base()
                > 0.0
        );
        assert!(
            try_young(200e9_f32, hi)
                .expect("f32 0.5")
                .bulk_modulus()
                .into_base()
                > 0.0
        );
    }
    for (e, nu, q, k) in [
        (
            5e-324_f64,
            0.3,
            ElasticQuantity::YoungsModulus,
            ElasticConstraint::FinitePositive,
        ),
        (
            f64::MAX,
            -0.6,
            ElasticQuantity::YoungsModulus,
            ElasticConstraint::FinitePositive,
        ),
        (
            1e300_f64,
            (-1.0_f64).next_up(),
            ElasticQuantity::PoissonsRatio,
            ElasticConstraint::PoissonRatioRange,
        ),
        (
            1e300_f64,
            0.5_f64.next_down(),
            ElasticQuantity::PoissonsRatio,
            ElasticConstraint::PoissonRatioRange,
        ),
    ] {
        let err = try_young(e, nu).expect_err("range loss");
        assert_eq!((err.quantity(), err.constraint()), (q, k));
    }
    assert_eq!(
        try_young(f32::from_bits(1), 0.3)
            .expect_err("ufl")
            .quantity(),
        ElasticQuantity::YoungsModulus
    );
    assert_eq!(
        try_young(1e35_f32, 0.5_f32.next_down())
            .expect_err("ovf")
            .quantity(),
        ElasticQuantity::PoissonsRatio
    );
}

#[test]
fn wave_speed_subnormal_intermediates_stay_accurate() {
    // Subnormal intermediate squares and subnormal rho * c_s (PR #159 review).
    let shear_64 = 2.0_f64.powi(-536);
    let state_64 = try_speeds(
        1.154_700_538_379_251_7 * shear_64,
        shear_64,
        DensityQuantity::from_base(2.0_f64.powi(1023)),
    )
    .expect("subnormal squares f64");
    assert_close(
        *state_64.lame_lambda().as_base(),
        -1.184_237_892_933_499_7e-15,
        "subnormal squares f64 lambda",
    );
    assert!(state_64.bulk_modulus().into_base() > 0.0);

    let state_32_exact = try_speeds(
        3.973_407e-23_f32,
        3.441_071_2e-23,
        DensityQuantity::from_base(2.0_f32.powi(127)),
    )
    .expect("subnormal squares f32 exact");
    assert_close(
        *state_32_exact.lame_lambda().as_base(),
        -1.343_091e-7,
        "subnormal squares f32 lambda",
    );
    assert!(state_32_exact.bulk_modulus().into_base() > 0.0);

    let shear_32 = 2.0_f32.powi(-73);
    let state_32_pow2 = try_speeds(
        (shear_32 * (4.0_f32 / 3.0).sqrt()).next_up(),
        shear_32,
        DensityQuantity::from_base(2.0_f32.powi(127)),
    )
    .expect("subnormal squares f32 pow2");
    assert_close(
        *state_32_pow2.lame_lambda().as_base(),
        -1.271_565_3e-6,
        "subnormal squares f32 pow2 lambda",
    );
    assert!(state_32_pow2.bulk_modulus().into_base() > 0.0);

    let shear_mu = 1.3_f64 * 2.0_f64.powi(30);
    let state_mu = try_speeds(
        (shear_mu * (4.0_f64 / 3.0).sqrt()).next_up(),
        shear_mu,
        DensityQuantity::from_base(f64::from_bits(1)),
    )
    .expect("subnormal rho * c_s");
    assert_close(
        *state_mu.shear_modulus().as_base(),
        9.626_559_541_445_557e-306,
        "subnormal rho*cs mu",
    );
    assert_close(
        *state_mu.lame_lambda().as_base(),
        -6.417_706_360_963_7e-306,
        "subnormal rho*cs lambda",
    );
    assert!(state_mu.bulk_modulus().into_base() > 0.0);
}
