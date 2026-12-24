use core::hash::Hasher;
use core::mem::size_of;

/// Represents different cryptographic algorithms supported by the system.
pub enum AlgorithmId {
    /// SHA-256 hash algorithm.
    Sha256,
    /// SHA-512 hash algorithm.
    Sha512,
    /// AES-GCM symmetric encryption algorithm.
    AesGcm,
    /// ChaCha20 symmetric encryption algorithm.
    ChaCha20,
    /// Number of bytes in a digest.
    DigestBytes,
}

impl AlgorithmId {
    /// Classifies the given data based on its length and returns the corresponding AlgorithmId.
    pub fn classify(data: &[u8]) -> Option<Self> {
        match data.len() {
            32 => Some(AlgorithmId::Sha256),
            64 => Some(AlgorithmId::Sha512),
            _ => None,
        }
    }

    /// Returns the number of bytes in a digest for the given algorithm.
    pub fn digest_bytes(&self) -> usize {
        match self {
            AlgorithmId::Sha256 => 32,
            AlgorithmId::Sha512 => 64,
            AlgorithmId::AesGcm => 16,
            AlgorithmId::ChaCha20 => 32,
            AlgorithmId::DigestBytes => 0,
        }
    }

    /// Checks if the algorithm is a hash algorithm.
    pub fn is_hash_algorithm(&self) -> bool {
        matches!(self, AlgorithmId::Sha256 | AlgorithmId::Sha512)
    }

    /// Checks if the algorithm is a symmetric encryption algorithm.
    pub fn is_symmetric_encryption_algorithm(&self) -> bool {
        matches!(self, AlgorithmId::AesGcm | AlgorithmId::ChaCha20)
    }
}
