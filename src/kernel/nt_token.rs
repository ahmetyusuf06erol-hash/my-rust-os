pub const SE_DEBUG_PRIVILEGE: u32 = 1 << 0;
pub const SE_SHUTDOWN_PRIVILEGE: u32 = 1 << 1;
pub const SE_LOAD_DRIVER_PRIVILEGE: u32 = 1 << 2;

#[derive(Copy, Clone)]
pub struct AccessToken {
    pub uid: u32,
    pub admin: bool,
    pub privileges: u32,
}

impl AccessToken {
    pub const fn system_token() -> Self {
        AccessToken {
            uid: 0,
            admin: true,
            privileges: SE_DEBUG_PRIVILEGE | SE_SHUTDOWN_PRIVILEGE | SE_LOAD_DRIVER_PRIVILEGE,
        }
    }

    pub const fn user_token(uid: u32) -> Self {
        AccessToken {
            uid,
            admin: false,
            privileges: 0,
        }
    }

    pub fn has_privilege(&self, priv_bit: u32) -> bool {
        self.privileges & priv_bit != 0
    }

    pub fn grant(&mut self, priv_bit: u32) {
        self.privileges |= priv_bit;
    }
}
