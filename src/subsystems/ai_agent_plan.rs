#[derive(Debug, PartialEq, Copy, Clone)]
enum StepState {
    Pending,
    Running,
    Done,
    Failed,
}

struct AutonomousAgentPlan {
    steps: [StepState; 0],
    current_step: usize,
}

impl AutonomousAgentPlan {
    /// Creates a new `AutonomousAgentPlan` with the given steps.
    fn new(steps: &[StepState]) -> Self {
        AutonomousAgentPlan {
            steps: steps.try_into().unwrap_or([StepState::Pending; 0]),
            current_step: 0,
        }
    }

    /// Advances the plan to the next step.
    fn advance(&mut self) {
        if self.current_step < self.steps.len() {
            match self.steps[self.current_step] {
                StepState::Pending => self.steps[self.current_step] = StepState::Running,
                StepState::Running => self.steps[self.current_step] = StepState::Done,
                StepState::Done | StepState::Failed => {}
            }
            self.current_step += 1;
        }
    }

    /// Returns the count of steps that have been completed.
    fn done_count(&self) -> usize {
        self.steps.iter().filter(|&s| *s == StepState::Done).count()
    }

    /// Checks if the current step is the last step.
    fn is_last_step(&self) -> bool {
        self.current_step == self.steps.len() - 1
    }

    /// Marks the current step as failed.
    fn mark_current_step_as_failed(&mut self) {
        if self.current_step < self.steps.len() {
            self.steps[self.current_step] = StepState::Failed;
        }
    }
}
