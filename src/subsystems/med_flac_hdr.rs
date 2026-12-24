use core::slice;

/// Checks if the provided data slice starts with the FLAC header.
///
/// # Arguments
///
/// * `data` - A slice of bytes to be checked.
///
/// # Returns
///
/// * `true` if the data starts with the FLAC header, `false` otherwise.
pub fn is_flac(data: &[u8]) -> bool {
    data.len() >= 4 && &data[0..4] == b"FLAC"
}

/// Extracts the sample rate from a FLAC header.
///
/// # Arguments
///
/// * `data` - A slice of bytes representing the FLAC header.
///
/// # Returns
///
/// * The sample rate if the data is a valid FLAC header, `None` otherwise.
pub fn extract_sample_rate(data: &[u8]) -> Option<u32> {
    if data.len() >= 18 {
        let sample_rate_bits = (data[10] & 0x0F) as u32;
        match sample_rate_bits {
            0 => Some(96000),
            1 => Some(88200),
            2 => Some(64000),
            3 => Some(48000),
            4 => Some(44100),
            5 => Some(32000),
            6 => Some(24000),
            7 => Some(22050),
            8 => Some(16000),
            9 => Some(12000),
            10 => Some(11025),
            11 => Some(8000),
            12 => Some(7350),
            13 => Some(0),
            14 => Some(0),
            15 => Some(0),
            _ => None,
        }
    } else {
        None
    }
}

/// Extracts the number of channels from a FLAC header.
///
/// # Arguments
///
/// * `data` - A slice of bytes representing the FLAC header.
///
/// # Returns
///
/// * The number of channels if the data is a valid FLAC header, `None` otherwise.
pub fn extract_channels(data: &[u8]) -> Option<u8> {
    if data.len() >= 18 {
        let channels_bits = (data[10] >> 4) & 0x03;
        match channels_bits {
            0 => Some(2),
            1 => Some(1),
            2 => Some(2),
            3 => Some(2),
            _ => None,
        }
    } else {
        None
    }
}
