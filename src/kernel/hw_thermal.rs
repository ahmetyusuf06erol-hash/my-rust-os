#[derive(Copy, Clone)]
pub struct ThermalZone {
    pub temp_c: i16,
    pub crit_c: i16,
}

impl ThermalZone {
    pub const fn new(temp_c: i16, crit_c: i16) -> Self {
        ThermalZone { temp_c, crit_c }
    }

    pub const fn is_overheating(&self) -> bool {
        self.temp_c > self.crit_c
    }
}
