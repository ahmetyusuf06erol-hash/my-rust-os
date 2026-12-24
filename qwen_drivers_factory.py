import glob
import json
import os
import subprocess
import time
import urllib.request

OLLAMA_URL = "http://127.0.0.1:11434/api/chat"
MODEL = "qwen2.5-coder:14b-instruct-q3_K_M"
ROOT = r"C:\Users\Ahmet\.gemini\antigravity\scratch\my-rust-os"
DRV_DIR = os.path.join(ROOT, "src", "drivers")
MAIN_RS = os.path.join(ROOT, "src", "main.rs")

SYS = (
    "You are a Rust no_std x86_64 OS hardware & GPU driver engineer. "
    "Return ONLY raw Rust code (no markdown fences, no explanations, no std, no alloc, no inline asm). "
    "Use core:: only. Keep every file concise (25-55 lines), clean, and guaranteed to compile in Rust 2021 no_std."
)

TASKS = [
    ("pcie_ecam.rs", "Write a Rust no_std PCIe ECAM (Enhanced Configuration Access Mechanism) address calculator: pub const fn ecam_addr(base: u64, bus: u8, dev: u8, func: u8, offset: u16) -> u64 (base + ((bus as u64)<<20) + ((dev as u64)<<15) + ((func as u64)<<12) + (offset as u64 & 0xFFF)) and pub const fn is_valid_vendor(v: u16) -> bool (v != 0 && v != 0xFFFF)."),
    ("pcie_bar.rs", "Write a Rust no_std PCIe Base Address Register (BAR) decoder: #[derive(Copy, Clone, PartialEq, Eq)] pub enum BarKind { Memory32, Memory64, IoPort } #[derive(Copy, Clone)] pub struct PciBar { pub kind: BarKind, pub base: u64, pub prefetchable: bool } and pub const fn decode_bar32(raw: u32) -> PciBar."),
    ("pcie_msix.rs", "Write a Rust no_std PCIe MSI/MSI-X interrupt capability table: pub const PCI_CAP_MSI: u8 = 0x05; pub const PCI_CAP_MSIX: u8 = 0x11; #[derive(Copy, Clone)] pub struct MsixEntry { pub msg_addr: u64, pub msg_data: u32, pub masked: bool } with pub const fn masked_entry() -> Self and pub fn unmask(&mut self, addr: u64, data: u32)."),
    ("dma_sg.rs", "Write a Rust no_std DMA Scatter-Gather List (used by GPU/NVMe/NIC drivers): #[derive(Copy, Clone)] pub struct SgSegment { pub phys_addr: u64, pub len: u32 } pub struct SgList { segs: [SgSegment; 16], count: usize } with pub const fn new() -> Self, pub fn push(&mut self, phys: u64, len: u32) -> bool, pub fn total_bytes(&self) -> u64."),
    ("iommu_vtd.rs", "Write a Rust no_std Intel VT-d / AMD-Vi IOMMU DMA remapping domain tracker: #[derive(Copy, Clone)] pub struct IommuDomain { pub active: bool, pub domain_id: u16, pub pml4_phys: u64 } pub struct IommuTable { domains: [IommuDomain; 8] } with pub const fn new() -> Self, pub fn create_domain(&mut self, id: u16, pml4: u64) -> bool."),
    ("mmio_region.rs", "Write a Rust no_std safe MMIO register window descriptor (no raw deref): #[derive(Copy, Clone)] pub struct MmioWindow { pub base: u64, pub size: usize } with pub const fn new(base: u64, size: usize) -> Self, pub const fn offset_addr(&self, off: usize) -> Option<u64> (checks off + 4 <= size)."),
    ("gpu_vendor.rs", "Write a Rust no_std GPU PCI Vendor ID & architecture classifier: pub const VENDOR_NVIDIA: u16 = 0x10DE; pub const VENDOR_AMD: u16 = 0x1002; pub const VENDOR_INTEL: u16 = 0x8086; #[derive(Copy, Clone, PartialEq, Eq)] pub enum GpuVendor { Nvidia, Amd, Intel, Virtual, Unknown } and pub const fn classify_gpu(vendor: u16) -> GpuVendor."),
    ("gpu_nvidia.rs", "Write a Rust no_std NVIDIA GPU (0x10DE) PCIe BAR0/MMIO register definitions & architecture matcher: pub const NV_PMC_BOOT_0: usize = 0x000000; pub const NV_PBUS_PCI_NV_0: usize = 0x001800; pub const NV_PFB_CSTATUS: usize = 0x10020C; #[derive(Copy, Clone, PartialEq, Eq)] pub enum NvArch { Turing, Ampere, Ada, Blackwell, Legacy } pub fn decode_nv_arch(device_id: u16) -> NvArch."),
    ("gpu_amd.rs", "Write a Rust no_std AMD Radeon GPU (0x1002) PCIe MMIO register definitions & RDNA matcher: pub const AMD_MM_INDEX: usize = 0x0000; pub const AMD_MM_DATA: usize = 0x0004; pub const AMD_GRBM_STATUS: usize = 0x8010; #[derive(Copy, Clone, PartialEq, Eq)] pub enum AmdArch { Gcn, Rdna1, Rdna2, Rdna3, Rdna4, Legacy } pub fn decode_amd_arch(device_id: u16) -> AmdArch."),
    ("gpu_intel.rs", "Write a Rust no_std Intel Arc/UHD GPU (0x8086) MMIO & ring buffer descriptor: pub const INTEL_GTT_BASE_OFFSET: usize = 0x800000; pub const INTEL_RCS0_RING_HEAD: usize = 0x02034; pub const INTEL_RCS0_RING_TAIL: usize = 0x02030; #[derive(Copy, Clone)] pub struct IntelGpuInfo { pub device_id: u16, pub bar0: u64, pub bar2_vram: u64 } with pub const fn empty() -> Self."),
    ("wddm_ddi.rs", "Write a Rust no_std Windows WDDM (dxgkrnl.sys) Display Driver Interface descriptor: pub const WDDM_VER_2_0: u32 = 0x2000; pub const WDDM_VER_3_0: u32 = 0x3000; #[derive(Copy, Clone)] pub struct WddmAdapter { pub vendor_id: u16, pub device_id: u16, pub vram_mb: u32, pub wddm_ver: u32 } with pub const fn new(vendor_id: u16, device_id: u16, vram_mb: u32) -> Self."),
    ("wddm_cmdbuf.rs", "Write a Rust no_std GPU Command Submission Ring Buffer (WDDM DMA packet queue): #[derive(Copy, Clone)] pub struct GpuCmdPacket { pub opcode: u16, pub flags: u16, pub gpu_va: u64, pub fence_id: u64 } pub struct GpuCmdRing { ring: [GpuCmdPacket; 16], head: usize, tail: usize, count: usize } with pub const fn new() -> Self, pub fn submit(&mut self, pkt: GpuCmdPacket) -> bool, pub fn pop(&mut self) -> Option<GpuCmdPacket>."),
    ("wddm_fence.rs", "Write a Rust no_std GPU Timeline Fence synchronization object: pub struct GpuFence { pub completed: u64, pub submitted: u64 } with pub const fn new() -> Self, pub fn next_signal(&mut self) -> u64, pub fn mark_completed(&mut self, val: u64), pub fn is_signaled(&self, val: u64) -> bool."),
    ("wddm_vram.rs", "Write a Rust no_std GPU VRAM Slab Allocator metadata (for textures/framebuffers): #[derive(Copy, Clone)] pub struct VramAlloc { pub used: bool, pub offset: u64, pub size: u64 } pub struct VramManager { allocs: [VramAlloc; 16], total: u64, cursor: u64 } with pub const fn new(total_bytes: u64) -> Self, pub fn alloc(&mut self, size: u64) -> Option<u64>, pub fn used_bytes(&self) -> u64."),
    ("wdm_framework.rs", "Write a Rust no_std Windows WDM/KMDF (.sys) Driver Loader & Dispatch Table: pub const STATUS_SUCCESS: i32 = 0; pub const STATUS_UNSUCCESSFUL: i32 = -1073741823; #[derive(Copy, Clone)] pub struct WdmDriver { pub loaded: bool, pub vendor_id: u16, pub device_id: u16, pub entry_rva: u32 } pub struct WdmManager { drivers: [WdmDriver; 16] } with pub const fn new() -> Self, pub fn register_sys(&mut self, vendor: u16, dev: u16, entry: u32) -> bool, pub fn find_for_pci(&self, vendor: u16, dev: u16) -> Option<WdmDriver>."),
    ("wdm_pnp.rs", "Write a Rust no_std Windows Plug-and-Play (PnP) Device State Machine: #[derive(Copy, Clone, PartialEq, Eq)] pub enum PnpState { Detected, DriverBound, Started, Stopped, Removed } #[derive(Copy, Clone)] pub struct PnpNode { pub bus: u8, pub slot: u8, pub state: PnpState } with pub const fn new(bus: u8, slot: u8) -> Self, pub fn start(&mut self), pub fn stop(&mut self)."),
    ("bus_i2c_edid.rs", "Write a Rust no_std Monitor DDC/I2C EDID 1.4 Header Validator (for display resolution auto-detect): pub fn is_valid_edid_header(buf: &[u8]) -> bool (checks buf.len() >= 8 && buf[0..8] == [0x00,0xFF,0xFF,0xFF,0xFF,0xFF,0xFF,0x00]) and pub fn edid_checksum_ok(buf: &[u8]) -> bool (128-byte wrapping sum == 0)."),
    ("bus_acpi_aml.rs", "Write a Rust no_std ACPI MADT/MCFG table signature matcher: pub fn is_mcfg(sig: &[u8; 4]) -> bool (sig == b'MCFG'), pub fn is_madt(sig: &[u8; 4]) -> bool (sig == b'APIC'), pub fn is_fadt(sig: &[u8; 4]) -> bool (sig == b'FACP')."),
    ("bus_usb_hub.rs", "Write a Rust no_std USB Root Hub port status decoder: pub const USB_PORT_CONNECTED: u32 = 1 << 0; pub const USB_PORT_ENABLED: u32 = 1 << 1; pub const USB_PORT_RESET: u32 = 1 << 4; pub const fn is_port_ready(status: u32) -> bool."),
    ("bus_sata_fis.rs", "Write a Rust no_std SATA AHCI Frame Information Structure (FIS) type constants: pub const FIS_REG_H2D: u8 = 0x27; pub const FIS_REG_D2H: u8 = 0x34; pub const FIS_DMA_SETUP: u8 = 0x41; pub const FIS_DATA: u8 = 0x46; pub fn fis_name(t: u8) -> &'static str."),
    ("bus_nvme_cmd.rs", "Write a Rust no_std NVMe Submission Queue Entry (SQE) builder: pub const NVME_OP_READ: u8 = 0x02; pub const NVME_OP_WRITE: u8 = 0x01; #[derive(Copy, Clone)] pub struct NvmeSqe { pub opcode: u8, pub cid: u16, pub nsid: u32, pub prp1: u64, pub lba: u64, pub blocks: u16 } with pub const fn read_cmd(cid: u16, prp1: u64, lba: u64, blocks: u16) -> Self."),
    ("bus_eth_ring.rs", "Write a Rust no_std Network Card (E1000/Realtek/Intel) TX/RX Descriptor Ring: #[derive(Copy, Clone)] pub struct NicDesc { pub buf_phys: u64, pub len: u16, pub done: bool } pub struct NicRing { descs: [NicDesc; 16], head: usize, tail: usize } with pub const fn new() -> Self, pub fn push_tx(&mut self, phys: u64, len: u16) -> bool."),
    ("bus_hda_codec.rs", "Write a Rust no_std Intel HD Audio CORB/RIRB Codec Verb encoder: pub const fn make_hda_verb(codec: u8, node: u8, verb: u16, payload: u8) -> u32 (((codec as u32 & 0xF) << 28) | ((node as u32) << 20) | ((verb as u32 & 0xFFF) << 8) | (payload as u32))."),
    ("drv_firmware.rs", "Write a Rust no_std Hardware Firmware Blob loader metadata (NVIDIA GSP / AMD PSP / Wi-Fi ucode): #[derive(Copy, Clone)] pub struct FirmwareBlob { pub loaded: bool, pub vendor_id: u16, pub size: usize, pub crc32: u32 } with pub const fn empty() -> Self and pub const fn from_blob(vendor_id: u16, size: usize, crc32: u32) -> Self."),
]


def strip_fences(text: str) -> str:
    s = text.strip()
    if s.startswith("```"):
        lines = s.splitlines()
        if lines and lines[0].startswith("```"):
            lines = lines[1:]
        if lines and lines[-1].strip().startswith("```"):
            lines = lines[:-1]
        s = "\n".join(lines).strip()
    return s + "\n"


def ask_qwen(prompt: str) -> str:
    payload = json.dumps({
        "model": MODEL,
        "stream": False,
        "options": {"num_predict": 650, "temperature": 0.15},
        "messages": [
            {"role": "system", "content": SYS},
            {"role": "user", "content": prompt},
        ],
    }).encode("utf-8")
    req = urllib.request.Request(
        OLLAMA_URL, data=payload, headers={"Content-Type": "application/json"}, method="POST"
    )
    with urllib.request.urlopen(req, timeout=120) as resp:
        return strip_fences(json.loads(resp.read().decode("utf-8"))["message"]["content"])


def rebuild_drivers_mod() -> int:
    os.makedirs(DRV_DIR, exist_ok=True)
    files = sorted(glob.glob(os.path.join(DRV_DIR, "*.rs")))
    mods = [os.path.splitext(os.path.basename(f))[0] for f in files if os.path.basename(f) != "mod.rs"]
    content = "".join(f"#[allow(dead_code)]\npub mod {m};\n" for m in mods)
    with open(os.path.join(DRV_DIR, "mod.rs"), "w", encoding="utf-8") as f:
        f.write(content)
    with open(MAIN_RS, "r", encoding="utf-8") as f:
        main_src = f.read()
    if "mod drivers;" not in main_src:
        main_src = main_src.replace("mod userspace;", "mod drivers;\nmod userspace;", 1)
        with open(MAIN_RS, "w", encoding="utf-8") as f:
            f.write(main_src)
    return len(mods)


def main():
    os.makedirs(DRV_DIR, exist_ok=True)
    t0 = time.time()
    print(f"[Qwen Drivers Factory] Generating {len(TASKS)} hardware/GPU driver modules on local {MODEL}...", flush=True)
    for idx, (fname, prompt) in enumerate(TASKS, 1):
        ts = time.time()
        code = ask_qwen(prompt)
        with open(os.path.join(DRV_DIR, fname), "w", encoding="utf-8") as f:
            f.write(code)
        print(f"  [{idx:02d}/{len(TASKS)}] {fname} ({len(code)}B) in {time.time()-ts:.2f}s", flush=True)

    d_mods = rebuild_drivers_mod()
    print(f"[Qwen Drivers Factory] Registered {d_mods} driver modules (206 total!). Compiling...", flush=True)

    for attempt in range(1, 5):
        res = subprocess.run(
            ["cargo", "build", "--release", "--target", "x86_64-unknown-uefi"],
            cwd=ROOT, capture_output=True, text=True
        )
        if res.returncode == 0:
            print(f"[Qwen Drivers Factory] BUILD PASSED (0 errors, {182 + d_mods} total modules) on attempt {attempt}!", flush=True)
            vdi = subprocess.run(["python", "make_disk.py"], cwd=ROOT, capture_output=True, text=True)
            print(vdi.stdout.strip(), flush=True)
            print(f"[Qwen Drivers Factory] ALL DONE in {time.time()-t0:.2f}s!", flush=True)
            return

        err_text = res.stderr
        bad_files = set()
        for line in err_text.splitlines():
            if "src\\drivers\\" in line:
                part = line.split("src\\drivers\\")[1].split(":")[0].strip()
                if part.endswith(".rs"):
                    bad_files.add(part)
        print(f"[Qwen Drivers Factory] Attempt {attempt} failed in {sorted(bad_files)}. Self-fixing locally...", flush=True)
        for bf in sorted(bad_files):
            path = os.path.join(DRV_DIR, bf)
            with open(path, "r", encoding="utf-8") as f:
                cur = f.read()
            fix_prompt = (
                f"Fix all Rust no_std compiler errors in {bf}. Return ONLY the complete fixed Rust file.\n\n"
                f"Current code:\n{cur}\n\nCompiler error:\n{err_text[:1800]}"
            )
            fixed = ask_qwen(fix_prompt)
            with open(path, "w", encoding="utf-8") as f:
                f.write(fixed)
            print(f"  [Self-Fix] Patched {bf}", flush=True)

    print("[Qwen Drivers Factory] Build still has errors after 4 local self-fix rounds.", flush=True)


if __name__ == "__main__":
    main()

