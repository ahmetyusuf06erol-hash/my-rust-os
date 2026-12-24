// Real Windows 64-bit .DLL Dynamic Loader (LoadLibraryA + GetProcAddress via PE Export Directory!)

use crate::kernel::exec::AllocatePagesFn;
use crate::kernel::pe_export::parse_export_dir;
use crate::kernel::reloc::apply_relocations;

const ALLOCATE_ANY_PAGES: u32 = 0;
const EFI_LOADER_CODE: u32 = 1;

pub struct LoadedDll {
    pub base_addr: u64,
    pub img_len: usize,
    pub export_rva: usize,
    pub num_exports: u32,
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

pub fn load_dll64(bytes: &[u8], allocate_pages: AllocatePagesFn) -> Result<LoadedDll, &'static str> {
    if bytes.len() < 64 || &bytes[0..2] != b"MZ" {
        return Err("Invalid DLL MZ header");
    }
    let pe = r_u32(bytes, 0x3C)? as usize;
    if bytes.get(pe..pe + 4) != Some(b"PE\0\0") {
        return Err("Invalid DLL PE signature");
    }
    let num_sec = r_u16(bytes, pe + 6)? as usize;
    let opt_size = r_u16(bytes, pe + 20)? as usize;
    let magic = r_u16(bytes, pe + 24)?;
    if magic != 0x020B {
        return Err("Not a 64-bit PE32+ DLL");
    }
    let preferred_base = r_u64(bytes, pe + 48)?;
    // DataDirectory[0] (Export Directory) is at opt + 112
    let export_rva = r_u32(bytes, pe + 24 + 112)? as usize;
    let reloc_rva = r_u32(bytes, pe + 24 + 152)? as usize;
    let reloc_size = r_u32(bytes, pe + 24 + 156)? as usize;
    let sec_table = pe + 24 + opt_size;

    let mut base_addr: u64 = 0;
    if allocate_pages(ALLOCATE_ANY_PAGES, EFI_LOADER_CODE, 4, &mut base_addr) != 0 || base_addr == 0 {
        return Err("AllocatePages failed for DLL");
    }

    let img_len = 4 * 4096;
    let image = unsafe { core::slice::from_raw_parts_mut(base_addr as *mut u8, img_len) };
    image.fill(0);

    let hdr_n = bytes.len().min(0x200);
    image[..hdr_n].copy_from_slice(&bytes[..hdr_n]);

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

    let _ = apply_relocations(image, reloc_rva, reloc_size, preferred_base, base_addr);

    let exp = parse_export_dir(image, export_rva)?;
    Ok(LoadedDll {
        base_addr,
        img_len,
        export_rva,
        num_exports: exp.num_names,
    })
}

/// Resolves an exported function name from a loaded 64-bit DLL (`GetProcAddress`).
pub fn get_proc_address(dll: &LoadedDll, target_name: &str) -> Option<u64> {
    let image = unsafe { core::slice::from_raw_parts(dll.base_addr as *const u8, dll.img_len) };
    let exp = parse_export_dir(image, dll.export_rva).ok()?;
    let names_rva = exp.addr_of_names as usize;
    let ords_rva = exp.addr_of_ordinals as usize;
    let funcs_rva = exp.addr_of_funcs as usize;

    for i in 0..(exp.num_names as usize).min(64) {
        let name_ptr = r_u32(image, names_rva + i * 4).ok()? as usize;
        if name_ptr >= image.len() {
            continue;
        }
        let slice = &image[name_ptr..];
        let len = slice.iter().position(|&c| c == 0).unwrap_or(0).min(64);
        if let Ok(s) = core::str::from_utf8(&slice[..len]) {
            if s == target_name {
                let ord = r_u16(image, ords_rva + i * 2).ok()? as usize;
                let fn_rva = r_u32(image, funcs_rva + ord * 4).ok()? as u64;
                return Some(dll.base_addr + fn_rva);
            }
        }
    }
    None
}
