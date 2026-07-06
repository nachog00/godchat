use std::fmt;

use godchat_core::types::TaskError;

#[derive(Debug)]
pub enum CliError {
    Task(TaskError),
    InvalidInput(String),
}

impl From<TaskError> for CliError {
    fn from(e: TaskError) -> Self {
        Self::Task(e)
    }
}

impl fmt::Display for CliError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Task(TaskError::ProjectNotFound) => write!(f, "project not found"),
            Self::Task(TaskError::TaskNotFound) => write!(f, "task not found"),
            Self::Task(TaskError::InvalidTransition(t)) => {
                write!(f, "cannot transition from {:?} to {:?}", t.from, t.to)
            }
            Self::Task(TaskError::AlreadyCompleted) => write!(f, "task is already completed"),
            Self::InvalidInput(msg) => write!(f, "{msg}"),
        }
    }
}
