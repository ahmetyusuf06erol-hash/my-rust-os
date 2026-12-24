/// Represents different power profiles for the system.
pub enum Profile {
    Eco,
    Balanced,
    Turbo,
}

/// Chooses the appropriate power profile based on temperature and load percentage.
///
/// # Arguments
///
/// * `temp_c` - The current temperature in Celsius.
/// * `load_pct` - The current load percentage.
///
/// # Returns
///
/// * `Profile` - The recommended power profile.
pub fn choose_profile(temp_c: u8, load_pct: u8) -> Profile {
    if temp_c > 80 || load_pct > 80 {
        Profile::Eco
    } else if temp_c > 60 || load_pct > 60 {
        Profile::Balanced
    } else {
        Profile::Turbo
    }
}

/// Converts a temperature in Celsius to a load percentage.
///
/// # Arguments
///
/// * `temp_c` - The temperature in Celsius.
///
/// # Returns
///
/// * `u8` - The load percentage.
pub fn temp_to_load(temp_c: u8) -> u8 {
    if temp_c > 80 {
        100
    } else if temp_c > 60 {
        80
    } else if temp_c > 40 {
        60
    } else {
        40
    }
}

/// Converts a load percentage to a temperature in Celsius.
///
/// # Arguments
///
/// * `load_pct` - The load percentage.
///
/// # Returns
///
/// * `u8` - The temperature in Celsius.
pub fn load_to_temp(load_pct: u8) -> u8 {
    if load_pct > 80 {
        85
    } else if load_pct > 60 {
        75
    } else if load_pct > 40 {
        65
    } else {
        55
    }
}
