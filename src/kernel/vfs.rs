#[derive(Copy, Clone, PartialEq, Eq)]
pub enum FsType {
    Fat32,
    RamFs,
}

#[derive(Copy, Clone)]
pub struct MountPoint {
    pub drive: u8,
    pub fs_type: FsType,
    pub label: [u8; 12],
}

pub struct VfsTable {
    pub mounts: [Option<MountPoint>; 8],
}

impl VfsTable {
    pub const fn default_mounts() -> Self {
        VfsTable {
            mounts: [
                Some(MountPoint {
                    drive: b'C',
                    fs_type: FsType::Fat32,
                    label: *b"AURORAOS    ",
                }),
                Some(MountPoint {
                    drive: b'Z',
                    fs_type: FsType::RamFs,
                    label: *b"RAMDISK     ",
                }),
                None,
                None,
                None,
                None,
                None,
                None,
            ],
        }
    }

    pub fn resolve_drive(&self, path: &str) -> Option<&MountPoint> {
        let drive = path.as_bytes().first()?.to_ascii_uppercase();
        self.mounts
            .iter()
            .filter_map(|mp| mp.as_ref())
            .find(|mp| mp.drive == drive)
    }
}
