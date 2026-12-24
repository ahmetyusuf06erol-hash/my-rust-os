#[allow(warnings)]
#[path = "../src/subsystems/mm_slab.rs"]
mod target;

#[test]
fn test_slab_size_class() {
    assert!(target::slab_size_class(32) == 0);
    assert!(target::slab_size_class(64) == 1);
    assert!(target::slab_size_class(128) == 2);
    assert!(target::slab_size_class(256) == 3);
    assert!(target::slab_size_class(512) == 4);
    assert!(target::slab_size_class(1024) == 5);
    assert!(target::slab_size_class(2048) == 6);
    assert!(target::slab_size_class(4096) == 7);
}

#[test]
fn test_slots_per_class() {
    assert!(target::slots_per_class(0) == 1);
    assert!(target::slots_per_class(1) == 2);
    assert!(target::slots_per_class(2) == 4);
    assert!(target::slots_per_class(3) == 8);
    assert!(target::slots_per_class(4) == 16);
    assert!(target::slots_per_class(5) == 32);
    assert!(target::slots_per_class(6) == 64);
    assert!(target::slots_per_class(7) == 128);
}

#[test]
fn test_slot_size_for_class() {
    assert!(target::slot_size_for_class(0) == 32);
    assert!(target::slot_size_for_class(1) == 64);
    assert!(target::slot_size_for_class(2) == 128);
    assert!(target::slot_size_for_class(3) == 256);
    assert!(target::slot_size_for_class(4) == 512);
    assert!(target::slot_size_for_class(5) == 1024);
    assert!(target::slot_size_for_class(6) == 2048);
    assert!(target::slot_size_for_class(7) == 4096);
}

#[test]
fn test_try_slab_size_class() {
    assert!(target::try_slab_size_class(32) == Some(0));
    assert!(target::try_slab_size_class(64) == Some(1));
    assert!(target::try_slab_size_class(128) == Some(2));
    assert!(target::try_slab_size_class(256) == Some(3));
    assert!(target::try_slab_size_class(512) == Some(4));
    assert!(target::try_slab_size_class(1024) == Some(5));
    assert!(target::try_slab_size_class(2048) == Some(6));
    assert!(target::try_slab_size_class(4096) == Some(7));
    assert!(target::try_slab_size_class(8192) == None);
}
