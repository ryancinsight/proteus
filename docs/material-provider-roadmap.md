# Proteus expansion: typed material state and constitutive laws

Status: proposed architecture approved for implementation, release evidence pending.
Tracks #151, #152 and #150; extends Atlas ADR 0025 subject to coordinated amendment.

## Ownership

Proteus owns shared material identity, reference datasets, provenance, condition and
composition domains, validated properties and reusable constitutive laws across
fluid, solid, gas, tissue, polymer, composite and multiphase materials. This is
not a restriction to thermophysical constants. Promote reusable domain laws when
their physical contracts and integration boundaries are demonstrated.
Aequitas owns dimensions and units; Eunomia owns scalar arithmetic. Solvers,
discretization, storage and coupling execution remain in their respective
providers. Do not create duplicate dimensions, numeric backends or solver kernels.

## Invariants

- All dimensional public data, parameters, state, coefficients and derived
  quantities use Aequitas. Dimensionless fractions also use typed quantities.
  Raw scalars are allowed only at explicitly audited numerical kernel, file or FFI
  boundaries; no raw parallel material constants or runtime unit guesses.
- Independent measurements are distinguished from derived quantities.
  Thermal diffusivity is k/(rho cp), acoustic impedance is rho c, fluid
  isentropic modulus is rho c^2, volumetric heat capacity is rho cp. Derive
  once from resolved primitives, invalidate caches on state change; don't
  enforce fluid identities on anisotropic solids or dispersive media.
- Explicit overrides survive resolution and coupling. Revalidate physical domain;
  record per-property override origin and resolved reference revision.
- Catalog selection is explicit. Unknown pressure, composition or measurement
  temperature is unknown, not zero or an assumed normal state. Frozen snapshots
  require explicit selection; temperature/pressure/composition interpolation or
  extrapolation requires a qualified law and a validity domain.
- No provenance metadata per voxel; resolve at setup or on material-state change.
  Keep typed numeric values contiguous, monomorphized, no mandatory allocation.

## Initial reference evidence ledger

Nominal whole blood: 1060 kg/m^3, 3617 J/(kg K), 0.52 W/(m K), 1584 m/s
preserve Kwavers b16c3363bc09c009b19298c25065d9d6e2d267ab. Historical CFDrs
297a10d926896674ac40f1c12fc6760d01442807 preserves 3770 and 1570 as explicit
reference alternatives. Neither is a measured coherent sample. Original Duck,
Fung and Gordon attribution remains unverified.

Blake, Petley, Deakin (2000), DOI 10.1093/oxfordjournals.bja.a013376:
3594 J/(kg K) at 43.1% packed cell volume. Do not treat Hartmann dilution as
a plasma mixture law. Treeby et al. (2011), DOI 10.1016/j.ultrasmedbio.2010.10.020,
Table 3, p. 295: at 37 C whole blood 1590 m/s (SD 2.8), 1049 kg/m^3
(SD 9.2); plasma 1553 m/s (SD 0.8), 1022 kg/m^3 (SD 2.6). Plasma thermal
inputs 3840 and 0.55 preserve Kwavers until original citations are verified;
this is a composite, not measured together. Water uses rounded engineering
inputs pending exact IAPWS-95 and conductivity release tabulations.
Generic soft tissue is a phantom. Adipose and air values remain engineering
references pending original data qualification. See https://itis.swiss/virtual-population/tissue-properties/database.

## Delivery and qualification roadmap

| Gate | Deliverable | Exit evidence |
| --- | --- | --- |
| P0 / 0.5 candidate | reference snapshots, provenance, typed override resolution | independent f32/f64 fixtures; all eight entries resolve; verify original citations and metadata; no release with provisional evidence mislabeled |
| P1 | shared derived property algebra, range-aware scalar arithmetic, fluid surface tension/vapor pressure | dimension compile-fail checks, exact rational and high-precision extreme-range oracles, ordinary-range benchmarks |
| P2 | typed condition-aware material records, uncertainty, species, composition, phase and grade, versioned datasets including solids | original source page/row, temperature/pressure/composition validity, no silent extrapolation, #150 independently qualified |
| P3 | EOS, thermal and transport laws, mixture and phase equilibrium contracts | IAPWS/NIST independent tabulations, analytic limits, mixture mass/energy conservation, continuity and derivatives |
| P4 | reusable acoustic, viscoelastic, rheological, optical, electromagnetic, electrical and radiation material response where shared | typed frequency and state, causal/passive domains as applicable, independent reference fixtures; domain owners review promotions |
| P5 | anisotropic, heterogeneous, composite and multiphase constitutive contracts | tensor invariants, rotation covariance, positive-definite domains, homogenization bounds, phase-transition conservation |
| P6 | coordinated Atlas migration and 1.0 qualification | dependency-ordered exact revision evidence, no duplicated constants, public API and reproducibility documentation, native platform tests and independent review |

P2-P5 are planning targets, not implemented APIs. Scope expands based on
scientific contract and reusable ownership, not an arbitrary material category.
Keep domain-specific closures with current owners until their migration is
qualified. No speculative stubs.

## Integration sequence and regression contract

1. Proteus provider and Atlas ADR amendment; reconcile existing solid catalog.
2. Kwavers and CFDrs: migrate all internal reference property access to typed
   provider API. Track every deliberate changed numerical default. Keep nominal
   water simulations and historical approximations as named choices. Change
   public raw constants in coordinated SemVer migration rather than inventing
   untyped aliases.
3. Harmonia: share resolved state or compare reference revision, physical state
   and override identity; reject inconsistent bindings. Helios and Ares audit.
4. Regression: perfusion-only Pennes sink 230041.2 W/m^3 (omega=0.01/s, delta T=6 K);
   legacy 239772; TOF 63.1313131313 us at 0.1 m; legacy 63.6942675159 us.
   Acoustic impedance 1679040 vs 1664200 in SI. Use independent reference
   fixtures, grid/time convergence and k-Wave parity with identical inputs.
   Include flow/advection energy conservation and spatially varying overrides.
5. Native format, clippy, no_std, docs/doctests, package checks and downstream
   builds. Measure allocation count, peak memory, throughput and build/code size
   at pinned baseline and candidate. No regression acceptance without evidence.
   Merge/publish only after review of native evidence.

## Documentation deliverables

Update README and user manual with typed examples, reference selection, units,
source ledger, overrides, supported domains, derived-versus-measured semantics,
migration table, API compatibility, native benchmarks and limitations.
Maintain an acceptance matrix linking each roadmap gate to source and tests.
