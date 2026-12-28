# Changelog

## [0.8.1] - 2026-12-27

### Added

- Add `electromagnetism` module exposing validated isotropic nondispersive
  Ohmic material coefficients (`OhmicMedium`, `InvalidOhmicMedium`) (#154).

## Unreleased

### Added

- Add `from_pressure_difference` (also accepting `GaugePressure`) and
  `from_absolute_pressure` on the elastic modulus role newtypes alongside
  `from_pressure`, adopting the `aequitas#230` typed pressure split (#149).

### Changed

- Advance `aequitas` from `0.11.0` to `0.12.0`. Keep `PoissonsRatio` as a
  proteus-validated wrapper over `Dimensionless` because
  `aequitas::systems::si::quantities::VolumeFraction` (`aequitas#232`) spans
  `[0, 1]` rather than the open isotropic Poisson interval `(-1, 1/2)`.

## [0.6.0] - Unreleased

### Breaking

- [minor] Isotropic elastic quantities are role newtypes over Aequitas
  `ElasticModulus`, not interchangeable `Pressure` values. `from_lame` takes
  `LameLambda` and `ShearModulus`. `from_young_poisson` takes `YoungsModulus`
  and `PoissonsRatio` (open interval `(-1, 1/2)`). `from_wave_speeds` takes
  `CompressionalWaveSpeed` and `ShearWaveSpeed`. The accessors return those
  roles. `NamedIsotropicSolid::thermal_expansion` returns
  `LinearExpansionCoefficient`, and `density_response` maps it to the
  isotropic density law `beta = -3 alpha`. `ElasticQuantity` gains
  `BulkModulus`, `PWaveModulus`, and `LinearExpansion`. Wrap a modulus at the
  boundary with `new`, `from_pressure`, or `ElasticModulus::from_unit`.
  Poisson's ratio stays a proteus newtype over untagged `Dimensionless` until
  aequitas#232. The pressure bridge still uses untagged `Pressure` until
  aequitas#230. Callers of these signatures must adopt the roles when they
  move to 0.6.0.

### Fixed

- Preserve `ThermophysicalProperties::thermal_diffusivity` across native range
  limits: return signed zero directly when `k == 0` (preventing `0 / 0 -> NaN`
  on underflowing `rho * c_p`), retain the legacy native order on the interior
  normal band, and use binary scaling with exact zero/overflow midpoint
  comparisons outside it (#147).
- Evaluate `IsotropicModuli::from_wave_speeds` positivity directly from the
  exact sign of `3 c_p^2 - 4 c_s^2` before rounding into `(lambda, mu)` and
  scale intermediate squares when they leave normal range. Attribute derived
  `mu`/`lambda` range loss in `from_young_poisson` to `YoungsModulus` or
  `PoissonsRatio`, minimally nudge rounded boundary `lambda` upward to keep
  valid states positive definite, and document `nu -> -1` conditioning (#148).
- Update `NamedIsotropicSolid::TitaniumGrade5` to ASM/MatWeb room-temperature
  values (`k = 6.7 W/(m K)`, `c_p = 526 J/(kg K)`) with datasheet citation
  (#150).

## [0.5.0] - 2026-12-14

### Breaking

- [minor] Upgrade the public providers to Aequitas 0.11 and Eunomia 0.13.
  Material APIs take and return Aequitas 0.11 quantities and are bounded by
  Eunomia 0.13 `RealField`/`NumericElement`, so callers must resolve the same
  provider versions. No Proteus source changed: the Aequitas 0.7-0.11 and
  Eunomia 0.13 breaking changes touch no item this crate uses, and all
  existing tests pass unchanged. The `mnemosyne-memory` dev-dependency moves
  to 0.11.

## [0.4.0] - 2026-12-12

### Breaking

- [major] Upgrade the public Aequitas provider from 0.5 to 0.6. Pass
  Aequitas 0.6 quantities to material APIs. (Entry added with 0.5.0; the
  0.4.0 release shipped without one.)

## [0.3.0] - 2026-11-20

### Breaking

- [major] Upgrade the public Aequitas provider from 0.4 to 0.5.
  Pass Aequitas 0.5 mass-density and thermophysical quantities to material APIs.
  See [ADR 0004](docs/adr/0004-registry-provider-release.md).

## [0.2.0] - 2026-11-20

### Breaking

- [major] Release the previous public quantity boundary against Aequitas 0.4.

## 0.1.1 — Unreleased

### Fixed

- Reject finite Lame pairs with nonpositive exact bulk even when an intermediate
  doubles beyond range. Native fused validation retains auxetic states and the
  open positive-definite boundary, including subnormal and adjacent cases.
- Recover representable Young's/bulk/P-wave moduli and Poisson ratios after
  intermediate overflow, underflow or cancellation. Keep native scalar
  arithmetic, typed nonfinite input errors and the canonical Lame pair.

- Preserve IEEE finite/infinite classification at Young and bulk overflow
  midpoints using native residual expansions and quotient correction. Exact
  bulk values just above MAX can still round to finite MAX. Add the four
  independent failures, 336 exact-rational boundary fixtures and midpoint ties.

- Avoid residual-expansion work for large moduli whose bounded native
  approximation is proven away from the overflow midpoint. Keep exact recovery
  at the boundary, ordinary entry arithmetic and the existing value/error policy.

### Verification

- Native f32/f64 range and boundary regressions, typed wave-speed consumer,
  exact-rational oracle, ordinary caller timings and sampled allocations are
  documented in `docs/verification/elastic-range.md`. Independent review and
  lifecycle acceptance remain required before merge/publication.


## Unreleased

### Added

- **Isotropic-elastic conversion contract.** `IsotropicModuli` owns the
  `(E, nu) <-> (lambda, mu) <-> (c_p, c_s)` conversion set over `T: RealField`,
  carrying the Lame pair as its single canonical state. Its validity domain is
  the positive-definite one, `mu > 0` and `K = lambda + 2mu/3 > 0`, which admits
  auxetic solids (`nu < 0`, `lambda < 0`) that a non-negative-`lambda` check
  would wrongly reject. Round trips, the `mu = E / (2(1 + nu))` and
  `K = E / (3(1 - 2nu))` closed forms, open-interval boundaries, non-finite
  input, and generic `f32`/`f64` instantiation carry executable evidence;
  round-trip tolerances are scaled by the derived cancellation condition number
  rather than a flat epsilon.

- **Named isotropic-solid catalog.** `NamedIsotropicSolid` publishes carbon
  steel, stainless steel 316L, aluminium 6061-T6, and Ti-6Al-4V with their
  elastic, thermophysical, and thermal-expansion constants. Each variant names
  one specific grade: the consumer catalogs this replaces both said "steel"
  while meaning different alloys, so entries stay grade-specific to keep that
  substitution unrepresentable.

### Changed

- **Verification:** CI now runs both shipped examples, checks the declared
  Rust 1.95 MSRV floor, and compares the public API with the change base using
  a pinned cargo-semver-checks action. Accepted ADRs now distinguish bitwise
  value evidence from unperformed release-code-generation evidence.

- **Book verification:** Hosted CI and the shared Pages build pass for both
  included material examples at PR #14; the pull-request Pages deployment is
  correctly skipped.

- **Book verification:** The two included material examples now declare their
  external crates for mdBook and run through the shared Atlas Pages package-
  staging gate with Rust 1.97.0. The three focused API fragments remain
  intentionally non-standalone.

- Add explicit `TemperatureValidity` calibration domains to temperature laws.
  Bounded laws validate the reference and every evaluation temperature and
  return a typed error instead of silently extrapolating beyond calibration
  data. The existing `TemperatureLaw::new` positive-temperature contract is
  preserved.

- Temperature-response laws now consume Aequitas `TemperatureDifference`
  values for evaluated offsets while retaining absolute thermodynamic
  temperatures for reference and evaluation states.

- Advance Aequitas to the merged photon-interaction quantity surface so
  downstream providers share one reciprocal-length, area-per-mass, and
  energy-per-area type identity.

### Fixed

- [minor] `TemperatureLaw::with_validity` rejects non-finite, non-positive, or
  reversed directly constructed calibration bounds through the new
  `TemperatureLawError::InvalidValidity` variant.
- Pin Aequitas to its merged thermal-diffusivity revision so consumers resolve
  one dimensional-type identity across the Proteus boundary.
- Advance the Aequitas pin to the merged biological-response quantity revision
  so Proteus and Asclepius share one dimensional-type identity in integrators.

### Added

- Dimensionally typed constant, linear, and quadratic temperature responses;
  independent thermophysical response composition; and a GAT-based
  temperature constitutive law with typed state/property failures.
- Validated mass-density, specific-heat-capacity, and thermal-conductivity
  properties over Aequitas quantities.
- Thermophysical property composition and the derived thermal-diffusivity law.
- GAT-based static constitutive-law evaluation, a constant-law implementation,
  zero-sized state routing, and borrowed-or-owned material identity.
