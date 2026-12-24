// AuroraOS 2.8 Live Hardware & Kernel Module Recognition Engine
// Scans real PCI Bus 0 hardware via 0xCF8/0xCFC and binds each device to its AuroraOS driver module.

use crate::kernel::pci::{scan_bus0, PciDevice};

#[derive(Copy, Clone)]
pub struct RecognizedModule {
    pub slot: u8,
    pub vendor_id: u16,
    pub device_id: u16,
    pub hw_name: &'static str,
    pub drv_module: &'static str,
}

impl RecognizedModule {
    pub const fn empty() -> Self {
        Self {
            slot: 0,
            vendor_id: 0,
            device_id: 0,
            hw_name: "",
            drv_module: "",
        }
    }
}

pub fn match_pci_driver(vendor: u16, device: u16, class_code: u8) -> (&'static str, &'static str) {
    match (vendor, device) {
        (0x10DE, _) => ("NVIDIA GeForce/RTX GPU", "gpu_nvidia.rs + wddm_ddi"),
        (0x1002, _) => ("AMD Radeon GPU", "gpu_amd.rs + wddm_ddi"),
        (0x8086, 0x100E) | (0x8086, 0x100F) | (0x8086, 0x10D3) => {
            ("Intel E1000 Gigabit NIC", "e1000_hw.rs")
        }
        (0x80EE, 0xBEEF) | (0x1234, 0x1111) | (0x15AD, 0x0405) => {
            ("VirtualBox VMSVGA/Bochs GPU", "fb.rs + gpu_virtio.rs")
        }
        (0x80EE, 0xCAFE) => ("VirtualBox Guest Service", "wdm_pnp.rs"),
        (0x8086, 0x2829) | (0x8086, 0x7111) => ("Intel SATA AHCI / IDE", "ahci.rs"),
        (0x8086, 0x1237) | (0x8086, 0x29C0) => ("Intel Host PCI Bridge", "pci.rs + pcie_ecam.rs"),
        (0x8086, 0x7000) | (0x8086, 0x7110) => ("Intel ISA / LPC Bridge", "pic8259.rs + ps2_hw.rs"),
        (0x8086, 0x7113) => ("Intel ACPI Power Mgmt", "acpi.rs + nt_power.rs"),
        (0x8086, 0x2415) | (0x8086, 0x2668) => ("Intel HD / AC97 Audio", "audio_hda.rs"),
        (0x106B, 0x003F) | (0x8086, 0x1E31) => ("USB OHCI / xHCI Host", "usb_xhci.rs"),
        _ => match class_code {
            0x01 => ("Storage Controller", "ahci.rs / nvme.rs"),
            0x02 => ("Network Controller", "e1000_hw.rs"),
            0x03 => ("Display / GPU Adapter", "fb.rs + wddm_ddi.rs"),
            0x04 => ("Multimedia Audio Device", "audio_hda.rs"),
            0x06 => ("PCI System Bridge", "pci.rs"),
            0x0C => ("Serial / USB Bus Ctrl", "usb_xhci.rs"),
            _ => ("Generic PCI Device", "wdm_framework.rs"),
        },
    }
}

/// Enumerates live PCI Bus 0 hardware and resolves each device to its AuroraOS driver module.
pub fn discover_live_modules(out: &mut [RecognizedModule; 16]) -> usize {
    let mut devs = [PciDevice::empty(); 16];
    let n = scan_bus0(&mut devs);
    let count = n.min(16);
    for i in 0..count {
        let d = devs[i];
        let (hw, drv) = match_pci_driver(d.vendor_id, d.device_id, d.class_code);
        out[i] = RecognizedModule {
            slot: d.dev,
            vendor_id: d.vendor_id,
            device_id: d.device_id,
            hw_name: hw,
            drv_module: drv,
        };
    }
    count
}
