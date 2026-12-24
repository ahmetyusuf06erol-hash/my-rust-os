#[allow(warnings)]
#[path = "../src/subsystems/intel_level0.rs"]
mod target;

use target::ComputeEngineDescriptor;

#[test]
fn test_compute_engine_descriptor_new() {
    let descriptor = ComputeEngineDescriptor::new(16, 2, 8);
    assert!(descriptor.eu_count == 16);
    assert!(descriptor.subslice_count == 2);
    assert!(descriptor.simd_width == 8);
}

#[test]
fn test_compute_engine_descriptor_total_threads() {
    let descriptor = ComputeEngineDescriptor::new(16, 2, 8);
    assert!(descriptor.total_threads() == 16 * 2 * 8);
}

#[test]
fn test_compute_engine_descriptor_is_valid() {
    let descriptor = ComputeEngineDescriptor::new(16, 2, 8);
    assert!(descriptor.is_valid());
}
