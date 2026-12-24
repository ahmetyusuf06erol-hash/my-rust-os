/// AMD ROCm HSA Packet Types
pub const HSA_PACKET_KERNEL_DISPATCH: u32 = 0x00000000;
/// AMD ROCm HSA Packet Types
pub const HSA_PACKET_KERNEL_DISPATCH_WAVEFRONT_SIZE: u32 = 0x00000001;
/// AMD ROCm HSA Packet Types
pub const HSA_PACKET_KERNEL_DISPATCH_BARRIER_AND: u32 = 0x00000002;

/// Helper method to check if a packet type is a kernel dispatch packet.
pub fn is_kernel_dispatch_packet(packet_type: u32) -> bool {
    packet_type == HSA_PACKET_KERNEL_DISPATCH
}

/// Helper method to check if a packet type is a kernel dispatch barrier packet.
pub fn is_kernel_dispatch_barrier_packet(packet_type: u32) -> bool {
    packet_type == HSA_PACKET_KERNEL_DISPATCH_BARRIER_AND
}
