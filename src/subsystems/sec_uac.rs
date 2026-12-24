use core::cmp::Ordering;

/// Represents the integrity level of a user or process.
#[derive(Debug, PartialEq, Eq, Clone, Copy)]
enum IntegrityLevel {
    Low,
    Medium,
    High,
    System,
}

impl IntegrityLevel {
    /// Determines if the user with the given integrity level can access a resource
    /// with the target integrity level.
    fn can_access(&self, other: &IntegrityLevel) -> bool {
        match (self, other) {
            (IntegrityLevel::Low, _) => false,
            (IntegrityLevel::Medium, IntegrityLevel::Low) => false,
            (IntegrityLevel::Medium, _) => true,
            (IntegrityLevel::High, _) => true,
            (IntegrityLevel::System, _) => true,
        }
    }

    /// Converts the integrity level to a numeric value for comparison.
    fn to_numeric(&self) -> u8 {
        match self {
            IntegrityLevel::Low => 1,
            IntegrityLevel::Medium => 2,
            IntegrityLevel::High => 3,
            IntegrityLevel::System => 4,
        }
    }

    /// Compares two integrity levels.
    fn compare(&self, other: &IntegrityLevel) -> Ordering {
        self.to_numeric().cmp(&other.to_numeric())
    }
}

/// Evaluates the User Access Control (UAC) policy based on the user's and target's integrity levels.
fn evaluate_uac_policy(user_level: IntegrityLevel, target_level: IntegrityLevel) -> bool {
    user_level.can_access(&target_level)
}

fn main() {
    let user_level = IntegrityLevel::Medium;
    let target_level = IntegrityLevel::High;
    let can_access = evaluate_uac_policy(user_level, target_level);
    // println!("User can access target: {}", can_access);
}
