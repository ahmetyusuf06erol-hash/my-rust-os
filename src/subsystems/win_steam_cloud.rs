use core::fmt;

#[repr(C)]
pub struct SteamCloudSaveMetadata {
    app_id: u32,
    file_hash: u64,
    local_ver: u32,
    cloud_ver: u32,
    needs_upload: bool,
}

impl SteamCloudSaveMetadata {
    /// Creates a new `SteamCloudSaveMetadata` instance.
    pub fn new(app_id: u32, file_hash: u64, local_ver: u32, cloud_ver: u32, needs_upload: bool) -> Self {
        Self {
            app_id,
            file_hash,
            local_ver,
            cloud_ver,
            needs_upload,
        }
    }

    /// Checks if the local version is newer than the cloud version.
    pub fn is_local_newer(&self) -> bool {
        self.local_ver > self.cloud_ver
    }

    /// Checks if the cloud version is newer than the local version.
    pub fn is_cloud_newer(&self) -> bool {
        self.cloud_ver > self.local_ver
    }
}

impl fmt::Debug for SteamCloudSaveMetadata {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("SteamCloudSaveMetadata")
            .field("app_id", &self.app_id)
            .field("file_hash", &self.file_hash)
            .field("local_ver", &self.local_ver)
            .field("cloud_ver", &self.cloud_ver)
            .field("needs_upload", &self.needs_upload)
            .finish()
    }
}
