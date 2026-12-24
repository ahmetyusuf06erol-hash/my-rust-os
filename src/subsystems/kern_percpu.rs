use core::sync::atomic::{AtomicUsize, Ordering};

pub struct PerCpuRunqueue {
    core_id: usize,
    load: AtomicUsize,
    runnable_cnt: AtomicUsize,
}

impl PerCpuRunqueue {
    /// Creates a new PerCpuRunqueue for the given core ID.
    pub const fn new(core_id: usize) -> Self {
        PerCpuRunqueue {
            core_id,
            load: AtomicUsize::new(0),
            runnable_cnt: AtomicUsize::new(0),
        }
    }

    /// Returns the core ID associated with this runqueue.
    pub fn get_core_id(&self) -> usize {
        self.core_id
    }

    /// Returns the current load of the runqueue.
    pub fn get_load(&self) -> usize {
        self.load.load(Ordering::Relaxed)
    }

    /// Returns the current count of runnable tasks in the runqueue.
    pub fn get_runnable_cnt(&self) -> usize {
        self.runnable_cnt.load(Ordering::Relaxed)
    }

    /// Sets the load of the runqueue to the given value.
    pub fn set_load(&self, load: usize) {
        self.load.store(load, Ordering::Relaxed);
    }

    /// Sets the count of runnable tasks in the runqueue to the given value.
    pub fn set_runnable_cnt(&self, runnable_cnt: usize) {
        self.runnable_cnt.store(runnable_cnt, Ordering::Relaxed);
    }

    /// Increments the load of the runqueue by 1.
    pub fn increment_load(&self) {
        self.load.fetch_add(1, Ordering::Relaxed);
    }

    /// Decrements the load of the runqueue by 1.
    pub fn decrement_load(&self) {
        self.load.fetch_sub(1, Ordering::Relaxed);
    }

    /// Increments the count of runnable tasks in the runqueue by 1.
    pub fn increment_runnable_cnt(&self) {
        self.runnable_cnt.fetch_add(1, Ordering::Relaxed);
    }

    /// Decrements the count of runnable tasks in the runqueue by 1.
    pub fn decrement_runnable_cnt(&self) {
        self.runnable_cnt.fetch_sub(1, Ordering::Relaxed);
    }
}

pub static PER_CPU_RUNQUEUES: [PerCpuRunqueue; 8] = [
    PerCpuRunqueue::new(0),
    PerCpuRunqueue::new(1),
    PerCpuRunqueue::new(2),
    PerCpuRunqueue::new(3),
    PerCpuRunqueue::new(4),
    PerCpuRunqueue::new(5),
    PerCpuRunqueue::new(6),
    PerCpuRunqueue::new(7),
];

/// Finds the core with the least load.
pub fn get_least_loaded_core() -> usize {
    let mut least_loaded = 0;
    let mut least_load = PER_CPU_RUNQUEUES[0].get_load();

    for i in 1..PER_CPU_RUNQUEUES.len() {
        let load = PER_CPU_RUNQUEUES[i].get_load();
        if load < least_load {
            least_load = load;
            least_loaded = i;
        }
    }

    least_loaded
}
