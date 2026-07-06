use super::{Project, TaskSummary, TaskStatus};

#[derive(Debug, Clone)]
pub struct ProjectOverview {
    pub project: Project,
    pub active_tasks: Vec<TaskSummary>,
    pub blocked_tasks: Vec<TaskSummary>,
    pub completed_count: usize,
    pub total_count: usize,
}

#[derive(Debug, Clone)]
pub struct StatusReport {
    pub overviews: Vec<ProjectOverview>,
}

impl ProjectOverview {
    pub fn from_tasks(project: Project, tasks: Vec<TaskSummary>) -> Self {
        let active_tasks: Vec<_> = tasks
            .iter()
            .filter(|t| matches!(
                t.status,
                TaskStatus::Conceptualizing
                    | TaskStatus::Planning
                    | TaskStatus::Executing
                    | TaskStatus::Reviewing
            ))
            .cloned()
            .collect();

        let blocked_tasks: Vec<_> = tasks
            .iter()
            .filter(|t| matches!(t.status, TaskStatus::Blocked | TaskStatus::Stale))
            .cloned()
            .collect();

        let completed_count = tasks
            .iter()
            .filter(|t| t.status == TaskStatus::Completed)
            .count();

        let total_count = tasks.len();

        Self {
            project,
            active_tasks,
            blocked_tasks,
            completed_count,
            total_count,
        }
    }
}

impl StatusReport {
    pub fn from_overviews(overviews: Vec<ProjectOverview>) -> Self {
        Self { overviews }
    }
}
