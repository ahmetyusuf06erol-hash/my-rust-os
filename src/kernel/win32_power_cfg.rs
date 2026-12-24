#[derive(Copy, Clone, PartialEq, Eq)]
pub enum PowerPlan {
    PowerSaver,
    Balanced,
    HighPerformance,
}

impl PowerPlan {
    pub const fn cpu_min_pct(p: PowerPlan) -> u8 {
        match p {
            PowerPlan::PowerSaver => 10,
            PowerPlan::Balanced => 20,
            PowerPlan::HighPerformance => 50,
        }
    }

    pub const fn cpu_max_pct(p: PowerPlan) -> u8 {
        match p {
            PowerPlan::PowerSaver => 80,
            PowerPlan::Balanced => 90,
            PowerPlan::HighPerformance => 100,
        }
    }
}
