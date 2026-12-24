use core::mem::size_of;

const GSP_RM_RPC_HEADER_SIZE: usize = 16;

#[derive(Debug, PartialEq)]
struct GspRmRpcHeader {
    seq: u32,
    func_id: u32,
    length: u32,
    checksum: u32,
}

impl GspRmRpcHeader {
    /// Creates a new GspRmRpcHeader with the given sequence, function ID, and length.
    fn new(seq: u32, func_id: u32, length: u32) -> Self {
        GspRmRpcHeader {
            seq,
            func_id,
            length,
            checksum: 0,
        }
    }

    /// Calculates the checksum for the header and updates the checksum field.
    fn calculate_checksum(&mut self) {
        let mut sum: u32 = 0;
        let header_bytes = unsafe { core::slice::from_raw_parts(self as *const _ as *const u8, size_of::<GspRmRpcHeader>()) };
        for &byte in header_bytes {
            sum += u32::from(byte);
        }
        self.checksum = sum;
    }

    /// Checks if the header's checksum is valid.
    fn is_valid(&self) -> bool {
        let mut sum: u32 = 0;
        let header_bytes = unsafe { core::slice::from_raw_parts(self as *const _ as *const u8, size_of::<GspRmRpcHeader>()) };
        for &byte in header_bytes {
            sum += u32::from(byte);
        }
        sum == self.checksum
    }
}

fn main() {
    let mut header = GspRmRpcHeader::new(1, 2, 32);
    header.calculate_checksum();
    // println!("Header: {:?}", header);
    // println!("Is valid: {}", header.is_valid());
}
