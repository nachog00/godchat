use super::TransitionError;

#[derive(Debug, PartialEq, Eq)]
pub enum TaskError {
    ProjectNotFound,
    TaskNotFound,
    InvalidTransition(TransitionError),
    AlreadyCompleted,
}

impl From<TransitionError> for TaskError {
    fn from(e: TransitionError) -> Self {
        Self::InvalidTransition(e)
    }
}
