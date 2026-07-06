use godchat_core::types::{TaskError, InvalidProjectId, InvalidTaskId, InvalidTaskName};

#[derive(Debug, thiserror::Error)]
pub enum CliError {
    #[error(transparent)]
    Task(#[from] TaskError),
    #[error(transparent)]
    InvalidProjectId(#[from] InvalidProjectId),
    #[error(transparent)]
    InvalidTaskId(#[from] InvalidTaskId),
    #[error(transparent)]
    InvalidTaskName(#[from] InvalidTaskName),
}
