/// Represents the shape of a tensor.
pub struct TensorShape {
    /// Dimensions of the tensor.
    pub dims: [u32; 4],
    /// Rank of the tensor.
    pub rank: u8,
    /// Data type bits of the tensor.
    pub dtype_bits: u8,
    /// Number of elements in the tensor.
    pub num_elements: u32,
    /// Total bytes occupied by the tensor.
    pub total_bytes: u32,
}

impl TensorShape {
    /// Creates a new `TensorShape` with the given dimensions and data type bits.
    pub fn new(dims: [u32; 4], dtype_bits: u8) -> Self {
        let rank = dims.iter().filter(|&&d| d != 0).count() as u8;
        let num_elements = dims.iter().product();
        let total_bytes = num_elements * (dtype_bits as u32 / 8);
        TensorShape {
            dims,
            rank,
            dtype_bits,
            num_elements,
            total_bytes,
        }
    }

    /// Returns the number of dimensions in the tensor.
    pub fn dimension_count(&self) -> u8 {
        self.rank
    }

    /// Returns the size of the tensor in bytes.
    pub fn size_in_bytes(&self) -> u32 {
        self.total_bytes
    }
}
