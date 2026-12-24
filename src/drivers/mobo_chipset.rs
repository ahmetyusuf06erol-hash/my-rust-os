// AuroraOS Bare-Metal Motherboard & Chipset Hardware Probe
// Reads real PCI Bus 0 Host Bridge (00:00.0), ISA/LPC Bridge, ACPI PM, and Storage/USB bridges.

use core::arch::asm;

#[derive(Copy, Clone)]
pub struct MotherboardInfo {
    pub host_vendor: u16,
    pub host_device: u16,
    pub chipset_name: &'static str,
    pub has_acpi: bool,
    pub has_sata: bool,
    pub has_usb: bool,
    pub pci_dev_count: usize,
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

fn pci_r32(bus: u8, slot: u8, reg: u8) -> u32 {
    let addr = 0x8000_0000u32 | ((bus as u32) << 16) | ((slot as u32) << 11) | ((reg as u32) & 0xFC);
    unsafe {
        outl(0xCF8, addr);
        inl(0xCFC)
    }
}

pub fn probe_motherboard() -> MotherboardInfo {
    let id0 = pci_r32(0, 0, 0x00);
    let host_v = (id0 & 0xFFFF) as u16;
    let host_d = (id0 >> 16) as u16;
    let chipset_name = match (host_v, host_d) {
        (0x8086, 0x1237) => "Intel 440FX / PIIX3 Motherboard Chipset",
        (0x8086, 0x29C0) => "Intel Q35 / ICH9 UEFI Motherboard Chipset",
        (0x1022, _) => "AMD Ryzen AM4/AM5 Motherboard Chipset",
        (0x8086, _) => "Intel Core x86_64 Motherboard Chipset",
        _ => "Generic x86_64 UEFI Motherboard",
    };

    let mut has_acpi = false;
    let mut has_sata = false;
    let mut has_usb = false;
    let mut cnt = 0usize;

    for slot in 0..32u8 {
        let id = pci_r32(0, slot, 0x00);
        let v = (id & 0xFFFF) as u16;
        let d = (id >> 16) as u16;
        if v == 0xFFFF || v == 0x0000 {
            continue;
        }
        cnt += 1;
        let cls = ((pci_r32(0, slot, 0x08) >> 24) & 0xFF) as u8;
        if cls == 0x01 {
            has_sata = true;
        }
        if cls == 0x0C {
            has_usb = true;
        }
        if v == 0x8086 && (d == 0x7113 || d == 0x2918) {
            has_acpi = true;
        }
    }

    MotherboardInfo {
        host_vendor: host_v,
        host_device: host_d,
        chipset_name,
        has_acpi,
        has_sata,
        has_usb,
        pci_dev_count: cnt,
    }
}
