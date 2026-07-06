use super::TransitionError;

#[derive(Debug, PartialEq, Eq, thiserror::Error)]
pub enum TaskError {
    #[error("project not found")]
    ProjectNotFound,
    #[error("task not found")]
    TaskNotFound,
    #[error(transparent)]
    InvalidTransition(#[from] TransitionError),
    #[error("task is already completed")]
    AlreadyCompleted,
}
