#[allow(warnings)]
#[path = "../src/subsystems/med_midi.rs"]
mod target;

#[test]
fn test_decode_midi_status_byte() {
    assert!(target::decode_midi_status_byte(0x80) == Some((0x00, false)));
    assert!(target::decode_midi_status_byte(0x90) == Some((0x00, true)));
    assert!(target::decode_midi_status_byte(0xB0) == Some((0x00, true)));
    assert!(target::decode_midi_status_byte(0x81) == Some((0x01, false)));
    assert!(target::decode_midi_status_byte(0x9F) == Some((0x0F, true)));
    assert!(target::decode_midi_status_byte(0x7F) == None);
}

#[test]
fn test_is_midi_note_message() {
    assert!(target::is_midi_note_message(0x80) == true);
    assert!(target::is_midi_note_message(0x90) == true);
    assert!(target::is_midi_note_message(0xB0) == false);
    assert!(target::is_midi_note_message(0x8F) == true);
    assert!(target::is_midi_note_message(0x7F) == false);
}

#[test]
fn test_is_midi_control_change_message() {
    assert!(target::is_midi_control_change_message(0x80) == false);
    assert!(target::is_midi_control_change_message(0x90) == false);
    assert!(target::is_midi_control_change_message(0xB0) == true);
    assert!(target::is_midi_control_change_message(0xBF) == true);
    assert!(target::is_midi_control_change_message(0x7F) == false);
}
