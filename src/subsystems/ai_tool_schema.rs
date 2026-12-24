/// Represents permissions for a tool in the AuroraOS 3.x no_std OS.
pub struct ToolPerm {
    /// Allows reading from the file system.
    pub read_fs: bool,
    /// Allows writing to the file system.
    pub write_fs: bool,
    /// Allows executing portable executables.
    pub exec_pe: bool,
    /// Allows network operations on the local network.
    pub net_local: bool,
}

impl ToolPerm {
    /// Checks if the permissions are safe for a read-only operation.
    ///
    /// # Safety
    /// This method assumes that the permissions are not modified after creation.
    pub fn is_safe_readonly(&self) -> bool {
        !self.write_fs && !self.exec_pe
    }

    /// Checks if the permissions allow network operations.
    ///
    /// # Safety
    /// This method assumes that the permissions are not modified after creation.
    pub fn allows_network(&self) -> bool {
        self.net_local
    }
}
