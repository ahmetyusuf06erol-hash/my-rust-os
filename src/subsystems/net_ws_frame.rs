use core::convert::TryFrom;

const OPCODE_MASK: u8 = 0x0F;
const FIN_MASK: u8 = 0x80;
const MASKED_MASK: u8 = 0x80;
const PAYLOAD_LEN_16_MASK: u8 = 0x7F;
const PAYLOAD_LEN_64_MASK: u8 = 0x7F;

#[derive(Debug, PartialEq)]
enum WebSocketOpcode {
    Continuation = 0x00,
    Text = 0x01,
    Binary = 0x02,
    Close = 0x08,
    Ping = 0x09,
    Pong = 0x0A,
}

#[derive(Debug, PartialEq)]
struct WebSocketFrameHeader {
    fin: bool,
    opcode: WebSocketOpcode,
    masked: bool,
    payload_len: u64,
}

impl TryFrom<&[u8]> for WebSocketFrameHeader {
    type Error = &'static str;

    fn try_from(data: &[u8]) -> Result<Self, Self::Error> {
        if data.len() < 2 {
            return Err("Frame too short");
        }

        let fin = data[0] & FIN_MASK != 0;
        let opcode = WebSocketOpcode::try_from(data[0] & OPCODE_MASK).map_err(|_| "Invalid opcode")?;
        let masked = data[1] & MASKED_MASK != 0;

        let payload_len = if data[1] & PAYLOAD_LEN_16_MASK == 126 {
            if data.len() < 4 {
                return Err("Frame too short");
            }
            let len = u16::from_be_bytes([data[2], data[3]]);
            u64::from(len)
        } else if data[1] & PAYLOAD_LEN_64_MASK == 127 {
            if data.len() < 10 {
                return Err("Frame too short");
            }
            let len = u64::from_be_bytes([
                data[2], data[3], data[4], data[5], data[6], data[7], data[8], data[9],
            ]);
            len
        } else {
            u64::from(data[1] & PAYLOAD_LEN_16_MASK)
        };

        Ok(WebSocketFrameHeader {
            fin,
            opcode,
            masked,
            payload_len,
        })
    }
}

impl TryFrom<u8> for WebSocketOpcode {
    type Error = &'static str;

    fn try_from(value: u8) -> Result<Self, Self::Error> {
        match value {
            0x00 => Ok(WebSocketOpcode::Continuation),
            0x01 => Ok(WebSocketOpcode::Text),
            0x02 => Ok(WebSocketOpcode::Binary),
            0x08 => Ok(WebSocketOpcode::Close),
            0x09 => Ok(WebSocketOpcode::Ping),
            0x0A => Ok(WebSocketOpcode::Pong),
            _ => Err("Invalid opcode"),
        }
    }
}
