pub struct AchievementTracker {
    unlocked: u64,
}

impl AchievementTracker {
    /// Creates a new AchievementTracker with all achievements unlocked.
    pub const fn new() -> Self {
        Self { unlocked: 0 }
    }

    /// Unlocks an achievement by its ID.
    pub fn unlock(&mut self, id: u64) {
        self.unlocked |= 1 << id;
    }

    /// Checks if an achievement is unlocked by its ID.
    pub fn is_unlocked(&self, id: u64) -> bool {
        self.unlocked & (1 << id) != 0
    }

    /// Counts the number of unlocked achievements.
    pub fn count(&self) -> u32 {
        self.unlocked.count_ones()
    }

    /// Locks an achievement by its ID.
    pub fn lock(&mut self, id: u64) {
        self.unlocked &= !(1 << id);
    }

    /// Resets all achievements to unlocked.
    pub fn reset(&mut self) {
        self.unlocked = 0;
    }
}
