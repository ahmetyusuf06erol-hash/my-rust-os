#[derive(Copy, Clone)]
pub struct PkgEntry {
    pub installed: bool,
    pub id: u32,
    pub version: u16,
}

pub struct PkgDb {
    pkgs: [PkgEntry; 16],
}

impl PkgDb {
    pub const fn new() -> Self {
        PkgDb {
            pkgs: [PkgEntry { installed: false, id: 0, version: 0 }; 16],
        }
    }

    pub fn install(&mut self, id: u32, version: u16) -> bool {
        for pkg in self.pkgs.iter_mut() {
            if !pkg.installed && pkg.id == 0 {
                *pkg = PkgEntry { installed: true, id, version };
                return true;
            }
        }
        false
    }

    pub fn is_installed(&self, id: u32) -> bool {
        self.pkgs.iter().any(|pkg| pkg.installed && pkg.id == id)
    }
}
