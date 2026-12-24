use core::convert::TryFrom;

/// TLS cipher suite identifiers
pub const AES_128_GCM: u16 = 0x1301;
pub const AES_256_GCM: u16 = 0x1302;
pub const CHACHA20: u16 = 0x1303;

/// List of supported TLS cipher suites
pub const SUITE_NAMES: &[&str] = &["TLS_AES_128_GCM_SHA256", "TLS_AES_256_GCM_SHA384", "TLS_CHACHA20_POLY1305_SHA256"];

/// Converts a cipher suite identifier to its corresponding name
pub fn suite_name_from_id(id: u16) -> Option<&'static str> {
    match id {
        AES_128_GCM => Some("TLS_AES_128_GCM_SHA256"),
        AES_256_GCM => Some("TLS_AES_256_GCM_SHA384"),
        CHACHA20 => Some("TLS_CHACHA20_POLY1305_SHA256"),
        _ => None,
    }
}

/// Converts a cipher suite name to its corresponding identifier
pub fn suite_id_from_name(name: &str) -> Option<u16> {
    match name {
        "TLS_AES_128_GCM_SHA256" => Some(AES_128_GCM),
        "TLS_AES_256_GCM_SHA384" => Some(AES_256_GCM),
        "TLS_CHACHA20_POLY1305_SHA256" => Some(CHACHA20),
        _ => None,
    }
}
