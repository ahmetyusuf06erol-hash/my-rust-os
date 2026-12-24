pub struct WorldClock;

impl WorldClock {
    pub const ISTANBUL: i32 = 180;
    pub const LONDON: i32 = 0;
    pub const NEW_YORK: i32 = -300;
    pub const TOKYO: i32 = 540;

    pub fn utc_offset_mins(city: &str) -> Option<i32> {
        match city {
            "Istanbul" => Some(Self::ISTANBUL),
            "London" => Some(Self::LONDON),
            "NewYork" => Some(Self::NEW_YORK),
            "Tokyo" => Some(Self::TOKYO),
            _ => None,
        }
    }

    /// Returns the UTC offset in minutes for a given city, if it exists.
    pub fn get_utc_offset(city: &str) -> Option<i32> {
        Self::utc_offset_mins(city)
    }

    /// Checks if a given city is supported by this WorldClock.
    pub fn is_city_supported(city: &str) -> bool {
        Self::utc_offset_mins(city).is_some()
    }
}
