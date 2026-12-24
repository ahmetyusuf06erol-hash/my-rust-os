/// Represents a policy for capabilities that an AI agent can have.
pub struct CapabilityPolicy {
    /// Whether the AI agent is allowed to read from the file system.
    pub allow_fs_read: bool,
    /// Whether the AI agent is allowed to write to the file system.
    pub allow_fs_write: bool,
    /// Whether the AI agent is allowed to access the network.
    pub allow_net: bool,
    /// Whether the AI agent is allowed to execute code.
    pub allow_exec: bool,
    /// Maximum memory (in MB) the AI agent is allowed to use.
    pub max_mem_mb: u32,
}

impl CapabilityPolicy {
    /// Checks if the AI agent has the specified permission.
    pub fn check_perm(&self, perm: Permission) -> bool {
        match perm {
            Permission::FSRead => self.allow_fs_read,
            Permission::FSWrite => self.allow_fs_write,
            Permission::Net => self.allow_net,
            Permission::Exec => self.allow_exec,
        }
    }

    /// Checks if the AI agent is within its memory limit.
    pub fn check_memory(&self, used_mem_mb: u32) -> bool {
        used_mem_mb <= self.max_mem_mb
    }

    /// Creates a new `CapabilityPolicy` with default values.
    pub fn new() -> Self {
        CapabilityPolicy {
            allow_fs_read: false,
            allow_fs_write: false,
            allow_net: false,
            allow_exec: false,
            max_mem_mb: 0,
        }
    }
}

/// Represents a permission that an AI agent can have.
pub enum Permission {
    /// The AI agent is allowed to read from the file system.
    FSRead,
    /// The AI agent is allowed to write to the file system.
    FSWrite,
    /// The AI agent is allowed to access the network.
    Net,
    /// The AI agent is allowed to execute code.
    Exec,
}
