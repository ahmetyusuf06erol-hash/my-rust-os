use core::mem::size_of;

const CREDENTIAL_VAULT_SIZE: usize = 8;
const METADATA_SIZE: usize = size_of::<u32>() * 4;

#[repr(C)]
pub struct CredentialVaultMetadata {
    locked: u32,
    kdf_rounds: u32,
    slot_used_mask: u32,
    lock_all: u32,
}

impl CredentialVaultMetadata {
    /// Creates a new `CredentialVaultMetadata` with default values.
    pub const fn new() -> Self {
        CredentialVaultMetadata {
            locked: 1,
            kdf_rounds: 10000,
            slot_used_mask: 0,
            lock_all: 0,
        }
    }

    /// Sets the locked state of the vault.
    pub fn set_locked(&mut self, locked: bool) {
        self.locked = locked as u32;
    }

    /// Sets the number of KDF rounds.
    pub fn set_kdf_rounds(&mut self, kdf_rounds: u32) {
        self.kdf_rounds = kdf_rounds;
    }

    /// Sets the slot used mask.
    pub fn set_slot_used_mask(&mut self, slot_used_mask: u32) {
        self.slot_used_mask = slot_used_mask;
    }

    /// Sets the lock all state.
    pub fn set_lock_all(&mut self, lock_all: bool) {
        self.lock_all = lock_all as u32;
    }

    /// Checks if the vault is locked.
    pub fn is_locked(&self) -> bool {
        self.locked != 0
    }

    /// Gets the number of KDF rounds.
    pub fn get_kdf_rounds(&self) -> u32 {
        self.kdf_rounds
    }

    /// Gets the slot used mask.
    pub fn get_slot_used_mask(&self) -> u32 {
        self.slot_used_mask
    }

    /// Checks if all slots are locked.
    pub fn is_lock_all(&self) -> bool {
        self.lock_all != 0
    }
}
