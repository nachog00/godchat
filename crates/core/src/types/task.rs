use super::{ProjectId, TaskId, TaskName};

#[derive(Debug, Clone)]
pub struct Task {
    pub id: TaskId,
    pub project_id: ProjectId,
    pub parent_id: Option<TaskId>,
    pub name: TaskName,
    pub title: String,
    pub status: TaskStatus,
    pub context_brief: Option<String>,
    pub summary: Option<String>,
    pub claude_session: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TaskStatus {
    Conceptualizing,
    Planning,
    Executing,
    Reviewing,
    Completed,
    Blocked,
    Stale,
}
