use core::convert::TryInto;

const CBW_SIGNATURE: u32 = 0x43425355;
const CBW_LENGTH: u32 = 31;

/// Command Block Wrapper (CBW) for USB Mass Storage Class (MSC).
#[derive(Debug)]
pub struct CBW {
    /// Signature to identify the CBW.
    signature: u32,
    /// Unique tag for the command.
    tag: u32,
    /// Length of data to transfer.
    data_transfer_length: u32,
    /// Flags indicating the direction and type of data transfer.
    flags: u8,
    /// Logical Unit Number.
    lun: u8,
    /// Length of the command block.
    command_length: u8,
    /// Command block data.
    command_block: [u8; 15],
}

impl CBW {
    /// Creates a new CBW instance.
    pub fn new(tag: u32, data_transfer_length: u32, flags: u8, lun: u8, command: &[u8]) -> CBW {
        let mut cbw = CBW {
            signature: CBW_SIGNATURE,
            tag,
            data_transfer_length,
            flags,
            lun,
            command_length: command.len() as u8,
            command_block: [0; 15],
        };
        cbw.command_block[..command.len()].copy_from_slice(command);
        cbw
    }

    /// Converts the CBW to a byte array.
    pub fn to_bytes(&self) -> [u8; 31] {
        let mut bytes = [0; 31];
        bytes[0..4].copy_from_slice(&self.signature.to_le_bytes());
        bytes[4..8].copy_from_slice(&self.tag.to_le_bytes());
        bytes[8..12].copy_from_slice(&self.data_transfer_length.to_le_bytes());
        bytes[12] = self.flags;
        bytes[13] = self.lun;
        bytes[14] = self.command_length;
        bytes[15..31].copy_from_slice(&self.command_block);
        bytes
    }

    /// Validates the CBW signature.
    pub fn is_valid(&self) -> bool {
        self.signature == CBW_SIGNATURE
    }

    /// Checks if the CBW is a command block.
    pub fn is_command_block(&self) -> bool {
        self.command_length > 0
    }
}
