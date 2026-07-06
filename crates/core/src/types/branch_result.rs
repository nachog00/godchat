use super::TaskId;

#[derive(Debug, Clone)]
pub struct BranchResult {
    pub task_id: TaskId,
    pub claude_session: String,
    pub spawn_command: String,
}
