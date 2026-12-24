// UEFI Simple File System reader for loading real .exe files from the FAT32 boot volume.

use core::ffi::c_void;

pub type EfiStatus = usize;
pub type EfiHandle = *mut c_void;

#[repr(C)]
#[derive(Copy, Clone)]
pub struct EfiGuid {
    pub data1: u32,
    pub data2: u16,
    pub data3: u16,
    pub data4: [u8; 8],
}

pub const LOADED_IMAGE_GUID: EfiGuid = EfiGuid {
    data1: 0x5B1B31A1,
    data2: 0x9562,
    data3: 0x11D2,
    data4: [0x8E, 0x3F, 0x00, 0xA0, 0xC9, 0x69, 0x72, 0x3B],
};

pub const SIMPLE_FS_GUID: EfiGuid = EfiGuid {
    data1: 0x964E5B22,
    data2: 0x6459,
    data3: 0x11D2,
    data4: [0x8E, 0x39, 0x00, 0xA0, 0xC9, 0x69, 0x72, 0x3B],
};

#[repr(C)]
struct LoadedImageProtocol {
    revision: u32,
    parent_handle: EfiHandle,
    system_table: *mut c_void,
    device_handle: EfiHandle,
}

#[repr(C)]
struct SimpleFileSystemProtocol {
    revision: u64,
    open_volume: extern "efiapi" fn(*mut SimpleFileSystemProtocol, *mut *mut EfiFileProtocol) -> EfiStatus,
}

#[repr(C)]
struct EfiFileProtocol {
    revision: u64,
    open: extern "efiapi" fn(*mut EfiFileProtocol, *mut *mut EfiFileProtocol, *const u16, u64, u64) -> EfiStatus,
    close: extern "efiapi" fn(*mut EfiFileProtocol) -> EfiStatus,
    _delete: *mut c_void,
    read: extern "efiapi" fn(*mut EfiFileProtocol, *mut usize, *mut c_void) -> EfiStatus,
}

const EFI_FILE_MODE_READ: u64 = 1;

pub type HandleProtocolFn = extern "efiapi" fn(EfiHandle, *const EfiGuid, *mut *mut c_void) -> EfiStatus;

/// Reads a file from ANY UEFI filesystem device handle into `out_buf`.
pub fn read_file_from_fs_handle(
    dev_handle: EfiHandle,
    handle_protocol: HandleProtocolFn,
    path_ascii: &str,
    out_buf: &mut [u8],
) -> Result<usize, &'static str> {
    if dev_handle.is_null() {
        return Err("Invalid device handle");
    }
    let mut fs_ptr: *mut c_void = core::ptr::null_mut();
    if handle_protocol(dev_handle, &SIMPLE_FS_GUID, &mut fs_ptr) != 0 || fs_ptr.is_null() {
        return Err("SimpleFileSystem protocol unavailable");
    }
    let fs = fs_ptr as *mut SimpleFileSystemProtocol;

    let mut root: *mut EfiFileProtocol = core::ptr::null_mut();
    if unsafe { ((*fs).open_volume)(fs, &mut root) } != 0 || root.is_null() {
        return Err("Failed to open FAT32 root volume");
    }

    let mut path_u16 = [0u16; 96];
    let mut i = 0;
    for b in path_ascii.bytes() {
        if i + 1 >= path_u16.len() {
            break;
        }
        path_u16[i] = b as u16;
        i += 1;
    }
    path_u16[i] = 0;

    let mut file: *mut EfiFileProtocol = core::ptr::null_mut();
    let status = unsafe {
        ((*root).open)(root, &mut file, path_u16.as_ptr(), EFI_FILE_MODE_READ, 0)
    };
    if status != 0 || file.is_null() {
        unsafe { ((*root).close)(root) };
        return Err("File not found on FAT32 disk");
    }

    let mut read_len = out_buf.len();
    let r_status = unsafe { ((*file).read)(file, &mut read_len, out_buf.as_mut_ptr() as *mut c_void) };
    unsafe {
        ((*file).close)(file);
        ((*root).close)(root);
    }

    if r_status != 0 {
        return Err("Failed to read file bytes");
    }
    Ok(read_len)
}

/// Reads a file (e.g. `\APPS\HELLO64.EXE`) from the boot FAT32 partition into `out_buf`.
pub fn read_file_from_boot_vol(
    image_handle: EfiHandle,
    handle_protocol: HandleProtocolFn,
    path_ascii: &str,
    out_buf: &mut [u8],
) -> Result<usize, &'static str> {
    let mut li_ptr: *mut c_void = core::ptr::null_mut();
    if handle_protocol(image_handle, &LOADED_IMAGE_GUID, &mut li_ptr) != 0 || li_ptr.is_null() {
        return Err("LoadedImage protocol unavailable");
    }
    let dev_handle = unsafe { (*(li_ptr as *mut LoadedImageProtocol)).device_handle };
    read_file_from_fs_handle(dev_handle, handle_protocol, path_ascii, out_buf)
}
