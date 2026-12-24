/// Checks if the given character is a valid Base64 character.
pub fn is_b64_char(c: u8) -> bool {
    (c >= b'A' && c <= b'Z') || (c >= b'a' && c <= b'z') || (c >= b'0' && c <= b'9') || c == b'+' || c == b'/'
}

/// Calculates the length of the encoded data for a given input length.
pub fn encoded_len(len: usize) -> usize {
    (len + 2) / 3 * 4
}

/// Calculates the maximum length of the decoded data for a given encoded length.
pub fn decoded_max_len(len: usize) -> usize {
    len / 4 * 3
}

/// Encodes a slice of bytes to a Base64 string.
pub fn encode(data: &[u8], out: &mut [u8]) -> usize {
    let len = data.len();
    let encoded_len = encoded_len(len);
    if out.len() < encoded_len {
        return 0;
    }

    let mut i = 0;
    let mut j = 0;
    while i < len {
        let chunk = &data[i..i + 3];
        let chunk_len = chunk.len();
        let mut encoded_chunk = [0u8; 4];
        encoded_chunk[0] = chunk[0] >> 2;
        encoded_chunk[1] = ((chunk[0] & 0b00000011) << 4) | (chunk[1] >> 4);
        encoded_chunk[2] = if chunk_len > 1 { ((chunk[1] & 0b00001111) << 2) | (chunk[2] >> 6) } else { b'=' };
        encoded_chunk[3] = if chunk_len > 2 { chunk[2] & 0b00111111 } else { b'=' };

        out[j..j + 4].copy_from_slice(&encoded_chunk);
        i += chunk_len;
        j += 4;
    }

    encoded_len
}

/// Decodes a Base64 string to a slice of bytes.
pub fn decode(data: &[u8], out: &mut [u8]) -> usize {
    let len = data.len();
    let decoded_max_len = decoded_max_len(len);
    if out.len() < decoded_max_len {
        return 0;
    }

    let mut i = 0;
    let mut j = 0;
    while i < len {
        let chunk = &data[i..i + 4];
        let chunk_len = chunk.len();
        let mut decoded_chunk = [0u8; 3];
        decoded_chunk[0] = (chunk[0] << 2) | (chunk[1] >> 4);
        decoded_chunk[1] = ((chunk[1] & 0b00001111) << 4) | (chunk[2] >> 2);
        decoded_chunk[2] = ((chunk[2] & 0b00000011) << 6) | chunk[3];

        out[j..j + chunk_len - chunk_len / 4].copy_from_slice(&decoded_chunk);
        i += 4;
        j += chunk_len - chunk_len / 4;
    }

    j
}
