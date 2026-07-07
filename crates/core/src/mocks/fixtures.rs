use crate::types::*;

pub fn pid(s: &str) -> ProjectId {
    ProjectId::parse(s).unwrap()
}

pub fn tid(n: i64) -> TaskId {
    TaskId::parse(n).unwrap()
}

pub fn tname(s: &str) -> TaskName {
    TaskName::parse(s).unwrap()
}
