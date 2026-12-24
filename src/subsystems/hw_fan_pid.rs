/// Converts a temperature in Celsius to a PWM percentage.
///
/// # Arguments
///
/// * `temp_c` - The temperature in Celsius.
///
/// # Returns
///
/// * The corresponding PWM percentage as a `u8`.
///
/// # Examples
///
/// ```
/// assert_eq!(temp_c_to_pwm_pct(20), 0);
/// assert_eq!(temp_c_to_pwm_pct(100), 100);
/// assert_eq!(temp_c_to_pwm_pct(50), 50);
/// ```
fn temp_c_to_pwm_pct(temp_c: i16) -> u8 {
    let temp_c = temp_c.max(20).min(100);
    let range = 100 - 20;
    let pct = ((temp_c - 20) * 100) / range;
    pct as u8
}

/// Helper method to calculate the temperature difference.
///
/// # Arguments
///
/// * `current_temp` - The current temperature in Celsius.
/// * `target_temp` - The target temperature in Celsius.
///
/// # Returns
///
/// * The temperature difference as an `i16`.
fn temp_diff(current_temp: i16, target_temp: i16) -> i16 {
    current_temp - target_temp
}

/// Helper method to calculate the PWM duty cycle based on temperature difference.
///
/// # Arguments
///
/// * `temp_diff` - The temperature difference.
/// * `min_pwm` - The minimum PWM percentage.
/// * `max_pwm` - The maximum PWM percentage.
///
/// # Returns
///
/// * The PWM duty cycle as a `u8`.
fn pwm_duty_cycle(temp_diff: i16, min_pwm: u8, max_pwm: u8) -> u8 {
    if temp_diff > 0 {
        let range = max_pwm as i16 - min_pwm as i16;
        let pct = ((temp_diff * range) / 100) + min_pwm as i16;
        pct as u8
    } else {
        min_pwm
    }
}
