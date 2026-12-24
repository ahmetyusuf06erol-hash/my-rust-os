use core::cmp::Ordering;

/// Represents a task with a deadline and priority.
pub struct Task {
    /// The deadline of the task.
    pub deadline: u64,
    /// The priority of the task.
    pub priority: u8,
}

impl Task {
    /// Creates a new task with the given deadline and priority.
    pub fn new(deadline: u64, priority: u8) -> Task {
        Task { deadline, priority }
    }
}

/// Picks the task with the earliest deadline. If multiple tasks have the same deadline,
/// the one with the highest priority is chosen.
///
/// # Arguments
///
/// * `tasks` - A slice of tasks to pick from.
///
/// # Returns
///
/// * `Option<&Task>` - The task with the earliest deadline, or `None` if the slice is empty.
pub fn pick_earliest(tasks: &[Task]) -> Option<&Task> {
    tasks.iter().min_by(|a, b| match a.deadline.cmp(&b.deadline) {
        Ordering::Equal => a.priority.cmp(&b.priority),
        other => other,
    })
}

/// Finds the task with the highest priority.
///
/// # Arguments
///
/// * `tasks` - A slice of tasks to search.
///
/// # Returns
///
/// * `Option<&Task>` - The task with the highest priority, or `None` if the slice is empty.
pub fn pick_highest_priority(tasks: &[Task]) -> Option<&Task> {
    tasks.iter().max_by_key(|task| task.priority)
}

/// Finds the task with the earliest deadline and highest priority.
///
/// # Arguments
///
/// * `tasks` - A slice of tasks to search.
///
/// # Returns
///
/// * `Option<&Task>` - The task with the earliest deadline and highest priority, or `None` if the slice is empty.
pub fn pick_earliest_and_highest_priority(tasks: &[Task]) -> Option<&Task> {
    tasks.iter().max_by(|a, b| {
        match a.deadline.cmp(&b.deadline) {
            Ordering::Equal => b.priority.cmp(&a.priority),
            other => other,
        }
    })
}

fn main() {
    let tasks = [
        Task::new(100, 1),
        Task::new(50, 2),
        Task::new(100, 3),
        Task::new(200, 1),
        Task::new(150, 2),
        Task::new(250, 3),
        Task::new(300, 1),
        Task::new(350, 2),
    ];

    if let Some(task) = pick_earliest(&tasks) {
        // println!("Task with earliest deadline: {:?}", task);
    } else {
        // println!("No tasks available");
    }

    if let Some(task) = pick_highest_priority(&tasks) {
        // println!("Task with highest priority: {:?}", task);
    } else {
        // println!("No tasks available");
    }

    if let Some(task) = pick_earliest_and_highest_priority(&tasks) {
        // println!("Task with earliest deadline and highest priority: {:?}", task);
    } else {
        // println!("No tasks available");
    }
}
