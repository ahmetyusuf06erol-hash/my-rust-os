use core::ops::{BitAnd, BitOr, BitXor, Not, Shl, Shr};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TunnelFlags(u32);

const TUN_PCIE: TunnelFlags = TunnelFlags(1 << 0);
const TUN_DP: TunnelFlags = TunnelFlags(1 << 1);
const TUN_USB3: TunnelFlags = TunnelFlags(1 << 2);
const MAX_Gbps: TunnelFlags = TunnelFlags(1 << 3);

impl TunnelFlags {
    /// Creates a new `TunnelFlags` with all flags unset.
    pub fn new() -> Self {
        TunnelFlags(0)
    }

    /// Sets the PCIe flag.
    pub fn set_pcie(&mut self) {
        self.0 |= TUN_PCIE.0;
    }

    /// Sets the DP flag.
    pub fn set_dp(&mut self) {
        self.0 |= TUN_DP.0;
    }

    /// Sets the USB3 flag.
    pub fn set_usb3(&mut self) {
        self.0 |= TUN_USB3.0;
    }

    /// Sets the MAX_Gbps flag.
    pub fn set_max_gbps(&mut self) {
        self.0 |= MAX_Gbps.0;
    }

    /// Checks if the PCIe flag is set.
    pub fn has_pcie(&self) -> bool {
        self.0 & TUN_PCIE.0 != 0
    }

    /// Checks if the DP flag is set.
    pub fn has_dp(&self) -> bool {
        self.0 & TUN_DP.0 != 0
    }

    /// Checks if the USB3 flag is set.
    pub fn has_usb3(&self) -> bool {
        self.0 & TUN_USB3.0 != 0
    }

    /// Checks if the MAX_Gbps flag is set.
    pub fn has_max_gbps(&self) -> bool {
        self.0 & MAX_Gbps.0 != 0
    }
}

impl BitAnd for TunnelFlags {
    type Output = Self;

    fn bitand(self, rhs: Self) -> Self {
        TunnelFlags(self.0 & rhs.0)
    }
}

impl BitOr for TunnelFlags {
    type Output = Self;

    fn bitor(self, rhs: Self) -> Self {
        TunnelFlags(self.0 | rhs.0)
    }
}

impl BitXor for TunnelFlags {
    type Output = Self;

    fn bitxor(self, rhs: Self) -> Self {
        TunnelFlags(self.0 ^ rhs.0)
    }
}

impl Not for TunnelFlags {
    type Output = Self;

    fn not(self) -> Self {
        TunnelFlags(!self.0)
    }
}

impl Shl<u32> for TunnelFlags {
    type Output = Self;

    fn shl(self, rhs: u32) -> Self {
        TunnelFlags(self.0 << rhs)
    }
}

impl Shr<u32> for TunnelFlags {
    type Output = Self;

    fn shr(self, rhs: u32) -> Self {
        TunnelFlags(self.0 >> rhs)
    }
}
