// Real PE64 (x86_64 Windows .exe) section mapper, Base Relocator,
// Cross-DLL Dynamic Loader (auto-loads external .DLLs like AURORA.DLL from FAT32!) & native CPU executor!

use crate::kernel::dll_loader::{get_proc_address, load_dll64, LoadedDll};
use crate::kernel::fs::{read_file_from_boot_vol, EfiHandle, EfiStatus, HandleProtocolFn};
use crate::kernel::reloc::apply_relocations;
use crate::kernel::win32_abi::{clear_stdout, resolve_win64_fn_addr};

pub type AllocatePagesFn = extern "efiapi" fn(u32, u32, usize, *mut u64) -> EfiStatus;

const ALLOCATE_ANY_PAGES: u32 = 0;
const EFI_LOADER_CODE: u32 = 1;

static mut DLL_TMP_BUF: [u8; 4096] = [0u8; 4096];

pub struct ExecResult {
    pub exit_code: u32,
    pub code_addr: u64,
    pub entry_rva: u32,
    pub iat_patched: usize,
    pub relocs_applied: usize,
    pub dlls_loaded: usize,
}

fn r_u16(b: &[u8], o: usize) -> Result<u16, &'static str> {
    let s = b.get(o..o.checked_add(2).ok_or("overflow")?).ok_or("EOF u16")?;
    Ok(u16::from_le_bytes([s[0], s[1]]))
}

fn r_u32(b: &[u8], o: usize) -> Result<u32, &'static str> {
    let s = b.get(o..o.checked_add(4).ok_or("overflow")?).ok_or("EOF u32")?;
    Ok(u32::from_le_bytes([s[0], s[1], s[2], s[3]]))
}

fn r_u64(b: &[u8], o: usize) -> Result<u64, &'static str> {
    let s = b.get(o..o.checked_add(8).ok_or("overflow")?).ok_or("EOF u64")?;
    Ok(u64::from_le_bytes([s[0], s[1], s[2], s[3], s[4], s[5], s[6], s[7]]))
}

fn read_cstr(image: &[u8], rva: usize) -> &'static str {
    if rva >= image.len() {
        return "";
    }
    let slice = &image[rva..];
    let len = slice.iter().position(|&c| c == 0).unwrap_or(0).min(64);
    core::str::from_utf8(unsafe { core::slice::from_raw_parts(slice.as_ptr(), len) }).unwrap_or("")
}

fn try_load_external_dll(
    dll_name: &str,
    image_handle: EfiHandle,
    handle_protocol: HandleProtocolFn,
    allocate_pages: AllocatePagesFn,
) -> Option<LoadedDll> {
    // Build `\APPS\<DLL_NAME>` path on stack
    let mut path = [0u8; 48];
    let prefix = b"\\APPS\\";
    let mut i = 0;
    for &b in prefix {
        path[i] = b;
        i += 1;
    }
    for &b in dll_name.as_bytes() {
        if i >= path.len() {
            break;
        }
        path[i] = b.to_ascii_uppercase();
        i += 1;
    }
    let path_str = core::str::from_utf8(&path[..i]).ok()?;
    let buf = unsafe { &mut *core::ptr::addr_of_mut!(DLL_TMP_BUF) };
    let n = read_file_from_boot_vol(image_handle, handle_protocol, path_str, buf).ok()?;
    load_dll64(&buf[..n], allocate_pages).ok()
}

pub fn execute_pe64(
    bytes: &[u8],
    image_handle: EfiHandle,
    handle_protocol: HandleProtocolFn,
    allocate_pages: AllocatePagesFn,
) -> Result<ExecResult, &'static str> {
    if bytes.len() < 64 || &bytes[0..2] != b"MZ" {
        return Err("Invalid MZ header");
    }
    let pe = r_u32(bytes, 0x3C)? as usize;
    if bytes.get(pe..pe + 4) != Some(b"PE\0\0") {
        return Err("Invalid PE signature");
    }
    let num_sec = r_u16(bytes, pe + 6)? as usize;
    let opt_size = r_u16(bytes, pe + 20)? as usize;
    let magic = r_u16(bytes, pe + 24)?;
    if magic != 0x020B {
        return Err("Not a 64-bit PE32+ executable");
    }
    let entry_rva = r_u32(bytes, pe + 40)?;
    let preferred_base = r_u64(bytes, pe + 48)?;
    let import_dir_rva = r_u32(bytes, pe + 24 + 120)? as usize;
    let reloc_rva = r_u32(bytes, pe + 24 + 152)? as usize;
    let reloc_size = r_u32(bytes, pe + 24 + 156)? as usize;
    let sec_table = pe + 24 + opt_size;

    let mut base_addr: u64 = 0;
    if allocate_pages(ALLOCATE_ANY_PAGES, EFI_LOADER_CODE, 4, &mut base_addr) != 0 || base_addr == 0 {
        return Err("UEFI AllocatePages(EfiLoaderCode) failed");
    }

    let img_len = 4 * 4096;
    let image = unsafe { core::slice::from_raw_parts_mut(base_addr as *mut u8, img_len) };
    image.fill(0);

    let hdr_copy = bytes.len().min(0x200);
    image[..hdr_copy].copy_from_slice(&bytes[..hdr_copy]);

    for i in 0..num_sec.min(8) {
        let off = sec_table + i * 40;
        if off + 40 > bytes.len() {
            break;
        }
        let va = r_u32(bytes, off + 12)? as usize;
        let raw_size = r_u32(bytes, off + 16)? as usize;
        let raw_ptr = r_u32(bytes, off + 20)? as usize;
        if let Some(src) = bytes.get(raw_ptr..raw_ptr.saturating_add(raw_size)) {
            if va < img_len {
                let n = src.len().min(img_len - va);
                image[va..va + n].copy_from_slice(&src[..n]);
            }
        }
    }

    let relocs_applied = apply_relocations(image, reloc_rva, reloc_size, preferred_base, base_addr);

    let mut iat_patched = 0usize;
    let mut dlls_loaded = 0usize;
    if import_dir_rva > 0 && import_dir_rva + 20 <= img_len {
        let mut desc = import_dir_rva;
        while desc + 20 <= img_len {
            let orig_thunk = r_u32(image, desc)? as usize;
            let name_rva = r_u32(image, desc + 12)? as usize;
            let first_thunk = r_u32(image, desc + 16)? as usize;
            if name_rva == 0 || first_thunk == 0 {
                break;
            }
            let dll_name = read_cstr(image, name_rva);
            let is_builtin = dll_name.eq_ignore_ascii_case("kernel32.dll")
                || dll_name.eq_ignore_ascii_case("user32.dll");
            let ext_dll = if !is_builtin {
                let loaded = try_load_external_dll(dll_name, image_handle, handle_protocol, allocate_pages);
                if loaded.is_some() {
                    dlls_loaded += 1;
                }
                loaded
            } else {
                None
            };

            let lookup_base = if orig_thunk != 0 { orig_thunk } else { first_thunk };
            let mut idx = 0usize;
            while lookup_base + idx * 8 + 8 <= img_len && first_thunk + idx * 8 + 8 <= img_len {
                let e = &image[lookup_base + idx * 8..lookup_base + idx * 8 + 8];
                let entry_val = u64::from_le_bytes([e[0], e[1], e[2], e[3], e[4], e[5], e[6], e[7]]);
                if entry_val == 0 {
                    break;
                }
                let func_name = read_cstr(image, (entry_val as usize).saturating_add(2));
                let resolved = if let Some(ref dll) = ext_dll {
                    get_proc_address(dll, func_name)
                } else {
                    resolve_win64_fn_addr(dll_name, func_name)
                };
                if let Some(fn_addr) = resolved {
                    let iat_off = first_thunk + idx * 8;
                    image[iat_off..iat_off + 8].copy_from_slice(&fn_addr.to_le_bytes());
                    iat_patched += 1;
                }
                idx += 1;
            }
            desc += 20;
        }
    }

    if (entry_rva as usize) >= img_len {
        return Err("EntryPoint outside mapped image");
    }

    clear_stdout();
    let entry_addr = base_addr + entry_rva as u64;
    let entry_fn: extern "win64" fn() -> u32 = unsafe { core::mem::transmute(entry_addr) };
    let exit_code = entry_fn();

    Ok(ExecResult {
        exit_code,
        code_addr: entry_addr,
        entry_rva,
        iat_patched,
        relocs_applied,
        dlls_loaded,
    })
}
