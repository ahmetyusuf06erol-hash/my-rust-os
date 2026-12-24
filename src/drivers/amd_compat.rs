// AuroraOS AMD Radeon (AMDGPU / RDNA 1-4 / ROCm HSA) & WDDM Compatibility Probe
// Probes PCI Bus 0 for AMD (0x1002) GPUs, decodes BAR0 (VRAM) & BAR5 (MMIO),
// reads GRBM_STATUS (0x8010) on bare-metal/VFIO, and prepares WDDM 3.0 adapter state.

use crate::drivers::gpu_amd::{decode_amd_arch, AmdArch, AMD_GRBM_STATUS};
use crate::drivers::wddm_ddi::WddmAdapter;
use core::arch::asm;

#[derive(Copy, Clone)]
pub struct AmdProbe {
    pub present: bool,
    pub device_id: u16,
    pub arch: AmdArch,
    pub bar0_vram: u64,
    pub bar5_mmio: u64,
    pub grbm_status: u32,
    pub rocm_ready: bool,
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

pub fn amd_arch_label(a: AmdArch) -> &'static str {
    match a {
        AmdArch::Gcn => "AMD GCN (RX 4xx/5xx/Vega — AMDGPU Ready)",
        AmdArch::Rdna1 => "AMD RDNA 1 (RX 5000 — AMDGPU + ROCm)",
        AmdArch::Rdna2 => "AMD RDNA 2 (RX 6000 — AMDGPU + ROCm)",
        AmdArch::Rdna3 => "AMD RDNA 3 (RX 7000 — AMDGPU + ROCm)",
        AmdArch::Rdna4 => "AMD RDNA 4 (RX 9000 — AMDGPU + ROCm)",
        AmdArch::Legacy => "Legacy AMD/ATI Radeon GPU",
    }
}

/// Scans PCI Bus 0 for a real AMD Radeon GPU (0x1002).
pub fn probe_amd_gpu() -> AmdProbe {
    for slot in 0..32u8 {
        let id = pci_r32(0, slot, 0x00);
        let vendor = (id & 0xFFFF) as u16;
        let device = (id >> 16) as u16;
        if vendor == 0x1002 {
            let arch = decode_amd_arch(device);
            let bar0 = (pci_r32(0, slot, 0x10) & !0xFu32) as u64;
            let bar5 = (pci_r32(0, slot, 0x24) & !0xFu32) as u64;
            let grbm = if bar5 >= 0x1000_0000 {
                unsafe { ((bar5 as *const u32).add(AMD_GRBM_STATUS / 4)).read_volatile() }
            } else {
                0
            };
            let rocm = matches!(arch, AmdArch::Rdna1 | AmdArch::Rdna2 | AmdArch::Rdna3 | AmdArch::Rdna4);
            return AmdProbe {
                present: true,
                device_id: device,
                arch,
                bar0_vram: bar0,
                bar5_mmio: bar5,
                grbm_status: grbm,
                rocm_ready: rocm,
                adapter: WddmAdapter::new(0x1002, device, 8192),
            };
        }
    }
    AmdProbe {
        present: false,
        device_id: 0,
        arch: AmdArch::Legacy,
        bar0_vram: 0,
        bar5_mmio: 0,
        grbm_status: 0,
        rocm_ready: false,
        adapter: WddmAdapter::new(0x80EE, 0xBEEF, 32),
    }
}
