//! Representation and allocation invariants.
//!
//! Allocation windows count allocations made by the calling thread only. A
//! process-wide counter is invalid here: libtest runs the test body on a
//! spawned thread while its main thread keeps inserting the running test into
//! its bookkeeping collections, so a process-wide window occasionally absorbs
//! those allocations and fails for reasons unrelated to the code under test.

use core::mem::{align_of, size_of};

use aequitas::systems::si::quantities::{
    Dimensionless, ElasticModulus, MassDensity as DensityQuantity, ReciprocalTemperature,
    SpecificHeatCapacity as HeatCapacityQuantity, ThermalConductivity as ConductivityQuantity,
    Velocity,
};
use mnemosyne::counting::{AllocationDelta, CountingAllocator};
use proteus::{
    BulkModulus, CompressionalWaveSpeed, ConstantLaw, IsotropicModuli, LameLambda,
    LinearExpansionCoefficient, MassDensity, Material, NoState, PWaveModulus, PoissonsRatio,
    ShearModulus, ShearWaveSpeed, SpecificHeatCapacity, ThermalConductivity, YoungsModulus,
};

mod common;

#[global_allocator]
static ALLOCATOR: CountingAllocator<std::alloc::System> =
    CountingAllocator::new(std::alloc::System);

#[test]
fn property_newtypes_are_transparent_over_their_quantities() {
    assert_eq!(
        size_of::<MassDensity<f64>>(),
        size_of::<DensityQuantity<f64>>()
    );
    assert_eq!(
        align_of::<MassDensity<f64>>(),
        align_of::<DensityQuantity<f64>>()
    );
    assert_eq!(
        size_of::<SpecificHeatCapacity<f32>>(),
        size_of::<HeatCapacityQuantity<f32>>()
    );
    assert_eq!(
        size_of::<ThermalConductivity<f64>>(),
        size_of::<ConductivityQuantity<f64>>()
    );
    assert_eq!(
        size_of::<LameLambda<f64>>(),
        size_of::<ElasticModulus<f64>>()
    );
    assert_eq!(
        align_of::<LameLambda<f64>>(),
        align_of::<ElasticModulus<f64>>()
    );
    assert_eq!(
        size_of::<ShearModulus<f32>>(),
        size_of::<ElasticModulus<f32>>()
    );
    assert_eq!(
        size_of::<YoungsModulus<f64>>(),
        size_of::<ElasticModulus<f64>>()
    );
    assert_eq!(
        size_of::<BulkModulus<f64>>(),
        size_of::<ElasticModulus<f64>>()
    );
    assert_eq!(
        size_of::<PWaveModulus<f64>>(),
        size_of::<ElasticModulus<f64>>()
    );
    assert_eq!(
        size_of::<PoissonsRatio<f64>>(),
        size_of::<Dimensionless<f64>>()
    );
    assert_eq!(
        size_of::<CompressionalWaveSpeed<f64>>(),
        size_of::<Velocity<f64>>()
    );
    assert_eq!(size_of::<ShearWaveSpeed<f32>>(), size_of::<Velocity<f32>>());
    assert_eq!(
        size_of::<LinearExpansionCoefficient<f64>>(),
        size_of::<ReciprocalTemperature<f64>>()
    );
    assert_eq!(size_of::<IsotropicModuli<f64>>(), 2 * size_of::<f64>());
}

#[test]
fn borrowed_material_construction_and_evaluation_allocate_nothing() {
    let properties = common::reference::<f64>();

    let (evaluated, change) = mnemosyne::counting::measure(|| {
        let material = Material::borrowed("reference", ConstantLaw::new(properties));
        material.properties(NoState).expect("infallible")
    });

    assert_eq!(evaluated, properties);
    assert_eq!(change, AllocationDelta::default());
}
