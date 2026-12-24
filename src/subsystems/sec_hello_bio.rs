/// Represents different biometric authentication methods.
enum BiometricAuth {
    Pin(u32),
    Fingerprint,
    FaceId,
    SecurityKey,
}

impl BiometricAuth {
    /// Returns the strength score of the biometric authentication method.
    fn strength_score(&self) -> u8 {
        match self {
            BiometricAuth::Pin(_) => 4,
            BiometricAuth::Fingerprint => 3,
            BiometricAuth::FaceId => 3,
            BiometricAuth::SecurityKey => 5,
        }
    }

    /// Checks if the biometric authentication method is a PIN.
    fn is_pin(&self) -> bool {
        matches!(self, BiometricAuth::Pin(_))
    }

    /// Checks if the biometric authentication method is a Security Key.
    fn is_security_key(&self) -> bool {
        matches!(self, BiometricAuth::SecurityKey)
    }
}
