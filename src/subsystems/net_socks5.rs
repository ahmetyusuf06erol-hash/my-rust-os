use core::slice;

pub fn validate_socks5_greeting(data: &[u8]) -> Result<(), &'static str> {
    if data.len() < 2 {
        return Err("Invalid greeting length");
    }

    if data[0] != 5 {
        return Err("Invalid SOCKS version");
    }

    let nmethods = data[1] as usize;
    if data.len() < 2 + nmethods {
        return Err("Invalid number of methods");
    }

    if !data[2..2 + nmethods].iter().any(|&m| m == 1 || m == 2 || m == 3) {
        return Err("Unsupported methods");
    }

    Ok(())
}
