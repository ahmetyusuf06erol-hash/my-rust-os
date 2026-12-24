import json
import os
import time
import urllib.request

OLLAMA_URL = "http://127.0.0.1:11434/api/chat"
MODEL = "qwen2.5-coder:14b-instruct-q3_K_M"
OUT_DIR = r"C:\Users\Ahmet\.gemini\antigravity\scratch\my-rust-os\src\kernel"

SYS = (
    "You are a Rust no_std x86_64 OS kernel engineer. "
    "Return ONLY raw Rust code (no markdown fences, no explanations, no std imports, no alloc). "
    "Use core:: only. Keep every file concise (25-65 lines), clean, idiomatic, and guaranteed to compile in Rust 2021 no_std."
)

TASKS = [
    (
        "idt_handlers.rs",
        "Write a Rust no_std module for x86_64 CPU exception metadata: "
        "pub fn exception_name(vector: u8) -> &'static str (covering 0=#DE, 3=#BP, 6=#UD, 8=#DF, 13=#GP, 14=#PF, default 'EXC'), "
        "pub struct PageFaultFlags { pub present: bool, pub write: bool, pub user: bool, pub reserved: bool, pub instr_fetch: bool }, "
        "and pub const fn decode_pf_error(code: u64) -> PageFaultFlags (bits 0..4)."
    ),
    (
        "pic8259.rs",
        "Write a Rust no_std module for 8259A PIC constants and mask helpers (no asm!): "
        "pub const PIC1_CMD: u16 = 0x20; pub const PIC1_DATA: u16 = 0x21; pub const PIC2_CMD: u16 = 0xA0; pub const PIC2_DATA: u16 = 0xA1; "
        "pub const PIC_EOI: u8 = 0x20; pub const IRQ_OFFSET_MASTER: u8 = 0x20; pub const IRQ_OFFSET_SLAVE: u8 = 0x28; "
        "pub struct PicMask { pub master: u8, pub slave: u8 } with pub const fn new_all_masked() -> Self, "
        "pub fn unmask_irq(&mut self, irq: u8), pub fn mask_irq(&mut self, irq: u8), pub fn is_unmasked(&self, irq: u8) -> bool."
    ),
    (
        "dma.rs",
        "Write a Rust no_std 4KiB physical page frame bitmap allocator: "
        "pub const FRAME_SIZE: usize = 4096; pub struct FrameAllocator { bitmap: [u64; 64], total_frames: usize } "
        "(managing up to 4096 frames = 16 MiB). Implement pub const fn new(total_frames: usize) -> Self, "
        "pub fn alloc_frame(&mut self) -> Option<u64> (returns physical address frame_idx * 4096), "
        "pub fn free_frame(&mut self, phys_addr: u64), and pub fn free_count(&self) -> usize."
    ),
    (
        "fat32_write.rs",
        "Write a Rust no_std FAT32 directory helper: "
        "pub const ATTR_READ_ONLY: u8 = 0x01; pub const ATTR_HIDDEN: u8 = 0x02; pub const ATTR_DIRECTORY: u8 = 0x10; pub const ATTR_ARCHIVE: u8 = 0x20; "
        "pub fn encode_83_name(name: &str) -> [u8; 11] (uppercase ASCII, pad with b' ', split on '.'), "
        "and pub const fn cluster_to_lba(cluster: u32, first_data_lba: u32, sectors_per_cluster: u32) -> u32."
    ),
    (
        "arp.rs",
        "Write a Rust no_std Ethernet & ARP parser: "
        "pub const ETH_TYPE_IPV4: u16 = 0x0800; pub const ETH_TYPE_ARP: u16 = 0x0806; "
        "#[derive(Copy, Clone)] pub struct ArpPacket { pub opcode: u16, pub sender_mac: [u8; 6], pub sender_ip: [u8; 4], pub target_ip: [u8; 4] }. "
        "Implement pub fn parse_arp(buf: &[u8]) -> Option<ArpPacket> (requires buf.len() >= 28, big-endian opcode at 6..8, sender_mac 8..14, sender_ip 14..18, target_ip 24..28) "
        "and pub fn is_request(&self) -> bool (opcode == 1)."
    ),
    (
        "udp.rs",
        "Write a Rust no_std UDP header parser and port table: "
        "#[derive(Copy, Clone)] pub struct UdpHeader { pub src_port: u16, pub dst_port: u16, pub length: u16, pub checksum: u16 }. "
        "Implement pub fn parse_udp(buf: &[u8]) -> Option<UdpHeader> (requires buf.len() >= 8, big-endian fields). "
        "Also pub struct UdpPortTable { ports: [u16; 8] } with pub const fn new() -> Self, pub fn bind(&mut self, port: u16) -> bool, pub fn is_bound(&self, port: u16) -> bool."
    ),
    (
        "nt_token.rs",
        "Write a Rust no_std Windows NT Access Token & Privilege module: "
        "pub const SE_DEBUG_PRIVILEGE: u32 = 1 << 0; pub const SE_SHUTDOWN_PRIVILEGE: u32 = 1 << 1; pub const SE_LOAD_DRIVER_PRIVILEGE: u32 = 1 << 2; "
        "#[derive(Copy, Clone)] pub struct AccessToken { pub uid: u32, pub admin: bool, pub privileges: u32 }. "
        "Implement pub const fn system_token() -> Self (uid=0, admin=true, all privileges), pub const fn user_token(uid: u32) -> Self, "
        "pub fn has_privilege(&self, priv_bit: u32) -> bool, pub fn grant(&mut self, priv_bit: u32)."
    ),
    (
        "nt_pipe.rs",
        "Write a Rust no_std Win32 Named Pipe ring buffer: "
        "pub struct NamedPipe { buf: [u8; 256], head: usize, tail: usize, len: usize }. "
        "Implement pub const fn new() -> Self, pub fn write(&mut self, data: &[u8]) -> usize, "
        "pub fn read(&mut self, out: &mut [u8]) -> usize, pub fn available(&self) -> usize."
    ),
    (
        "nt_console.rs",
        "Write a Rust no_std Win32 Console attributes & cursor state: "
        "pub const FG_BLUE: u16 = 0x0001; pub const FG_GREEN: u16 = 0x0002; pub const FG_RED: u16 = 0x0004; pub const FG_INTENSITY: u16 = 0x0008; "
        "pub struct ConsoleState { pub cols: u16, pub rows: u16, pub cursor_x: u16, pub cursor_y: u16, pub attr: u16 }. "
        "Implement pub const fn new(cols: u16, rows: u16) -> Self, pub fn set_cursor(&mut self, x: u16, y: u16), "
        "pub fn advance(&mut self), pub fn set_attr(&mut self, attr: u16)."
    ),
    (
        "nt_font.rs",
        "Write a Rust no_std bitmap font layout helper: "
        "#[derive(Copy, Clone)] pub struct FontMetrics { pub glyph_w: usize, pub glyph_h: usize, pub line_gap: usize }. "
        "Implement pub const fn default_8x16() -> Self, pub fn measure_width(&self, text: &str) -> usize, "
        "pub fn line_height(&self) -> usize, pub fn max_chars_in_width(&self, max_px: usize) -> usize."
    ),
    (
        "pe32_parser.rs",
        "Write a Rust no_std 32-bit PE32 (WoW64) header parser: "
        "#[derive(Copy, Clone)] pub struct Pe32Info { pub entry_rva: u32, pub image_base: u32, pub size_of_image: u32, pub subsystem: u16, pub num_sections: u16 }. "
        "Implement pub fn parse_pe32(data: &[u8]) -> Option<Pe32Info> checking MZ at 0..2, e_lfanew at 0x3C, PE\\0\\0 signature, "
        "OptionalHeader magic == 0x010B at pe_off+24, entry_rva at opt+16, image_base at opt+28, size_of_image at opt+56, subsystem at opt+68, num_sections at pe_off+6. Check all slice bounds safely."
    ),
    (
        "nt_service.rs",
        "Write a Rust no_std Windows Service Control Manager (SCM) table: "
        "#[derive(Copy, Clone, PartialEq, Eq)] pub enum ServiceState { Stopped, Running, Paused } "
        "#[derive(Copy, Clone)] pub struct ServiceEntry { pub used: bool, pub id: u32, pub state: ServiceState } "
        "pub struct ServiceManager { entries: [ServiceEntry; 16] } "
        "Implement pub const fn new() -> Self, pub fn register(&mut self, id: u32) -> bool, "
        "pub fn start(&mut self, id: u32) -> bool, pub fn stop(&mut self, id: u32) -> bool, pub fn state(&self, id: u32) -> Option<ServiceState>."
    ),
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


def main():
    t0 = time.time()
    print(f"[Qwen Faz 8] Starting 12-module batch on {MODEL}...", flush=True)
    for idx, (fname, prompt) in enumerate(TASKS, 1):
        ts = time.time()
        payload = json.dumps({
            "model": MODEL,
            "stream": False,
            "options": {"num_predict": 700, "temperature": 0.15},
            "messages": [
                {"role": "system", "content": SYS},
                {"role": "user", "content": prompt},
            ],
        }).encode("utf-8")
        req = urllib.request.Request(
            OLLAMA_URL,
            data=payload,
            headers={"Content-Type": "application/json"},
            method="POST",
        )
        with urllib.request.urlopen(req, timeout=120) as resp:
            data = json.loads(resp.read().decode("utf-8"))
        code = strip_fences(data["message"]["content"])
        out_path = os.path.join(OUT_DIR, fname)
        with open(out_path, "w", encoding="utf-8") as f:
            f.write(code)
        print(f"  [{idx:02d}/12] {fname} ({len(code)} bytes) in {time.time()-ts:.2f}s", flush=True)
    print(f"[Qwen Faz 8] ALL 12 MODULES COMPLETE in {time.time()-t0:.2f}s!", flush=True)


if __name__ == "__main__":
    main()

