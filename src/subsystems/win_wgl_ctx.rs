use core::ffi::c_void;
use core::ptr::null_mut;

/// Represents a Windows GL context.
pub struct WinWglCtx {
    hdc: *mut c_void,
    hglrc: *mut c_void,
}

impl WinWglCtx {
    /// Creates a new WinWglCtx.
    pub fn new(hdc: *mut c_void) -> Result<Self, &'static str> {
        if hdc.is_null() {
            return Err("Invalid hdc");
        }

        let hglrc = unsafe { wglCreateContext(hdc) };
        if hglrc.is_null() {
            return Err("Failed to create GL context");
        }

        Ok(WinWglCtx { hdc, hglrc })
    }

    /// Makes the GL context current.
    pub fn make_current(&self) -> Result<(), &'static str> {
        if unsafe { wglMakeCurrent(self.hdc, self.hglrc) } == 0 {
            return Err("Failed to make GL context current");
        }

        Ok(())
    }

    /// Swaps the buffers.
    pub fn swap_buffers(&self) -> Result<(), &'static str> {
        if unsafe { SwapBuffers(self.hdc) } == 0 {
            return Err("Failed to swap buffers");
        }

        Ok(())
    }
}

extern "system" {
    fn wglCreateContext(hdc: *mut c_void) -> *mut c_void;
    fn wglMakeCurrent(hdc: *mut c_void, hglrc: *mut c_void) -> i32;
    fn SwapBuffers(hdc: *mut c_void) -> i32;
}
