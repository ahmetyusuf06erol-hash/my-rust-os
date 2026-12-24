pub struct AboutInfo {
    pub os_name: &'static str,
    pub version: &'static str,
    pub arch: &'static str,
    pub kernel_modules: u16,
}

pub const fn aurora_about() -> AboutInfo {
    AboutInfo {
        os_name: "AuroraOS",
        version: "1.3",
        arch: "x86_64",
        kernel_modules: 162,
    }
}
