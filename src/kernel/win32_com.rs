pub const S_OK: i32 = 0;
pub const S_FALSE: i32 = 1;
pub const E_NOTIMPL: i32 = -2147467263;
pub const E_FAIL: i32 = -2147467259;

pub const fn succeeded(hr: i32) -> bool {
    hr >= 0
}

pub const fn failed(hr: i32) -> bool {
    hr < 0
}
