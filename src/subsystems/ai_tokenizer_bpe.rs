/// Represents a token ID in the Byte Pair Encoding (BPE) tokenizer.
pub struct BpeTokenId {
    id: u32,
}

impl BpeTokenId {
    /// Special token ID for the beginning of a sequence.
    pub const BOS: BpeTokenId = BpeTokenId { id: 0 };

    /// Special token ID for the end of a sequence.
    pub const EOS: BpeTokenId = BpeTokenId { id: 1 };

    /// Special token ID for padding.
    pub const PAD: BpeTokenId = BpeTokenId { id: 2 };

    /// Special token ID for unknown tokens.
    pub const UNK: BpeTokenId = BpeTokenId { id: 3 };

    /// Checks if the token ID represents a special token.
    pub fn is_special_token(&self) -> bool {
        self.id <= 3
    }

    /// Returns the token ID as a u32.
    pub fn get_id(&self) -> u32 {
        self.id
    }

    /// Creates a new BpeTokenId from a u32.
    pub fn new(id: u32) -> BpeTokenId {
        BpeTokenId { id }
    }
}
