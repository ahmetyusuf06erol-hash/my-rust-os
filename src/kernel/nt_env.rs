#[derive(Copy, Clone)]
pub struct EnvVar {
    pub key: &'static str,
    pub val: &'static str,
}

pub const DEFAULT_ENV: [EnvVar; 4] = [
    EnvVar {
        key: "OS",
        val: "AuroraOS_NT",
    },
    EnvVar {
        key: "SYSTEMROOT",
        val: "C:\\Windows",
    },
    EnvVar {
        key: "PATH",
        val: "C:\\APPS",
    },
    EnvVar {
        key: "PROCESSOR_ARCHITECTURE",
        val: "AMD64",
    },
];

pub fn get_env(key: &str) -> Option<&'static str> {
    DEFAULT_ENV
        .iter()
        .find(|&&EnvVar { key: k, .. }| k.eq_ignore_ascii_case(key))
        .map(|&EnvVar { val, .. }| val)
}
