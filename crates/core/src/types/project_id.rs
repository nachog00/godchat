use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct ProjectId(String);

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("invalid project id: must be non-empty, lowercase ascii, digits, or hyphens")]
pub struct InvalidProjectId;

impl ProjectId {
    pub fn parse(raw: impl Into<String>) -> Result<Self, InvalidProjectId> {
        let s = raw.into();
        if s.is_empty() {
            return Err(InvalidProjectId);
        }
        if s.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-') {
            Ok(Self(s))
        } else {
            Err(InvalidProjectId)
        }
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for ProjectId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn valid_slugs() {
        assert!(ProjectId::parse("zaino").is_ok());
        assert!(ProjectId::parse("my-project-2").is_ok());
    }

    #[test]
    fn rejects_empty() {
        assert!(ProjectId::parse("").is_err());
    }

    #[test]
    fn rejects_invalid_chars() {
        assert!(ProjectId::parse("My Project").is_err());
        assert!(ProjectId::parse("foo/bar").is_err());
    }
}
