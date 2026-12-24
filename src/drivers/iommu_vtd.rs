#[derive(Copy, Clone)]
pub struct IommuDomain {
    pub active: bool,
    pub domain_id: u16,
    pub pml4_phys: u64,
}

pub struct IommuTable {
    domains: [IommuDomain; 8],
}

impl IommuTable {
    pub const fn new() -> Self {
        IommuTable {
            domains: [IommuDomain {
                active: false,
                domain_id: 0,
                pml4_phys: 0,
            }; 8],
        }
    }

    pub fn create_domain(&mut self, id: u16, pml4: u64) -> bool {
        for domain in self.domains.iter_mut() {
            if !domain.active && domain.domain_id == 0 {
                domain.active = true;
                domain.domain_id = id;
                domain.pml4_phys = pml4;
                return true;
            }
        }
        false
    }
}
