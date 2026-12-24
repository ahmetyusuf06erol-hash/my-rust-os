#[repr(C)]
pub struct PowerPlayLevel {
    /// Graphics clock speed in MHz
    gfx_mhz: u32,
    /// Memory clock speed in MHz
    mem_mhz: u32,
    /// Voltage in millivolts
    mv: u32,
    /// Selection level for this power state
    select_level: u32,
}

pub const POWERPLAY_LEVELS: &[PowerPlayLevel] = &[
    PowerPlayLevel {
        gfx_mhz: 1000,
        mem_mhz: 1000,
        mv: 800,
        select_level: 0,
    },
    PowerPlayLevel {
        gfx_mhz: 1200,
        mem_mhz: 1200,
        mv: 900,
        select_level: 1,
    },
    PowerPlayLevel {
        gfx_mhz: 1400,
        mem_mhz: 1400,
        mv: 1000,
        select_level: 2,
    },
    PowerPlayLevel {
        gfx_mhz: 1600,
        mem_mhz: 1600,
        mv: 1100,
        select_level: 3,
    },
];

impl PowerPlayLevel {
    /// Returns the graphics clock speed in MHz
    pub fn gfx_mhz(&self) -> u32 {
        self.gfx_mhz
    }

    /// Returns the memory clock speed in MHz
    pub fn mem_mhz(&self) -> u32 {
        self.mem_mhz
    }

    /// Returns the voltage in millivolts
    pub fn mv(&self) -> u32 {
        self.mv
    }

    /// Returns the selection level for this power state
    pub fn select_level(&self) -> u32 {
        self.select_level
    }
}
