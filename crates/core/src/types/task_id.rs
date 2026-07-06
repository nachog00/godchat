use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct TaskId(i64);

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("invalid task id: must be positive")]
pub struct InvalidTaskId;

impl TaskId {
    pub fn parse(raw: i64) -> Result<Self, InvalidTaskId> {
        if raw > 0 {
            Ok(Self(raw))
        } else {
            Err(InvalidTaskId)
        }
    }

    pub fn as_i64(&self) -> i64 {
        self.0
    }
}

impl fmt::Display for TaskId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn valid_ids() {
        assert!(TaskId::parse(1).is_ok());
        assert!(TaskId::parse(999).is_ok());
    }

    #[test]
    fn rejects_non_positive() {
        assert!(TaskId::parse(0).is_err());
        assert!(TaskId::parse(-1).is_err());
    }
}
