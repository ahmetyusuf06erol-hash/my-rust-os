pub const STATUS_SUCCESS: i32 = 0;
pub const STATUS_UNSUCCESSFUL: i32 = -1073741823;

#[derive(Copy, Clone)]
pub struct WdmDriver {
    pub loaded: bool,
    pub vendor_id: u16,
    pub device_id: u16,
    pub entry_rva: u32,
}

pub struct WdmManager {
    drivers: [WdmDriver; 16],
}

impl WdmManager {
    pub const fn new() -> Self {
        WdmManager {
            drivers: [WdmDriver {
                loaded: false,
                vendor_id: 0,
                device_id: 0,
                entry_rva: 0,
            }; 16],
        }
    }

    pub fn register_sys(&mut self, vendor: u16, dev: u16, entry: u32) -> bool {
        for driver in self.drivers.iter_mut() {
            if !driver.loaded {
                driver.loaded = true;
                driver.vendor_id = vendor;
                driver.device_id = dev;
                driver.entry_rva = entry;
                return true;
            }
        }
        false
    }

    pub fn find_for_pci(&self, vendor: u16, dev: u16) -> Option<WdmDriver> {
        for driver in self.drivers.iter() {
            if driver.loaded && driver.vendor_id == vendor && driver.device_id == dev {
                return Some(*driver);
            }
        }
        None
    }
}
