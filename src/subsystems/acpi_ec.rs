const OBF: u8 = 0x01;
const IBF: u8 = 0x02;
const CMD: u8 = 0x04;
const BURST: u8 = 0x08;
const SCI_EVT: u8 = 0x10;

/// Checks if the Output Buffer Full (OBF) bit is set in the status.
fn is_obf(status: u8) -> bool {
    status & OBF != 0
}

/// Checks if the Input Buffer Full (IBF) bit is set in the status.
fn is_ibf(status: u8) -> bool {
    status & IBF != 0
}

/// Checks if the Command bit is set in the status.
fn is_cmd(status: u8) -> bool {
    status & CMD != 0
}

/// Checks if the Burst bit is set in the status.
fn is_burst(status: u8) -> bool {
    status & BURST != 0
}

/// Checks if the SCI Event bit is set in the status.
fn is_sci_event(status: u8) -> bool {
    status & SCI_EVT != 0
}
