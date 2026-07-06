use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct TaskName(String);

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("invalid task name: must be non-empty, lowercase ascii, digits, or hyphens")]
pub struct InvalidTaskName;

impl TaskName {
    pub fn parse(raw: impl Into<String>) -> Result<Self, InvalidTaskName> {
        let s = raw.into();
        if s.is_empty() {
            return Err(InvalidTaskName);
        }
        if s.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-') {
            Ok(Self(s))
        } else {
            Err(InvalidTaskName)
        }
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for TaskName {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn valid_names() {
        assert!(TaskName::parse("fix-auth").is_ok());
        assert!(TaskName::parse("handle-reconnects").is_ok());
    }

    #[test]
    fn rejects_empty() {
        assert!(TaskName::parse("").is_err());
    }

    #[test]
    fn rejects_invalid_chars() {
        assert!(TaskName::parse("Fix Auth").is_err());
        assert!(TaskName::parse("foo/bar").is_err());
    }
}
