# Proteus

[Read the user manual](https://ryancinsight.github.io/proteus/) for concepts and
examples, or start with the
[Constant Material example](https://ryancinsight.github.io/proteus/examples/constant_material.html).

Proteus is the Atlas owner for shared material properties and constitutive-law
contracts. Phase 1 provides validated isotropic thermophysical properties and
statically dispatched constant, linear, and quadratic temperature response.
Phase 2 adds the isotropic linear-elastic conversion contract and the named
isotropic-solid catalog. Lamé's first parameter, the shear, Young's, bulk and
P-wave moduli, Poisson's ratio, and the two wave speeds are distinct
transparent roles, so one cannot be passed where another is required. The
catalog's linear expansion coefficient is likewise distinct from a
temperature-response coefficient; its density response applies the isotropic
factor `-3 alpha`.

The name refers to Proteus, the shape-changing Greek sea god.

## Material provider expansion

See the [typed material and constitutive-law roadmap](docs/material-provider-roadmap.md)
for reference selection, provenance, overrides, derived properties, source
qualification, and the planned expansion across fluids, tissues, solids and
multiphase materials. The initial `reference` module provides explicit frozen
reference snapshots, generic typed resolution and shared acoustic impedance.
Provisional reference evidence is labeled; it is not a patient-specific model.

## Boundary

Proteus owns:

- material-property validity boundaries;
- cohesive material property bundles;
- named material composition;
- dimensionally typed temperature-response strategies;
- statically dispatched constitutive-law evaluation;
- the isotropic-elastic `(E, nu) <-> (lambda, mu) <-> (c_p, c_s)` conversion
  contract and its positive-definite validity domain;
- the named isotropic-solid catalog.

Aequitas owns dimensions and units. Eunomia owns scalar representations.
Kwavers retains acoustic attenuation ([`power_law.rs`](https://github.com/ryancinsight/kwavers/blob/34fa3f47ae07e28d433b10a22c746f2c982e042e/crates/kwavers-medium/src/absorption/power_law.rs)),
optical response ([`optical.rs`](https://github.com/ryancinsight/kwavers/blob/34fa3f47ae07e28d433b10a22c746f2c982e042e/crates/kwavers-medium/src/optical.rs)), and perfusion
([`bioheat.rs:76-81`](https://github.com/ryancinsight/kwavers/blob/34fa3f47ae07e28d433b10a22c746f2c982e042e/crates/kwavers-physics/src/thermal/diffusion/bioheat.rs#L76-L81)); `CFDrs` retains fluid rheology
([`casson.rs`](https://github.com/ryancinsight/CFDrs/blob/b76f00a72132087e6805516cac1b5c4a7c7e2ae3/crates/cfd-core/src/physics/fluid/non_newtonian/casson.rs)); Helios retains photon
interaction ([`compton.rs`](https://github.com/ryancinsight/helios/blob/ea487343c0ada745402dec54e195d1a28f5acd30/crates/helios-physics/src/compton.rs)) and CT calibration
([`ct_calibration.rs`](https://github.com/ryancinsight/helios/blob/ea487343c0ada745402dec54e195d1a28f5acd30/crates/helios-physics/src/ct_calibration.rs)). Proteus does not duplicate those domain laws.

Elastic *state* is a material property and lives here; elastic *operators* do
not. Solid kinematics, stress divergence, balance equations, and contact stay
with their consumers pending the Ares promotion trigger recorded in the Atlas
stack map.

## `CFDrs` closure families

- fluid rheology ([casson.rs](https://github.com/ryancinsight/CFDrs/blob/b76f00a72132087e6805516cac1b5c4a7c7e2ae3/crates/cfd-core/src/physics/fluid/non_newtonian/casson.rs))
- turbulence closure ([constants.rs](https://github.com/ryancinsight/CFDrs/blob/b76f00a72132087e6805516cac1b5c4a7c7e2ae3/crates/cfd-2d/src/physics/turbulence/constants.rs))
- cavitation closure ([cavitation.rs](https://github.com/ryancinsight/CFDrs/blob/b76f00a72132087e6805516cac1b5c4a7c7e2ae3/crates/cfd-3d/src/cavitation.rs))

## Example

```rust
use aequitas::systems::si::quantities::{
    MassDensity as DensityQuantity,
    SpecificHeatCapacity as HeatCapacityQuantity,
    ThermalConductivity as ConductivityQuantity,
};
use proteus::{
    ConstantLaw, MassDensity, Material, NoState, SpecificHeatCapacity,
    ThermalConductivity, ThermophysicalProperties,
};

let properties = ThermophysicalProperties::new(
    MassDensity::new(DensityQuantity::from_base(1_000.0_f64))?,
    SpecificHeatCapacity::new(HeatCapacityQuantity::from_base(4_000.0_f64))?,
    ThermalConductivity::new(ConductivityQuantity::from_base(0.6_f64))?,
)?;
let fixture = Material::borrowed("arithmetic fixture", ConstantLaw::new(properties));
let evaluated = match fixture.properties(NoState) {
    Ok(properties) => properties,
    Err(never) => match never {},
};

assert_eq!(evaluated.thermal_diffusivity().into_base(), 1.5e-7);
# Ok::<(), proteus::InvalidProperty<f64>>(())
```

## Architecture

```text
src/
├── elastic/
│   ├── moduli.rs         # (E, nu) <-> (lambda, mu) <-> (c_p, c_s) contract
│   ├── role.rs           # modulus, Poisson-ratio, and wave-speed roles
│   ├── expansion.rs      # linear-expansion coefficient and density response
│   ├── catalog.rs        # named isotropic solids + cohesive solid bundle
│   └── error.rs          # typed elastic validity failure
├── constitutive/
│   ├── contract.rs       # GAT-based static constitutive seam
│   ├── constant.rs       # constant law and zero-sized state
│   └── temperature/
│       ├── response.rs   # constant/linear/quadratic response strategies
│       ├── law.rs        # independent thermophysical response composition
│       └── error.rs      # typed coefficient/state/property failures
├── material/
│   └── model.rs          # Cow-backed material identity + law
├── property/
│   ├── density.rs        # mass-density validity boundary
│   ├── heat_capacity.rs  # heat-capacity validity boundary
│   ├── conductivity.rs   # conductivity validity boundary
│   ├── error.rs          # typed validation failure
│   └── validation.rs     # canonical scalar predicates
└── thermophysical/
    └── model.rs          # property bundle and diffusivity law
```

`lib.rs` and every `mod.rs` are manifests. Property newtypes are transparent
over Aequitas quantities. `ConstitutiveLaw` uses a generic associated state
family so state-dependent implementations can borrow solver state. `ConstantLaw`
uses the zero-sized `NoState`. `Material` uses `Cow<str>` so static catalogs
borrow names and runtime materials own names through one API.

`TemperatureLaw` borrows the current Aequitas thermodynamic temperature through
its GAT state. First- and second-order coefficients retain K⁻¹ and K⁻²
dimensions, respectively. Independent response types monomorphize density,
heat-capacity, and conductivity behavior without runtime dispatch; invariant
properties use the zero-sized `ConstantResponse`. `TemperatureLaw::new` uses
the positive-temperature domain. A calibrated law uses
`TemperatureValidity::bounded(minimum, maximum)` with
`TemperatureLaw::with_validity`; both bounds are inclusive and every
evaluation outside them returns `TemperatureLawError::OutsideValidityDomain`.
Directly constructed bounds are checked by `with_validity`, which returns
`TemperatureLawError::InvalidValidity` with the rejected bounds when they are
non-finite, non-positive, or reversed.

## Mathematical evidence

For density `rho > 0`, specific heat `c_p > 0`, and conductivity `k >= 0`,

`alpha = k / (rho c_p)`.

The denominator is positive, so `alpha >= 0`. Aequitas dimensional algebra
reduces the result to `L^2/T`. Property tests cover positivity and linear
conductivity scaling; generic tests instantiate `f32` and `f64`; the codegen
fixture compares the typed and raw expressions bit-for-bit.

The boundary decisions, consumer overlap, proof obligations, and rejected
alternatives are recorded in
[ADR 0001](docs/adr/0001-thermophysical-material-boundary.md) and
[ADR 0002](docs/adr/0002-temperature-response-law.md).

## Verification

```text
cargo fmt --check
cargo check --locked --no-default-features
cargo clippy --locked --all-targets --all-features -- -D warnings
cargo nextest run --locked --all-features
cargo test --locked --doc --all-features
cargo doc --locked --no-deps --all-features
cargo run --locked --example constant_material
cargo deny check
```

### Pre-push hook

Install the hooks once per clone:

```sh
git config core.hooksPath .githooks
```

Git never applies tracked hooks on its own, so this is a one-time step per
clone. The `pre-push` hook runs `scripts/lockfile.py --check`, which is the
same check CI runs. It matters most when working inside the Atlas stack: the
stack's `[patch]` overlay makes cargo resolve first-party dependencies to
local paths and write a `Cargo.lock` with every `source = "git+..."` line
stripped. That lock resolves fine under the overlay and fails every
`--locked` job in CI, so without the hook the corruption is invisible until a
runner reports it. Repair with `python3 scripts/lockfile.py --regenerate`.

## License

Licensed under either the MIT License or Apache License 2.0.
