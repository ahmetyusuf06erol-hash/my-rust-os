#![allow(dead_code)]
#[derive(Copy, Clone, PartialEq, Eq)]
pub enum DevNodeState {
    Uninitialized,
    Initialized,
    DriversLoaded,
    Started,
    Problem,
}

#[derive(Copy, Clone)]
pub struct PnpDevNode {
    pub used: bool,
    pub vendor: u16,
    pub device: u16,
    pub irq: u8,
    pub state: DevNodeState,
}

impl PnpDevNode {
    const fn new() -> Self {
        PnpDevNode {
            used: false,
            vendor: 0,
            device: 0,
            irq: 0,
            state: DevNodeState::Uninitialized,
        }
    }
}

pub struct PnpTree {
    pub nodes: [PnpDevNode; 16],
    pub count: usize,
}

impl PnpTree {
    pub const fn new() -> Self {
        PnpTree {
            nodes: [PnpDevNode::new(); 16],
            count: 0,
        }
    }

    pub fn register_pci(&mut self, vendor: u16, device: u16, irq: u8) -> Option<usize> {
        if self.count < self.nodes.len() {
            let idx = self.count;
            self.nodes[idx] = PnpDevNode {
                used: true,
                vendor,
                device,
                irq,
                state: DevNodeState::Initialized,
            };
            self.count += 1;
            Some(idx)
        } else {
            None
        }
    }

    pub fn start_node(&mut self, idx: usize) -> bool {
        if idx < self.count && self.nodes[idx].used {
            self.nodes[idx].state = DevNodeState::Started;
            true
        } else {
            false
        }
    }

    pub fn started_count(&self) -> usize {
        self.nodes
            .iter()
            .filter(|&&node| node.used && node.state == DevNodeState::Started)
            .count()
    }
}
