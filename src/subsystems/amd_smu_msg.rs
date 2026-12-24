/// Constants for SMU messages.
pub const SMU_MSG_GET_CURRENT_CLOCKS: u32 = 0x00000001;
pub const SMU_MSG_SET_CLOCKS: u32 = 0x00000002;
pub const SMU_MSG_GET_CURRENT_POWER: u32 = 0x00000003;
pub const SMU_MSG_SET_POWER_CAP: u32 = 0x00000004;

pub const SMU_MSG_GET_FAN_SPEED: u32 = 0x00000005;
pub const SMU_MSG_SET_FAN_SPEED: u32 = 0x00000006;

pub const SMU_MSG_GET_TEMP: u32 = 0x00000007;

pub const SMU_MSG_GET_FAN_CURVE: u32 = 0x00000008;
pub const SMU_MSG_SET_FAN_CURVE: u32 = 0x00000009;

/// Constants for SMU fan curve.
pub const SMU_FAN_CURVE_TEMP_MIN: u32 = 0x00000000;
pub const SMU_FAN_CURVE_TEMP_MAX: u32 = 0x000000FF;

pub const SMU_FAN_CURVE_FAN_MIN: u32 = 0x00000000;
pub const SMU_FAN_CURVE_FAN_MAX: u32 = 0x000000FF;

/// Converts temperature to fan speed percentage.
///
/// # Arguments
///
/// * `temp` - Temperature in degrees Celsius.
///
/// # Returns
///
/// * `u8` - Fan speed percentage.
pub fn temp_to_fan_pct(temp: u32) -> u8 {
    if temp < SMU_FAN_CURVE_TEMP_MIN {
        return SMU_FAN_CURVE_FAN_MIN as u8;
    } else if temp > SMU_FAN_CURVE_TEMP_MAX {
        return SMU_FAN_CURVE_FAN_MAX as u8;
    }

    let range = SMU_FAN_CURVE_TEMP_MAX - SMU_FAN_CURVE_TEMP_MIN;
    let fan_range = SMU_FAN_CURVE_FAN_MAX - SMU_FAN_CURVE_FAN_MIN;
    let fan_pct = ((temp - SMU_FAN_CURVE_TEMP_MIN) * fan_range) / range + SMU_FAN_CURVE_FAN_MIN;

    fan_pct as u8
}

/// Converts fan speed percentage to temperature.
///
/// # Arguments
///
/// * `fan_pct` - Fan speed percentage.
///
/// # Returns
///
/// * `u32` - Temperature in degrees Celsius.
pub fn fan_pct_to_temp(fan_pct: u8) -> u32 {
    if fan_pct < SMU_FAN_CURVE_FAN_MIN as u8 {
        return SMU_FAN_CURVE_TEMP_MIN;
    } else if fan_pct > SMU_FAN_CURVE_FAN_MAX as u8 {
        return SMU_FAN_CURVE_TEMP_MAX;
    }

    let range = SMU_FAN_CURVE_TEMP_MAX - SMU_FAN_CURVE_TEMP_MIN;
    let fan_range = SMU_FAN_CURVE_FAN_MAX - SMU_FAN_CURVE_FAN_MIN;
    let temp = ((fan_pct as u32 - SMU_FAN_CURVE_FAN_MIN) * range) / fan_range + SMU_FAN_CURVE_TEMP_MIN;

    temp
}

/// Checks if a temperature is within the valid range for the fan curve.
///
/// # Arguments
///
/// * `temp` - Temperature in degrees Celsius.
///
/// # Returns
///
/// * `bool` - `true` if the temperature is within the valid range, `false` otherwise.
pub fn is_temp_valid_for_fan_curve(temp: u32) -> bool {
    temp >= SMU_FAN_CURVE_TEMP_MIN && temp <= SMU_FAN_CURVE_TEMP_MAX
}
