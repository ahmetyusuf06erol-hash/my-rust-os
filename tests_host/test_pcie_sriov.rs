#[allow(warnings)]
#[path = "../src/subsystems/pcie_sriov.rs"]
mod target;

use target::VfAllocator;

#[test]
fn test_alloc_vf() {
    let mut allocator = VfAllocator::new(4);
    assert!(allocator.alloc_vf() == Some(0));
    assert!(allocator.alloc_vf() == Some(1));
    assert!(allocator.alloc_vf() == Some(2));
    assert!(allocator.alloc_vf() == Some(3));
    assert!(allocator.alloc_vf() == None);
}

#[test]
fn test_free_vf() {
    let mut allocator = VfAllocator::new(4);
    allocator.alloc_vf();
    allocator.alloc_vf();
    allocator.free_vf(0);
    assert!(allocator.alloc_vf() == Some(0));
    allocator.free_vf(1);
    assert!(allocator.alloc_vf() == Some(1));
}

#[test]
fn test_is_vf_allocated() {
    let mut allocator = VfAllocator::new(4);
    allocator.alloc_vf();
    assert!(allocator.is_vf_allocated(0));
    assert!(!allocator.is_vf_allocated(1));
    allocator.free_vf(0);
    assert!(!allocator.is_vf_allocated(0));
}
