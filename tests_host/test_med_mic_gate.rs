#[allow(warnings)]
#[path = "../src/subsystems/med_mic_gate.rs"]
mod target;

use target::NoiseGate;

#[test]
fn test_new_noise_gate() {
    let gate = NoiseGate::new(100, 2);
    assert!(gate.threshold_i16 == 100);
    assert!(gate.gain == 2);
}

#[test]
fn test_apply_gate() {
    let gate = NoiseGate::new(100, 2);
    assert!(gate.apply_gate(50) == 0);
    assert!(gate.apply_gate(150) == 300);
}

#[test]
fn test_set_threshold() {
    let mut gate = NoiseGate::new(100, 2);
    gate.set_threshold(50);
    assert!(gate.threshold_i16 == 50);
    gate.set_threshold(32767);
    assert!(gate.threshold_i16 == 32767);
    gate.set_threshold(-32768);
    assert!(gate.threshold_i16 == -32768);
}
