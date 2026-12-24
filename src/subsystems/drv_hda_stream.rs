/// Constructs a PCM format word based on the given parameters.
///
/// # Arguments
///
/// * `rate_48k` - Whether the sample rate is 48kHz.
/// * `bits_16` - Whether the sample bits are 16.
/// * `ch` - The number of channels (must be between 1 and 16).
///
/// # Returns
///
/// A 16-bit word representing the PCM format.
///
/// # Safety
///
/// The `ch` parameter must be between 1 and 16.
pub fn pcm_format_word(rate_48k: bool, bits_16: bool, ch: u8) -> u16 {
    let mut word = 0;
    if rate_48k {
        word |= 1 << 3;
    }
    if bits_16 {
        word |= 1 << 2;
    }
    word |= (ch as u16 - 1) << 4;
    word |= 1 << 0;
    word
}

/// Checks if the given channel count is valid for a PCM format word.
///
/// # Arguments
///
/// * `ch` - The number of channels.
///
/// # Returns
///
/// `true` if the channel count is valid, `false` otherwise.
pub fn is_valid_channel_count(ch: u8) -> bool {
    ch >= 1 && ch <= 16
}

/// Constructs a PCM format word with bounds checking.
///
/// # Arguments
///
/// * `rate_48k` - Whether the sample rate is 48kHz.
/// * `bits_16` - Whether the sample bits are 16.
/// * `ch` - The number of channels (must be between 1 and 16).
///
/// # Returns
///
/// A 16-bit word representing the PCM format, or `None` if the channel count is invalid.
pub fn pcm_format_word_checked(rate_48k: bool, bits_16: bool, ch: u8) -> Option<u16> {
    if is_valid_channel_count(ch) {
        Some(pcm_format_word(rate_48k, bits_16, ch))
    } else {
        None
    }
}
