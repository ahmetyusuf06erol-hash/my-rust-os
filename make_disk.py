import math
import os
import struct
import subprocess
import sys

SECTOR_SIZE = 512
PART_START_LBA = 2048
TOTAL_SECTORS = 69632  # ~34 MB (valid FAT32: > 65525 clusters)
PART_SECTORS = TOTAL_SECTORS - PART_START_LBA

RESERVED_SECTORS = 32
NUM_FATS = 2
SECTORS_PER_CLUSTER = 1
DATA_SECTORS_EST = PART_SECTORS - RESERVED_SECTORS
FAT_SECTORS = math.ceil((DATA_SECTORS_EST * 4) / SECTOR_SIZE)
ROOT_CLUSTER = 2


def write_fat_entry(buf: bytearray, fat_offset: int, cluster: int, value: int) -> None:
    struct.pack_into("<I", buf, fat_offset + cluster * 4, value & 0x0FFFFFFF)


def make_dir_entry(name83: bytes, attr: int, cluster: int, size: int) -> bytes:
    entry = bytearray(32)
    entry[0:11] = name83
    entry[11] = attr
    struct.pack_into("<H", entry, 20, (cluster >> 16) & 0xFFFF)
    struct.pack_into("<H", entry, 26, cluster & 0xFFFF)
    struct.pack_into("<I", entry, 28, size)
    return bytes(entry)


def build_real_pe(is_64: bool) -> bytes:
    """Build a spec-compliant Windows PE32 (32-bit) or PE32+ (64-bit) binary with .text & .rdata sections."""
    buf = bytearray(1024)
    # DOS header
    buf[0:2] = b"MZ"
    struct.pack_into("<I", buf, 0x3C, 0x80)  # e_lfanew = 0x80

    pe = 0x80
    buf[pe:pe + 4] = b"PE\x00\x00"

    coff = pe + 4
    opt_size = 240 if is_64 else 224
    machine = 0x8664 if is_64 else 0x014C
    struct.pack_into("<HHIIIHH", buf, coff, machine, 2, 0, 0, 0, opt_size, 0x0022)

    opt = pe + 24
    if is_64:
        struct.pack_into("<H", buf, opt, 0x020B)  # PE32+
        struct.pack_into("<I", buf, opt + 16, 0x00001000)  # AddressOfEntryPoint
        struct.pack_into("<Q", buf, opt + 24, 0x0000000140000000)  # ImageBase
        struct.pack_into("<H", buf, opt + 68, 2)  # Subsystem: Windows GUI
        struct.pack_into("<I", buf, opt + 108, 16)  # NumberOfRvaAndSizes
        # DataDirectory[1] (Import Table) at opt + 120 -> RVA 0x2000, Size 40
        struct.pack_into("<II", buf, opt + 120, 0x2000, 40)
    else:
        struct.pack_into("<H", buf, opt, 0x010B)  # PE32
        struct.pack_into("<I", buf, opt + 16, 0x00001000)  # AddressOfEntryPoint
        struct.pack_into("<I", buf, opt + 28, 0x00400000)  # ImageBase
        struct.pack_into("<H", buf, opt + 68, 3)  # Subsystem: Windows Console

    # Section Headers immediately follow Optional Header
    sec_off = opt + opt_size
    # Section 1: .text (raw offset 0x200, size 0x100)
    buf[sec_off:sec_off + 8] = b".text\x00\x00\x00"
    struct.pack_into("<IIII", buf, sec_off + 8, 0x100, 0x1000, 0x100, 0x200)
    struct.pack_into("<I", buf, sec_off + 36, 0x60000020)  # CODE | EXEC | READ

    # Section 2: .rdata (raw offset 0x300, size 0x100)
    sec2 = sec_off + 40
    buf[sec2:sec2 + 8] = b".rdata\x00\x00"
    struct.pack_into("<IIII", buf, sec2 + 8, 0x100, 0x2000, 0x100, 0x300)
    struct.pack_into("<I", buf, sec2 + 36, 0x40000040)  # INITIALIZED_DATA | READ

    if is_64:
        # Real x86_64 Win64 code calling IAT[GetStdHandle] & IAT[WriteConsoleA], then returning 0x1337
        code = bytes([
            0x48, 0x83, 0xEC, 0x38,                               # sub rsp, 0x38
            0xB9, 0xF5, 0xFF, 0xFF, 0xFF,                         # mov ecx, -11 (STD_OUTPUT_HANDLE)
            0xFF, 0x15, 0x51, 0x10, 0x00, 0x00,                   # call [rip+0x1051] -> IAT[0] (0x2060)
            0x48, 0x89, 0xC1,                                     # mov rcx, rax
            0x48, 0x8D, 0x15, 0xA7, 0x10, 0x00, 0x00,             # lea rdx, [rip+0x10A7] -> msg (0x20C0)
            0x41, 0xB8, 0x28, 0x00, 0x00, 0x00,                   # mov r8d, 40
            0x4C, 0x8D, 0x4C, 0x24, 0x28,                         # lea r9, [rsp+0x28] (&written)
            0x48, 0xC7, 0x44, 0x24, 0x20, 0x00, 0x00, 0x00, 0x00, # mov qword ptr [rsp+0x20], 0
            0xFF, 0x15, 0x35, 0x10, 0x00, 0x00,                   # call [rip+0x1035] -> IAT[1] (0x2068)
            0xB8, 0x37, 0x13, 0x00, 0x00,                         # mov eax, 0x1337
            0x48, 0x83, 0xC4, 0x38,                               # add rsp, 0x38
            0xC3,                                                 # ret
        ])
        buf[0x200:0x200 + len(code)] = code

        # .rdata at raw 0x300 (RVA 0x2000): Real PE Import Table for kernel32.dll
        rd = 0x300
        # IMAGE_IMPORT_DESCRIPTOR: OrigFirstThunk=0x2040, TimeDate=0, Forwarder=0, Name=0x2080, FirstThunk=0x2060
        struct.pack_into("<IIIII", buf, rd + 0x00, 0x2040, 0, 0, 0x2080, 0x2060)
        # ILT (OriginalFirstThunk at RVA 0x2040)
        struct.pack_into("<QQQ", buf, rd + 0x40, 0x2090, 0x20A8, 0)
        # IAT (FirstThunk at RVA 0x2060 — patched live by AuroraOS kernel!)
        struct.pack_into("<QQQ", buf, rd + 0x60, 0x2090, 0x20A8, 0)
        # DLL & Function Names
        buf[rd + 0x80:rd + 0x80 + 13] = b"kernel32.dll\x00"
        buf[rd + 0x90:rd + 0x90 + 15] = b"\x00\x00GetStdHandle\x00"
        buf[rd + 0xA8:rd + 0xA8 + 16] = b"\x00\x00WriteConsoleA\x00"
        msg = b"Hello from real Win64 IAT WriteConsoleA!\x00"
        buf[rd + 0xC0:rd + 0xC0 + len(msg)] = msg
    else:
        # Real x86-32 machine code: mov eax, 0x1000; add eax, 0x337; push eax; pop ecx; ret
        buf[0x200:0x20D] = b"\xB8\x00\x10\x00\x00\x05\x37\x03\x00\x00\x50\x59\xC3"
        msg = b"Hello from AuroraOS PE32!\x00"
        buf[0x300:0x300 + len(msg)] = msg
    return bytes(buf)


def build_msgbox_pe64() -> bytes:
    """Build a real 64-bit Windows GUI PE32+ exe importing user32.dll!MessageBoxA."""
    buf = bytearray(1024)
    buf[0:2] = b"MZ"
    struct.pack_into("<I", buf, 0x3C, 0x80)
    pe = 0x80
    buf[pe:pe + 4] = b"PE\x00\x00"
    struct.pack_into("<HHIIIHH", buf, pe + 4, 0x8664, 2, 0, 0, 0, 240, 0x0022)
    opt = pe + 24
    struct.pack_into("<H", buf, opt, 0x020B)
    struct.pack_into("<I", buf, opt + 16, 0x00001000)
    struct.pack_into("<Q", buf, opt + 24, 0x0000000140000000)
    struct.pack_into("<H", buf, opt + 68, 2)  # GUI
    struct.pack_into("<I", buf, opt + 108, 16)
    struct.pack_into("<II", buf, opt + 120, 0x2000, 40)

    sec1 = opt + 240
    buf[sec1:sec1 + 8] = b".text\x00\x00\x00"
    struct.pack_into("<IIII", buf, sec1 + 8, 0x100, 0x1000, 0x100, 0x200)
    struct.pack_into("<I", buf, sec1 + 36, 0x60000020)

    sec2 = sec1 + 40
    buf[sec2:sec2 + 8] = b".rdata\x00\x00"
    struct.pack_into("<IIII", buf, sec2 + 8, 0x100, 0x2000, 0x100, 0x300)
    struct.pack_into("<I", buf, sec2 + 36, 0x40000040)

    # x86_64 Win64: MessageBoxA(NULL, msg, caption, MB_OK)
    code = bytes([
        0x48, 0x83, 0xEC, 0x28,                         # sub rsp, 0x28
        0x31, 0xC9,                                     # xor ecx, ecx
        0x48, 0x8D, 0x15, 0xA3, 0x10, 0x00, 0x00,       # lea rdx, [rip+0x10A3] -> 0x20B0
        0x4C, 0x8D, 0x05, 0xCC, 0x10, 0x00, 0x00,       # lea r8,  [rip+0x10CC] -> 0x20E0
        0x45, 0x31, 0xC9,                               # xor r9d, r9d
        0xFF, 0x15, 0x43, 0x10, 0x00, 0x00,             # call [rip+0x1043] -> IAT[0] (0x2060)
        0x48, 0x83, 0xC4, 0x28,                         # add rsp, 0x28
        0xC3,                                           # ret
    ])
    buf[0x200:0x200 + len(code)] = code

    rd = 0x300
    struct.pack_into("<IIIII", buf, rd + 0x00, 0x2040, 0, 0, 0x2080, 0x2060)
    struct.pack_into("<QQ", buf, rd + 0x40, 0x2090, 0)
    struct.pack_into("<QQ", buf, rd + 0x60, 0x2090, 0)
    buf[rd + 0x80:rd + 0x80 + 11] = b"user32.dll\x00"
    buf[rd + 0x90:rd + 0x90 + 14] = b"\x00\x00MessageBoxA\x00"
    msg = b"MessageBoxA called from MSGBOX64.EXE!\x00"
    cap = b"AuroraOS Win32 GUI\x00"
    buf[rd + 0xB0:rd + 0xB0 + len(msg)] = msg
    buf[rd + 0xE0:rd + 0xE0 + len(cap)] = cap
    return bytes(buf)


def build_aurora_dll64() -> bytes:
    """Build a real 64-bit Windows PE32+ DLL exporting AuroraAdd(a,b) and AuroraVersion()."""
    buf = bytearray(1024)
    buf[0:2] = b"MZ"
    struct.pack_into("<I", buf, 0x3C, 0x80)
    pe = 0x80
    buf[pe:pe + 4] = b"PE\x00\x00"
    # Characteristics 0x2022 = EXECUTABLE_IMAGE | LARGE_ADDRESS_AWARE | DLL
    struct.pack_into("<HHIIIHH", buf, pe + 4, 0x8664, 2, 0, 0, 0, 240, 0x2022)
    opt = pe + 24
    struct.pack_into("<H", buf, opt, 0x020B)
    struct.pack_into("<I", buf, opt + 16, 0x00001000)
    struct.pack_into("<Q", buf, opt + 24, 0x0000000180000000)
    struct.pack_into("<H", buf, opt + 68, 2)
    struct.pack_into("<I", buf, opt + 108, 16)
    # DataDirectory[0] (Export Directory) at opt + 112 -> RVA 0x2000, Size 160
    struct.pack_into("<II", buf, opt + 112, 0x2000, 160)

    sec1 = opt + 240
    buf[sec1:sec1 + 8] = b".text\x00\x00\x00"
    struct.pack_into("<IIII", buf, sec1 + 8, 0x100, 0x1000, 0x100, 0x200)
    struct.pack_into("<I", buf, sec1 + 36, 0x60000020)

    sec2 = sec1 + 40
    buf[sec2:sec2 + 8] = b".edata\x00\x00"
    struct.pack_into("<IIII", buf, sec2 + 8, 0x100, 0x2000, 0x100, 0x300)
    struct.pack_into("<I", buf, sec2 + 36, 0x40000040)

    # Exported x86_64 functions in .text (RVA 0x1000 & 0x1010):
    # 0x1000: AuroraAdd(rcx, rdx) -> lea eax, [rcx + rdx]; ret
    buf[0x200:0x204] = bytes([0x8D, 0x04, 0x11, 0xC3])
    # 0x1010: AuroraVersion() -> mov eax, 8; ret
    buf[0x210:0x216] = bytes([0xB8, 0x08, 0x00, 0x00, 0x00, 0xC3])

    # IMAGE_EXPORT_DIRECTORY at raw 0x300 (RVA 0x2000)
    ed = 0x300
    struct.pack_into("<IIHHIIIIIII", buf, ed,
                     0, 0, 0, 0,
                     0x2050,  # Name RVA ("AURORA.DLL")
                     1,       # Base ordinal
                     2,       # NumberOfFunctions
                     2,       # NumberOfNames
                     0x2030,  # AddressOfFunctions RVA
                     0x2038,  # AddressOfNames RVA
                     0x2040)  # AddressOfNameOrdinals RVA
    struct.pack_into("<II", buf, ed + 0x30, 0x1000, 0x1010)  # Func RVAs
    struct.pack_into("<II", buf, ed + 0x38, 0x2060, 0x2070)  # Name RVAs
    struct.pack_into("<HH", buf, ed + 0x40, 0, 1)            # Ordinals
    buf[ed + 0x50:ed + 0x5B] = b"AURORA.DLL\x00"
    buf[ed + 0x60:ed + 0x6A] = b"AuroraAdd\x00"
    buf[ed + 0x70:ed + 0x7E] = b"AuroraVersion\x00"
    return bytes(buf)


def build_dllapp_pe64() -> bytes:
    """Build a real 64-bit Windows .exe that dynamically imports AURORA.DLL!AuroraAdd & AuroraVersion."""
    buf = bytearray(1024)
    buf[0:2] = b"MZ"
    struct.pack_into("<I", buf, 0x3C, 0x80)
    pe = 0x80
    buf[pe:pe + 4] = b"PE\x00\x00"
    struct.pack_into("<HHIIIHH", buf, pe + 4, 0x8664, 2, 0, 0, 0, 240, 0x0022)
    opt = pe + 24
    struct.pack_into("<H", buf, opt, 0x020B)
    struct.pack_into("<I", buf, opt + 16, 0x00001000)
    struct.pack_into("<Q", buf, opt + 24, 0x0000000140000000)
    struct.pack_into("<H", buf, opt + 68, 3)
    struct.pack_into("<I", buf, opt + 108, 16)
    struct.pack_into("<II", buf, opt + 120, 0x2000, 40)

    sec1 = opt + 240
    buf[sec1:sec1 + 8] = b".text\x00\x00\x00"
    struct.pack_into("<IIII", buf, sec1 + 8, 0x100, 0x1000, 0x100, 0x200)
    struct.pack_into("<I", buf, sec1 + 36, 0x60000020)

    sec2 = sec1 + 40
    buf[sec2:sec2 + 8] = b".rdata\x00\x00"
    struct.pack_into("<IIII", buf, sec2 + 8, 0x100, 0x2000, 0x100, 0x300)
    struct.pack_into("<I", buf, sec2 + 36, 0x40000040)

    # Calls AURORA.DLL!AuroraAdd(100, 234) [=334] + AURORA.DLL!AuroraVersion() [=8] => returns 342 (0x156)!
    code = bytes([
        0x48, 0x83, 0xEC, 0x28,                   # sub rsp, 0x28
        0xB9, 0x64, 0x00, 0x00, 0x00,             # mov ecx, 100
        0xBA, 0xEA, 0x00, 0x00, 0x00,             # mov edx, 234
        0xFF, 0x15, 0x4C, 0x10, 0x00, 0x00,       # call [rip+0x104C] -> IAT[0] (0x2060 AuroraAdd)
        0x89, 0x44, 0x24, 0x20,                   # mov [rsp+0x20], eax
        0xFF, 0x15, 0x4A, 0x10, 0x00, 0x00,       # call [rip+0x104A] -> IAT[1] (0x2068 AuroraVersion)
        0x03, 0x44, 0x24, 0x20,                   # add eax, [rsp+0x20]
        0x48, 0x83, 0xC4, 0x28,                   # add rsp, 0x28
        0xC3,                                     # ret
    ])
    buf[0x200:0x200 + len(code)] = code

    rd = 0x300
    struct.pack_into("<IIIII", buf, rd + 0x00, 0x2040, 0, 0, 0x2080, 0x2060)
    struct.pack_into("<QQQ", buf, rd + 0x40, 0x2090, 0x20A0, 0)
    struct.pack_into("<QQQ", buf, rd + 0x60, 0x2090, 0x20A0, 0)
    buf[rd + 0x80:rd + 0x8B] = b"AURORA.DLL\x00"
    buf[rd + 0x90:rd + 0x9C] = b"\x00\x00AuroraAdd\x00"
    buf[rd + 0xA0:rd + 0xB0] = b"\x00\x00AuroraVersion\x00"
    return bytes(buf)


def main() -> None:
    efi_path = os.path.join("target", "x86_64-unknown-uefi", "release", "my-rust-os.efi")
    if not os.path.exists(efi_path):
        print(f"ERROR: {efi_path} not found", file=sys.stderr)
        sys.exit(1)

    with open(efi_path, "rb") as f:
        efi_data = f.read()

    hello64 = build_real_pe(True)
    hello32 = build_real_pe(False)
    msgbox64 = build_msgbox_pe64()
    aurora_dll = build_aurora_dll64()
    dllapp64 = build_dllapp_pe64()

    img = bytearray(TOTAL_SECTORS * SECTOR_SIZE)

    # 1. MBR with 1st partition (FAT32 LBA = 0x0C)
    struct.pack_into("<B3sB3sII", img, 446, 0x80, b"\x00\x00\x00", 0x0C, b"\x00\x00\x00", PART_START_LBA, PART_SECTORS)
    struct.pack_into("<H", img, 510, 0xAA55)

    part_off = PART_START_LBA * SECTOR_SIZE

    # 2. FAT32 Boot Sector
    struct.pack_into("<3s8sHBHBHHBHHHII", img, part_off,
                     b"\xEB\x58\x90", b"AURORAOS",
                     SECTOR_SIZE, SECTORS_PER_CLUSTER, RESERVED_SECTORS, NUM_FATS,
                     0, 0, 0xF8, 0, 63, 255, PART_START_LBA, PART_SECTORS)
    struct.pack_into("<IHHIHH12sBBBI11s8s", img, part_off + 36,
                     FAT_SECTORS, 0, 0, ROOT_CLUSTER, 1, 6,
                     b"\x00" * 12, 0x80, 0, 0x29, 0x20261224, b"AURORAOS   ", b"FAT32   ")
    struct.pack_into("<H", img, part_off + 510, 0xAA55)

    fsinfo_off = part_off + SECTOR_SIZE
    struct.pack_into("<I", img, fsinfo_off, 0x41615252)
    struct.pack_into("<I", img, fsinfo_off + 484, 0x61417272)
    struct.pack_into("<I", img, fsinfo_off + 488, 0xFFFFFFFF)
    struct.pack_into("<I", img, fsinfo_off + 492, 0xFFFFFFFF)
    struct.pack_into("<H", img, fsinfo_off + 510, 0xAA55)

    fat1_off = part_off + RESERVED_SECTORS * SECTOR_SIZE
    fat2_off = fat1_off + FAT_SECTORS * SECTOR_SIZE
    data_off = part_off + (RESERVED_SECTORS + NUM_FATS * FAT_SECTORS) * SECTOR_SIZE
    cluster_size = SECTORS_PER_CLUSTER * SECTOR_SIZE

    def cluster_off(c: int) -> int:
        return data_off + (c - 2) * cluster_size

    def write_chain(start_cluster: int, payload: bytes) -> int:
        count = max(1, math.ceil(len(payload) / cluster_size))
        for i in range(count):
            c = start_cluster + i
            nxt = (c + 1) if (i + 1 < count) else 0x0FFFFFFF
            for f_off in (fat1_off, fat2_off):
                write_fat_entry(img, f_off, c, nxt)
            chunk = payload[i * cluster_size:(i + 1) * cluster_size]
            c_off = cluster_off(c)
            img[c_off:c_off + len(chunk)] = chunk
        return start_cluster + count

    # Reserve directory clusters: 2=Root, 3=/EFI, 4=/EFI/BOOT, 5=/APPS
    for f_off in (fat1_off, fat2_off):
        write_fat_entry(img, f_off, 0, 0x0FFFFFF8)
        write_fat_entry(img, f_off, 1, 0x0FFFFFFF)
        for d in (2, 3, 4, 5):
            write_fat_entry(img, f_off, d, 0x0FFFFFFF)

    # Write file data chains cleanly without cluster overlap
    next_c = 6
    efi_start = next_c
    next_c = write_chain(efi_start, efi_data)
    h64_start = next_c
    next_c = write_chain(h64_start, hello64)
    h32_start = next_c
    next_c = write_chain(h32_start, hello32)
    mb64_start = next_c
    next_c = write_chain(mb64_start, msgbox64)
    dll_start = next_c
    next_c = write_chain(dll_start, aurora_dll)
    da_start = next_c
    next_c = write_chain(da_start, dllapp64)
    sysinfo6 = build_sysinfo_pe64()
    si_start = next_c
    next_c = write_chain(si_start, sysinfo6)

    # Cluster 2: Root -> EFI, APPS
    root_off = cluster_off(2)
    img[root_off:root_off + 32] = make_dir_entry(b"EFI        ", 0x10, 3, 0)
    img[root_off + 32:root_off + 64] = make_dir_entry(b"APPS       ", 0x10, 5, 0)

    # Cluster 3: /EFI -> ., .., BOOT
    efi_dir = cluster_off(3)
    img[efi_dir:efi_dir + 32] = make_dir_entry(b".          ", 0x10, 3, 0)
    img[efi_dir + 32:efi_dir + 64] = make_dir_entry(b"..         ", 0x10, 0, 0)
    img[efi_dir + 64:efi_dir + 96] = make_dir_entry(b"BOOT       ", 0x10, 4, 0)

    # Cluster 4: /EFI/BOOT -> ., .., BOOTX64.EFI
    boot_dir = cluster_off(4)
    img[boot_dir:boot_dir + 32] = make_dir_entry(b".          ", 0x10, 4, 0)
    img[boot_dir + 32:boot_dir + 64] = make_dir_entry(b"..         ", 0x10, 3, 0)
    img[boot_dir + 64:boot_dir + 96] = make_dir_entry(b"BOOTX64 EFI", 0x20, efi_start, len(efi_data))

    # Cluster 5: /APPS -> ., .., HELLO64.EXE, HELLO32.EXE, MSGBOX64.EXE
    apps_dir = cluster_off(5)
    img[apps_dir:apps_dir + 32] = make_dir_entry(b".          ", 0x10, 5, 0)
    img[apps_dir + 32:apps_dir + 64] = make_dir_entry(b"..         ", 0x10, 0, 0)
    img[apps_dir + 64:apps_dir + 96] = make_dir_entry(b"HELLO64 EXE", 0x20, h64_start, len(hello64))
    img[apps_dir + 96:apps_dir + 128] = make_dir_entry(b"HELLO32 EXE", 0x20, h32_start, len(hello32))
    img[apps_dir + 128:apps_dir + 160] = make_dir_entry(b"MSGBOX64EXE", 0x20, mb64_start, len(msgbox64))
    img[apps_dir + 160:apps_dir + 192] = make_dir_entry(b"AURORA  DLL", 0x20, dll_start, len(aurora_dll))
    img[apps_dir + 192:apps_dir + 224] = make_dir_entry(b"DLLAPP64EXE", 0x20, da_start, len(dllapp64))
    img[apps_dir + 224:apps_dir + 256] = make_dir_entry(b"SYSINFO6EXE", 0x20, si_start, len(sysinfo6))

    img_path = "my-rust-os.img"
    vdi_path = "my-rust-os.vdi"
    with open(img_path, "wb") as f:
        f.write(img)

    if os.path.exists(vdi_path):
        os.remove(vdi_path)

    vbox = r"C:\Program Files\Oracle\VirtualBox\VBoxManage.exe"
    subprocess.run([vbox, "convertfromraw", img_path, vdi_path, "--format", "VDI"], check=True)
    print(f"Created {vdi_path} with HELLO64, HELLO32, MSGBOX64, AURORA.DLL, DLLAPP64 & SYSINFO6!")


def build_sysinfo_pe64() -> bytes:
    """Real 64-bit Win64 PE32+ exe calling kernel32!GetCurrentProcessId + user32!GetSystemMetrics(0)."""
    buf = bytearray(1024)
    buf[0:2] = b"MZ"
    struct.pack_into("<I", buf, 0x3C, 0x80)
    pe = 0x80
    buf[pe:pe + 4] = b"PE\x00\x00"
    struct.pack_into("<H", buf, pe + 4, 0x8664)
    struct.pack_into("<H", buf, pe + 6, 2)
    struct.pack_into("<H", buf, pe + 20, 240)
    struct.pack_into("<H", buf, pe + 22, 0x0022)
    opt = pe + 24
    struct.pack_into("<H", buf, opt, 0x020B)
    struct.pack_into("<I", buf, opt + 16, 0x1000)
    struct.pack_into("<Q", buf, opt + 24, 0x140000000)
    struct.pack_into("<H", buf, opt + 68, 3)
    struct.pack_into("<I", buf, opt + 108, 16)
    struct.pack_into("<II", buf, opt + 120, 0x2000, 60)

    sec1 = opt + 240
    buf[sec1:sec1 + 8] = b".text\x00\x00\x00"
    struct.pack_into("<IIII", buf, sec1 + 8, 0x100, 0x1000, 0x100, 0x200)
    struct.pack_into("<I", buf, sec1 + 36, 0x60000020)
    sec2 = sec1 + 40
    buf[sec2:sec2 + 8] = b".rdata\x00\x00"
    struct.pack_into("<IIII", buf, sec2 + 8, 0x100, 0x2000, 0x100, 0x300)
    struct.pack_into("<I", buf, sec2 + 36, 0x40000040)

    code = bytes([
        0x48, 0x83, 0xEC, 0x28,
        0xFF, 0x15, 0x66, 0x10, 0x00, 0x00,
        0x89, 0xC3,
        0x31, 0xC9,
        0xFF, 0x15, 0x6C, 0x10, 0x00, 0x00,
        0x01, 0xD8,
        0x48, 0x83, 0xC4, 0x28,
        0xC3,
    ])
    buf[0x200:0x200 + len(code)] = code

    rd = 0x300
    struct.pack_into("<IIIII", buf, rd + 0x00, 0x2050, 0, 0, 0x2090, 0x2070)
    struct.pack_into("<IIIII", buf, rd + 0x14, 0x2060, 0, 0, 0x20A0, 0x2080)
    struct.pack_into("<QQ", buf, rd + 0x50, 0x20B0, 0)
    struct.pack_into("<QQ", buf, rd + 0x60, 0x20D0, 0)
    struct.pack_into("<QQ", buf, rd + 0x70, 0x20B0, 0)
    struct.pack_into("<QQ", buf, rd + 0x80, 0x20D0, 0)
    buf[rd + 0x90:rd + 0x90 + 13] = b"kernel32.dll\x00"
    buf[rd + 0xA0:rd + 0xA0 + 11] = b"user32.dll\x00"
    buf[rd + 0xB0:rd + 0xB0 + 22] = b"\x00\x00GetCurrentProcessId\x00"
    buf[rd + 0xD0:rd + 0xD0 + 19] = b"\x00\x00GetSystemMetrics\x00"
    return bytes(buf)


if __name__ == "__main__":
    main()
