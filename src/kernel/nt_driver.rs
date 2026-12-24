#[derive(Copy, Clone)]
pub struct DriverObj {
    pub used: bool,
    pub id: u32,
    pub base: u64,
}

pub struct DriverRegistry {
    drivers: [DriverObj; 16],
}

impl DriverRegistry {
    pub const fn new() -> Self {
        DriverRegistry {
            drivers: [DriverObj { used: false, id: 0, base: 0 }; 16],
        }
    }

    pub fn register(&mut self, id: u32, base: u64) -> bool {
        for driver in self.drivers.iter_mut() {
            if !driver.used {
                driver.used = true;
                driver.id = id;
                driver.base = base;
                return true;
            }
        }
        false
    }

    pub fn count(&self) -> usize {
        self.drivers.iter().filter(|d| d.used).count()
    }
}
