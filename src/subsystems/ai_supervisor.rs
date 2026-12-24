use core::cell::RefCell;
use core::marker::PhantomData;
use core::sync::atomic::{AtomicUsize, Ordering};

/// Represents an agent with a unique ID and a state.
struct Agent {
    id: u8,
    state: AgentState,
}

/// Enumerates the possible states of an agent.
enum AgentState {
    Idle,
    Running,
    Done,
}

/// Supervisor manages a pool of agents and tracks their states.
struct Supervisor {
    agents: [RefCell<Agent>; 8],
    active_count: AtomicUsize,
}

impl Supervisor {
    /// Creates a new Supervisor with all agents in the Idle state.
    const fn new() -> Self {
        Supervisor {
            agents: [
                RefCell::new(Agent { id: 0, state: AgentState::Idle }),
                RefCell::new(Agent { id: 1, state: AgentState::Idle }),
                RefCell::new(Agent { id: 2, state: AgentState::Idle }),
                RefCell::new(Agent { id: 3, state: AgentState::Idle }),
                RefCell::new(Agent { id: 4, state: AgentState::Idle }),
                RefCell::new(Agent { id: 5, state: AgentState::Idle }),
                RefCell::new(Agent { id: 6, state: AgentState::Idle }),
                RefCell::new(Agent { id: 7, state: AgentState::Idle }),
            ],
            active_count: AtomicUsize::new(0),
        }
    }

    /// Spawns an agent by setting its state to Running and incrementing the active count.
    fn spawn(&self, id: u8) {
        if let Some(agent) = self.agents.get(id as usize) {
            agent.borrow_mut().state = AgentState::Running;
            self.active_count.fetch_add(1, Ordering::Relaxed);
        }
    }

    /// Marks an agent as done by setting its state to Done and decrementing the active count.
    fn mark_done(&self, id: u8) {
        if let Some(agent) = self.agents.get(id as usize) {
            agent.borrow_mut().state = AgentState::Done;
            self.active_count.fetch_sub(1, Ordering::Relaxed);
        }
    }

    /// Returns the current count of active agents.
    fn active_count(&self) -> usize {
        self.active_count.load(Ordering::Relaxed)
    }
}
