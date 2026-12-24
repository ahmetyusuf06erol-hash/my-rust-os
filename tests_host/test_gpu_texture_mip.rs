#[allow(warnings)]
#[path = "../src/subsystems/gpu_texture_mip.rs"]
mod target;

use target::{mip_count, mip_dim, rgba8_mip_bytes};

#[test]
fn test_mip_count() {
    assert!(mip_count(1, 1) == 1);
    assert!(mip_count(2, 2) == 2);
    assert!(mip_count(4, 4) == 3);
    assert!(mip_count(8, 8) == 4);
    assert!(mip_count(16, 16) == 5);
}

#[test]
fn test_mip_dim() {
    assert!(mip_dim(1024, 0) == (1024, 1024));
    assert!(mip_dim(1024, 1) == (512, 512));
    assert!(mip_dim(1024, 2) == (256, 256));
    assert!(mip_dim(1024, 3) == (128, 128));
    assert!(mip_dim(1024, 4) == (64, 64));
}

#[test]
fn test_rgba8_mip_bytes() {
    assert!(rgba8_mip_bytes(1024, 1024, 0) == 1024 * 1024 * 4);
    assert!(rgba8_mip_bytes(1024, 1024, 1) == 512 * 512 * 4);
    assert!(rgba8_mip_bytes(1024, 1024, 2) == 256 * 256 * 4);
    assert!(rgba8_mip_bytes(1024, 1024, 3) == 128 * 128 * 4);
    assert!(rgba8_mip_bytes(1024, 1024, 4) == 64 * 64 * 4);
}
