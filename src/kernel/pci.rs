// Co-authored with local qwen2.5-coder:7b
// Reviewed & fixed: added PCI enable bit (0x8000_0000), 4-byte aligned offsets, reg 0x00/0x08 decoding & bounds check.

use core::arch::asm;

const CONFIG_ADDR: u16 = 0xCF8;
const CONFIG_DATA: u16 = 0xCFC;

#[derive(Copy, Clone)]
pub struct PciDevice {
    pub bus: u8,
    pub dev: u8,
    pub vendor_id: u16,
    pub device_id: u16,
    pub class_code: u8,
}

impl PciDevice {
    pub const fn empty() -> Self {
        Self {
            bus: 0,
            dev: 0,
            vendor_id: 0,
            device_id: 0,
            class_code: 0,
        }
    }
}

pub fn pci_read_u32(bus: u8, dev: u8, func: u8, offset: u8) -> u32 {
    let addr: u32 = 0x8000_0000
        | ((bus as u32) << 16)
        | ((dev as u32) << 11)
        | ((func as u32) << 8)
        | ((offset & 0xFC) as u32);
    let val: u32;
    unsafe {
        asm!("out dx, eax", in("dx") CONFIG_ADDR, in("eax") addr, options(nostack, preserves_flags));
        asm!("in eax, dx", in("dx") CONFIG_DATA, out("eax") val, options(nostack, preserves_flags));
    }
    val
}

pub fn scan_bus0(out: &mut [PciDevice; 16]) -> usize {
    let mut count = 0usize;
    for dev in 0..32u8 {
        if count >= out.len() {
            break;
        }
        let reg0 = pci_read_u32(0, dev, 0, 0x00);
        let vendor_id = (reg0 & 0xFFFF) as u16;
        if vendor_id != 0xFFFF && vendor_id != 0x0000 {
            let device_id = ((reg0 >> 16) & 0xFFFF) as u16;
            let reg8 = pci_read_u32(0, dev, 0, 0x08);
            let class_code = ((reg8 >> 24) & 0xFF) as u8;
            out[count] = PciDevice {
                bus: 0,
                dev,
                vendor_id,
                device_id,
                class_code,
            };
            count += 1;
        }
    }
    count
}
