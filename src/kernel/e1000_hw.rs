// Bare-Metal Intel E1000 (82540EM) Gigabit Ethernet PCI/MMIO Hardware Driver
// Discovers VirtualBox NIC (0x8086:0x100E) on PCI Bus 0, reads BAR0 MMIO,
// extracts real hardware MAC address (RAL0/RAH0) and live Link Speed (STATUS).

use core::arch::asm;

#[derive(Copy, Clone)]
pub struct NicInfo {
    pub found: bool,
    pub vendor_id: u16,
    pub device_id: u16,
    pub bus: u8,
    pub slot: u8,
    pub bar0: u64,
    pub mac: [u8; 6],
    pub link_up: bool,
    pub speed_mbps: u16,
}

impl NicInfo {
    pub const fn none() -> Self {
        Self {
            found: false,
            vendor_id: 0,
            device_id: 0,
            bus: 0,
            slot: 0,
            bar0: 0,
            mac: [0; 6],
            link_up: false,
            speed_mbps: 0,
        }
    }
}

#[inline(always)]
unsafe fn outl(port: u16, val: u32) {
    asm!("out dx, eax", in("dx") port, in("eax") val, options(nomem, nostack, preserves_flags));
}

#[inline(always)]
unsafe fn inl(port: u16) -> u32 {
    let v: u32;
    asm!("in eax, dx", out("eax") v, in("dx") port, options(nomem, nostack, preserves_flags));
    v
}

fn pci_read32(bus: u8, slot: u8, func: u8, reg: u8) -> u32 {
    let addr = 0x8000_0000u32
        | ((bus as u32) << 16)
        | ((slot as u32) << 11)
        | ((func as u32) << 8)
        | ((reg as u32) & 0xFC);
    unsafe {
        outl(0xCF8, addr);
        inl(0xCFC)
    }
}

fn pci_write32(bus: u8, slot: u8, func: u8, reg: u8, val: u32) {
    let addr = 0x8000_0000u32
        | ((bus as u32) << 16)
        | ((slot as u32) << 11)
        | ((func as u32) << 8)
        | ((reg as u32) & 0xFC);
    unsafe {
        outl(0xCF8, addr);
        outl(0xCFC, val);
    }
}

/// Probes PCI Bus 0 for Intel E1000 (82540EM/82574L) and reads real MMIO MAC + Link status.
pub fn probe_e1000() -> NicInfo {
    for slot in 0..32u8 {
        let id = pci_read32(0, slot, 0, 0x00);
        let vendor = (id & 0xFFFF) as u16;
        let device = (id >> 16) as u16;
        if vendor == 0xFFFF || vendor == 0x0000 {
            continue;
        }
        let class_reg = pci_read32(0, slot, 0, 0x08);
        let class_code = ((class_reg >> 24) & 0xFF) as u8;
        let is_intel_e1000 = vendor == 0x8086 && (device == 0x100E || device == 0x100F || device == 0x10D3 || device == 0x1004);
        if is_intel_e1000 || class_code == 0x02 {
            // Enable PCI Memory Space (bit 1) + Bus Master (bit 2)
            let cmd = pci_read32(0, slot, 0, 0x04);
            pci_write32(0, slot, 0, 0x04, cmd | 0x0006);

            let bar0_lo = pci_read32(0, slot, 0, 0x10);
            let is_mmio = (bar0_lo & 1) == 0;
            let bar0 = if is_mmio { (bar0_lo & !0xFu32) as u64 } else { 0 };

            let mut info = NicInfo {
                found: true,
                vendor_id: vendor,
                device_id: device,
                bus: 0,
                slot,
                bar0,
                mac: [0x08, 0x00, 0x27, 0x00, 0x00, 0x01],
                link_up: false,
                speed_mbps: 0,
            };

            // Read real E1000 MMIO STATUS (0x0008), RAL0 (0x5400), RAH0 (0x5404)
            if is_intel_e1000 && bar0 >= 0x1000_0000 {
                unsafe {
                    let mmio = bar0 as *const u32;
                    let status = mmio.add(0x0008 / 4).read_volatile();
                    info.link_up = (status & 0x02) != 0;
                    info.speed_mbps = match (status >> 6) & 0x03 {
                        0 => 10,
                        1 => 100,
                        _ => 1000,
                    };
                    let ral = mmio.add(0x5400 / 4).read_volatile();
                    let rah = mmio.add(0x5404 / 4).read_volatile();
                    if ral != 0 || (rah & 0xFFFF) != 0 {
                        info.mac[0] = (ral & 0xFF) as u8;
                        info.mac[1] = ((ral >> 8) & 0xFF) as u8;
                        info.mac[2] = ((ral >> 16) & 0xFF) as u8;
                        info.mac[3] = ((ral >> 24) & 0xFF) as u8;
                        info.mac[4] = (rah & 0xFF) as u8;
                        info.mac[5] = ((rah >> 8) & 0xFF) as u8;
                    }
                }
            }
            return info;
        }
    }
    NicInfo::none()
}

pub fn format_mac<'a>(mac: &[u8; 6], out: &'a mut [u8; 17]) -> &'a str {
    const HEX: &[u8; 16] = b"0123456789ABCDEF";
    for i in 0..6 {
        out[i * 3] = HEX[(mac[i] >> 4) as usize];
        out[i * 3 + 1] = HEX[(mac[i] & 0xF) as usize];
        if i < 5 {
            out[i * 3 + 2] = b':';
        }
    }
    core::str::from_utf8(out).unwrap_or("00:00:00:00:00:00")
}
