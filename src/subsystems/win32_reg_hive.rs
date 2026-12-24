/// Represents the root hives of the Windows Registry.
#[derive(Debug, PartialEq, Eq)]
pub enum RegistryRootHive {
    /// HKEY_CLASSES_ROOT
    Hkcr,
    /// HKEY_CURRENT_USER
    Hkcu,
    /// HKEY_LOCAL_MACHINE
    Hklm,
    /// HKEY_USERS
    Hku,
    /// Custom hive handle
    FromHandle(u64),
}

impl RegistryRootHive {
    /// Creates a `RegistryRootHive` from a u64 value.
    ///
    /// # Arguments
    ///
    /// * `value` - A u64 value representing a registry hive.
    ///
    /// # Returns
    ///
    /// * `RegistryRootHive` - The corresponding `RegistryRootHive` enum variant.
    pub fn from_u64(value: u64) -> Self {
        match value {
            0x80000000 => RegistryRootHive::Hklm,
            0x80000001 => RegistryRootHive::Hkcu,
            0x80000002 => RegistryRootHive::Hkcr,
            0x80000003 => RegistryRootHive::Hku,
            _ => RegistryRootHive::FromHandle(value),
        }
    }

    /// Converts a `RegistryRootHive` to a u64 value.
    ///
    /// # Returns
    ///
    /// * `u64` - The corresponding u64 value.
    pub fn to_u64(&self) -> u64 {
        match self {
            RegistryRootHive::Hklm => 0x80000000,
            RegistryRootHive::Hkcu => 0x80000001,
            RegistryRootHive::Hkcr => 0x80000002,
            RegistryRootHive::Hku => 0x80000003,
            RegistryRootHive::FromHandle(value) => *value,
        }
    }
}
