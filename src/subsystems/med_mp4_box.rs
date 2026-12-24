use core::slice;

#[derive(Debug, PartialEq)]
enum BoxType {
    Ftyp,
    Moov,
    Other,
}

#[derive(Debug)]
struct BoxHeader {
    size: u32,
    fourcc: [u8; 4],
    is_ftyp: bool,
    is_moov: bool,
}

impl BoxHeader {
    fn new(data: &[u8]) -> Option<BoxHeader> {
        if data.len() < 8 {
            return None;
        }

        let size = u32::from_be_bytes([data[0], data[1], data[2], data[3]]);
        let fourcc = [data[4], data[5], data[6], data[7]];

        let is_ftyp = fourcc == [b'f', b't', b'y', b'p'];
        let is_moov = fourcc == [b'm', b'o', b'o', b'v'];

        Some(BoxHeader {
            size,
            fourcc,
            is_ftyp,
            is_moov,
        })
    }

    fn is_valid(&self) -> bool {
        self.size > 0 && self.fourcc != [0; 4]
    }
}

fn parse_box_header(data: &[u8]) -> Option<BoxHeader> {
    BoxHeader::new(data)
}

fn main() {
    let data = [
        0x00, 0x00, 0x00, 0x14, 0x66, 0x74, 0x79, 0x70, 0x69, 0x73, 0x6F, 0x6D, 0x00, 0x00, 0x00, 0x00,
    ];
    let header = parse_box_header(&data);
    match header {
        Some(h) => {
            if h.is_valid() {
                // Use a custom print function or handle the output as needed
                // For example, you can implement a simple UART print function
                // uart_print!("{:?}", h);
            }
        }
        None => {}
    }
}
