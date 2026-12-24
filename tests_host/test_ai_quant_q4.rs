#[allow(warnings)]
#[path = "../src/subsystems/ai_quant_q4.rs"]
mod target;

#[test]
fn test_q4_block_bytes() {
    assert!(target::q4_block_bytes(0) == 0);
    assert!(target::q4_block_bytes(1) == 4);
    assert!(target::q4_block_bytes(3) == 4);
    assert!(target::q4_block_bytes(4) == 4);
    assert!(target::q4_block_bytes(5) == 8);
}

#[test]
fn test_q8_block_bytes() {
    assert!(target::q8_block_bytes(0) == 0);
    assert!(target::q8_block_bytes(1) == 8);
    assert!(target::q8_block_bytes(7) == 8);
    assert!(target::q8_block_bytes(8) == 8);
    assert!(target::q8_block_bytes(9) == 16);
}

#[test]
fn test_compression_ratio_x10() {
    assert!(target::compression_ratio_x10(1) == 5);
    assert!(target::compression_ratio_x10(2) == 5);
    assert!(target::compression_ratio_x10(3) == 5);
    assert!(target::compression_ratio_x10(4) == 5);
    assert!(target::compression_ratio_x10(5) == 10);
}
