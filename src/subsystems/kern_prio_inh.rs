/// Represents a priority inheritance mechanism for a task.
pub struct PriorityInheritance {
    /// The base priority of the task.
    base_prio: u8,
    /// The boosted priority of the task.
    boosted_prio: u8,
}

impl PriorityInheritance {
    /// Creates a new instance of `PriorityInheritance`.
    pub fn new(base_prio: u8, boosted_prio: u8) -> Self {
        PriorityInheritance {
            base_prio,
            boosted_prio,
        }
    }

    /// Boosts the task's priority to the boosted priority.
    pub fn boost(&mut self) {
        self.base_prio = self.boosted_prio;
    }

    /// Restores the task's priority to the base priority.
    pub fn restore(&mut self) {
        self.base_prio = self.base_prio;
    }

    /// Returns the effective priority of the task.
    pub fn effective(&self) -> u8 {
        self.base_prio
    }
}
