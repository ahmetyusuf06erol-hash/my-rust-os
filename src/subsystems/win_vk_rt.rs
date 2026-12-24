use core::mem::size_of;

#[repr(C)]
pub struct GeometryDescriptor {
    pub tri_count: u32,
    pub max_vertex: u32,
    pub build_flags: u32,
    pub est_scratch_kb: u32,
}

impl GeometryDescriptor {
    pub const fn new(tri_count: u32, max_vertex: u32, build_flags: u32, est_scratch_kb: u32) -> Self {
        GeometryDescriptor {
            tri_count,
            max_vertex,
            build_flags,
            est_scratch_kb,
        }
    }

    pub fn size_of() -> usize {
        size_of::<GeometryDescriptor>()
    }
}
