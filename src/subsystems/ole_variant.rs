#[repr(u16)]
pub enum Vt {
    /// Empty variant
    VtEmpty = 0,
    /// 32-bit integer
    VtI4 = 2,
    /// 64-bit integer
    VtI8 = 17,
    /// Boolean
    VtBool = 11,
    /// BSTR string
    VtBstr = 8,
}

impl Vt {
    /// Checks if the variant is numeric
    pub fn is_numeric(&self) -> bool {
        matches!(self, Vt::VtI4 | Vt::VtI8)
    }

    /// Converts the variant to a string representation
    pub fn to_string(&self) -> &'static str {
        match self {
            Vt::VtEmpty => "Empty",
            Vt::VtI4 => "I4",
            Vt::VtI8 => "I8",
            Vt::VtBool => "Bool",
            Vt::VtBstr => "Bstr",
        }
    }

    /// Returns the size of the variant in bytes
    pub fn size(&self) -> usize {
        match self {
            Vt::VtEmpty => 0,
            Vt::VtI4 => 4,
            Vt::VtI8 => 8,
            Vt::VtBool => 1,
            Vt::VtBstr => 0, // BSTRs are pointers, size depends on the system
        }
    }

    /// Checks if the variant is a string type
    pub fn is_string(&self) -> bool {
        matches!(self, Vt::VtBstr)
    }
}
