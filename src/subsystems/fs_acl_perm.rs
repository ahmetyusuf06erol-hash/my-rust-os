use core::mem::size_of;

/// Represents file permissions with owner UID and mode.
pub struct FilePermissions {
    /// UID of the file owner.
    pub owner_uid: u32,
    /// Mode of the file permissions.
    pub mode: u32,
}

impl FilePermissions {
    /// Creates a new `FilePermissions` instance.
    pub fn new(owner_uid: u32, mode: u32) -> Self {
        FilePermissions { owner_uid, mode }
    }

    /// Checks if the given UID can read the file.
    pub fn can_read(&self, uid: u32) -> bool {
        uid == self.owner_uid || self.mode & 0o400 != 0
    }

    /// Checks if the given UID can write to the file.
    pub fn can_write(&self, uid: u32) -> bool {
        uid == self.owner_uid || self.mode & 0o200 != 0
    }

    /// Checks if the given UID can execute the file.
    pub fn can_exec(&self, uid: u32) -> bool {
        uid == self.owner_uid || self.mode & 0o100 != 0
    }
}

fn main() {
    let file = FilePermissions::new(1000, 0o755);
    assert!(file.can_read(1000));
    assert!(file.can_write(1000));
    assert!(file.can_exec(1000));
    assert!(file.can_read(1001));
    assert!(!file.can_write(1001));
    assert!(file.can_exec(1001));
}
