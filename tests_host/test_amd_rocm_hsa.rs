#[allow(warnings)]
#[path = "../src/subsystems/amd_rocm_hsa.rs"]
mod target;

use target::*;

#[test]
fn test_is_kernel_dispatch_packet() {
    assert!(is_kernel_dispatch_packet(HSA_PACKET_KERNEL_DISPATCH));
    assert!(!is_kernel_dispatch_packet(HSA_PACKET_KERNEL_DISPATCH_WAVEFRONT_SIZE));
    assert!(!is_kernel_dispatch_packet(HSA_PACKET_KERNEL_DISPATCH_BARRIER_AND));
}

#[test]
fn test_is_kernel_dispatch_barrier_packet() {
    assert!(!is_kernel_dispatch_barrier_packet(HSA_PACKET_KERNEL_DISPATCH));
    assert!(!is_kernel_dispatch_barrier_packet(HSA_PACKET_KERNEL_DISPATCH_WAVEFRONT_SIZE));
    assert!(is_kernel_dispatch_barrier_packet(HSA_PACKET_KERNEL_DISPATCH_BARRIER_AND));
}
