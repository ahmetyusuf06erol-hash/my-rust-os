// AuroraOS NVIDIA Open-GPU-Kernel (GSP-RM) & WDDM Compatibility Probe
// Probes PCI Bus 0 for NVIDIA (0x10DE) GPUs (Turing / Ampere RTX 3060 Ti / Ada / Blackwell),
// reads BAR0 (MMIO) & BAR1 (VRAM), and prepares WDDM 3.0 / GSP-RM adapter state.

use crate::drivers::gpu_nvidia::{decode_nv_arch, NvArch, NV_PMC_BOOT_0};
use crate::drivers::wddm_ddi::WddmAdapter;
use core::arch::asm;

#[derive(Copy, Clone)]
pub struct NvidiaProbe {
    pub present: bool,
    pub device_id: u16,
    pub arch: NvArch,
    pub bar0_mmio: u64,
    pub bar1_vram: u64,
    pub pmc_boot0: u32,
    pub gsp_supported: bool,
    pub adapter: WddmAdapter,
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

pub fn arch_label(a: NvArch) -> &'static str {
    match a {
        NvArch::Turing => "Turing (RTX 20xx — GSP-RM Ready)",
        NvArch::Ampere => "Ampere (RTX 30xx / 3060 Ti — GSP-RM Ready)",
        NvArch::Ada => "Ada Lovelace (RTX 40xx — GSP-RM Ready)",
        NvArch::Blackwell => "Blackwell (RTX 50xx — GSP-RM Ready)",
        NvArch::Legacy => "Legacy NVIDIA GPU",
    }
}

/// Scans PCI Bus 0 for a real NVIDIA GPU (bare-metal or VFIO PCIe passthrough).
pub fn probe_nvidia_gpu() -> NvidiaProbe {
    for slot in 0..32u8 {
        let id = pci_r32(0, slot, 0x00);
        let vendor = (id & 0xFFFF) as u16;
        let device = (id >> 16) as u16;
        if vendor == 0x10DE {
            let arch = decode_nv_arch(device);
            let bar0 = (pci_r32(0, slot, 0x10) & !0xFu32) as u64;
            let bar1 = (pci_r32(0, slot, 0x14) & !0xFu32) as u64;
            let pmc = if bar0 >= 0x1000_0000 {
                unsafe { ((bar0 as *const u32).add(NV_PMC_BOOT_0 / 4)).read_volatile() }
            } else {
                0
            };
            let gsp = matches!(arch, NvArch::Turing | NvArch::Ampere | NvArch::Ada | NvArch::Blackwell);
            return NvidiaProbe {
                present: true,
                device_id: device,
                arch,
                bar0_mmio: bar0,
                bar1_vram: bar1,
                pmc_boot0: pmc,
                gsp_supported: gsp,
                adapter: WddmAdapter::new(0x10DE, device, 8192),
            };
        }
    }
    NvidiaProbe {
        present: false,
        device_id: 0,
        arch: NvArch::Legacy,
        bar0_mmio: 0,
        bar1_vram: 0,
        pmc_boot0: 0,
        gsp_supported: false,
        adapter: WddmAdapter::new(0x80EE, 0xBEEF, 32),
    }
}
