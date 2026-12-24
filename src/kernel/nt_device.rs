#[derive(Copy, Clone, PartialEq, Eq)]
pub enum DevType {
    Disk,
    Network,
    Display,
    Keyboard,
    Mouse,
}

#[derive(Copy, Clone)]
pub struct DeviceObj {
    pub used: bool,
    pub id: u32,
    pub kind: DevType,
}

pub struct DeviceTable {
    devs: [DeviceObj; 16],
}

impl DeviceTable {
    pub const fn new() -> Self {
        DeviceTable {
            devs: [DeviceObj { used: false, id: 0, kind: DevType::Disk }; 16],
        }
    }

    pub fn attach(&mut self, id: u32, kind: DevType) -> bool {
        for dev in self.devs.iter_mut() {
            if !dev.used && dev.id == 0 {
                dev.used = true;
                dev.id = id;
                dev.kind = kind;
                return true;
            }
        }
        false
    }
}
