use std::marker::PhantomData;

use chrono::{DateTime, Utc};

use super::{ProjectId, TaskId, TaskName};

// -- Read path: flat, untyped, used in collections and queries --

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TaskSummary {
    pub id: TaskId,
    pub project_id: ProjectId,
    pub parent_id: Option<TaskId>,
    pub name: TaskName,
    pub title: String,
    pub status: TaskStatus,
    pub context_brief: Option<String>,
    pub summary: Option<String>,
    pub claude_session: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, strum::Display, strum::EnumString)]
#[strum(serialize_all = "lowercase")]
pub enum TaskStatus {
    Conceptualizing,
    Planning,
    Executing,
    Reviewing,
    Completed,
    Blocked,
    Stale,
}

// -- Write path: typestate, used for single-task operations --

#[derive(Debug, Clone)]
pub struct TaskData {
    pub id: TaskId,
    pub project_id: ProjectId,
    pub parent_id: Option<TaskId>,
    pub name: TaskName,
    pub title: String,
    pub context_brief: Option<String>,
    pub summary: Option<String>,
    pub claude_session: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone)]
pub struct Task<S: TaskState> {
    pub data: TaskData,
    _state: PhantomData<S>,
}

impl<S: TaskState> Task<S> {
    fn transition<T: TaskState>(self) -> Task<T> {
        Task {
            data: self.data,
            _state: PhantomData,
        }
    }

    pub fn to_summary(&self) -> TaskSummary {
        TaskSummary {
            id: self.data.id.clone(),
            project_id: self.data.project_id.clone(),
            parent_id: self.data.parent_id.clone(),
            name: self.data.name.clone(),
            title: self.data.title.clone(),
            status: S::STATUS,
            context_brief: self.data.context_brief.clone(),
            summary: self.data.summary.clone(),
            claude_session: self.data.claude_session.clone(),
            created_at: self.data.created_at,
            updated_at: self.data.updated_at,
        }
    }
}

// -- State markers --

pub trait TaskState: std::fmt::Debug + Clone {
    const STATUS: TaskStatus;
}

macro_rules! task_state {
    ($name:ident, $status:expr) => {
        #[derive(Debug, Clone)]
        pub struct $name;
        impl TaskState for $name {
            const STATUS: TaskStatus = $status;
        }
    };
}

task_state!(Conceptualizing, TaskStatus::Conceptualizing);
task_state!(Planning, TaskStatus::Planning);
task_state!(Executing, TaskStatus::Executing);
task_state!(Reviewing, TaskStatus::Reviewing);
task_state!(Completed, TaskStatus::Completed);
task_state!(Blocked, TaskStatus::Blocked);
task_state!(Stale, TaskStatus::Stale);

// -- Transitions: only valid edges exist as methods --

impl Task<Conceptualizing> {
    pub fn plan(self) -> Task<Planning> { self.transition() }
    pub fn execute(self) -> Task<Executing> { self.transition() }
}

impl Task<Planning> {
    pub fn execute(self) -> Task<Executing> { self.transition() }
    pub fn block(self) -> Task<Blocked> { self.transition() }
}

impl Task<Executing> {
    pub fn review(self) -> Task<Reviewing> { self.transition() }
    pub fn block(self) -> Task<Blocked> { self.transition() }
    pub fn complete(mut self, summary: String) -> Task<Completed> {
        self.data.summary = Some(summary);
        self.transition()
    }
}

impl Task<Reviewing> {
    pub fn complete(mut self, summary: String) -> Task<Completed> {
        self.data.summary = Some(summary);
        self.transition()
    }
    pub fn revise(self) -> Task<Executing> { self.transition() }
}

impl Task<Blocked> {
    pub fn plan(self) -> Task<Planning> { self.transition() }
    pub fn execute(self) -> Task<Executing> { self.transition() }
}

impl Task<Stale> {
    pub fn resume_conceptualizing(self) -> Task<Conceptualizing> { self.transition() }
    pub fn resume_planning(self) -> Task<Planning> { self.transition() }
    pub fn resume_executing(self) -> Task<Executing> { self.transition() }
}

// -- Parse: TaskSummary → AnyTask (the bridge from read to write path) --

pub enum AnyTask {
    Conceptualizing(Task<Conceptualizing>),
    Planning(Task<Planning>),
    Executing(Task<Executing>),
    Reviewing(Task<Reviewing>),
    Completed(Task<Completed>),
    Blocked(Task<Blocked>),
    Stale(Task<Stale>),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
#[error("cannot transition from {from} to {to}")]
pub struct TransitionError {
    pub from: TaskStatus,
    pub to: TaskStatus,
}

impl AnyTask {
    pub fn status(&self) -> TaskStatus {
        match self {
            Self::Conceptualizing(_) => TaskStatus::Conceptualizing,
            Self::Planning(_) => TaskStatus::Planning,
            Self::Executing(_) => TaskStatus::Executing,
            Self::Reviewing(_) => TaskStatus::Reviewing,
            Self::Completed(_) => TaskStatus::Completed,
            Self::Blocked(_) => TaskStatus::Blocked,
            Self::Stale(_) => TaskStatus::Stale,
        }
    }

    pub fn transition(self, to: TaskStatus) -> Result<TaskSummary, TransitionError> {
        let from = self.status();
        match (self, to) {
            (Self::Conceptualizing(t), TaskStatus::Planning) => Ok(t.plan().to_summary()),
            (Self::Conceptualizing(t), TaskStatus::Executing) => Ok(t.execute().to_summary()),
            (Self::Planning(t), TaskStatus::Executing) => Ok(t.execute().to_summary()),
            (Self::Planning(t), TaskStatus::Blocked) => Ok(t.block().to_summary()),
            (Self::Executing(t), TaskStatus::Reviewing) => Ok(t.review().to_summary()),
            (Self::Executing(t), TaskStatus::Blocked) => Ok(t.block().to_summary()),
            (Self::Reviewing(t), TaskStatus::Executing) => Ok(t.revise().to_summary()),
            (Self::Blocked(t), TaskStatus::Planning) => Ok(t.plan().to_summary()),
            (Self::Blocked(t), TaskStatus::Executing) => Ok(t.execute().to_summary()),
            (Self::Stale(t), TaskStatus::Conceptualizing) => Ok(t.resume_conceptualizing().to_summary()),
            (Self::Stale(t), TaskStatus::Planning) => Ok(t.resume_planning().to_summary()),
            (Self::Stale(t), TaskStatus::Executing) => Ok(t.resume_executing().to_summary()),
            _ => Err(TransitionError { from, to }),
        }
    }

    pub fn complete(self, summary: String) -> Result<TaskSummary, TransitionError> {
        let from = self.status();
        match self {
            Self::Executing(t) => Ok(t.complete(summary).to_summary()),
            Self::Reviewing(t) => Ok(t.complete(summary).to_summary()),
            _ => Err(TransitionError { from, to: TaskStatus::Completed }),
        }
    }
}

impl TaskSummary {
    pub fn into_typed(self) -> AnyTask {
        let data = TaskData {
            id: self.id,
            project_id: self.project_id,
            parent_id: self.parent_id,
            name: self.name,
            title: self.title,
            context_brief: self.context_brief,
            summary: self.summary,
            claude_session: self.claude_session,
            created_at: self.created_at,
            updated_at: self.updated_at,
        };

        match self.status {
            TaskStatus::Conceptualizing => AnyTask::Conceptualizing(Task { data, _state: PhantomData }),
            TaskStatus::Planning => AnyTask::Planning(Task { data, _state: PhantomData }),
            TaskStatus::Executing => AnyTask::Executing(Task { data, _state: PhantomData }),
            TaskStatus::Reviewing => AnyTask::Reviewing(Task { data, _state: PhantomData }),
            TaskStatus::Completed => AnyTask::Completed(Task { data, _state: PhantomData }),
            TaskStatus::Blocked => AnyTask::Blocked(Task { data, _state: PhantomData }),
            TaskStatus::Stale => AnyTask::Stale(Task { data, _state: PhantomData }),
        }
    }
}

// -- Construct new tasks (always start as Conceptualizing) --

impl Task<Conceptualizing> {
    pub fn new(data: TaskData) -> Self {
        Self {
            data,
            _state: PhantomData,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn test_data() -> TaskData {
        TaskData {
            id: TaskId::parse(1).unwrap(),
            project_id: ProjectId::parse("alpha").unwrap(),
            parent_id: None,
            name: TaskName::parse("fix-auth").unwrap(),
            title: "Fix auth".into(),
            context_brief: None,
            summary: None,
            claude_session: None,
            created_at: Utc::now(),
            updated_at: Utc::now(),
        }
    }

    #[test]
    fn new_task_is_conceptualizing() {
        let task = Task::new(test_data());
        let summary = task.to_summary();
        assert_eq!(summary.status, TaskStatus::Conceptualizing);
    }

    #[test]
    fn valid_transition_chain() {
        let task = Task::new(test_data());
        let planned = task.plan();
        let executing = planned.execute();
        let reviewing = executing.review();
        let completed = reviewing.complete("done".into());

        assert_eq!(completed.to_summary().status, TaskStatus::Completed);
        assert_eq!(completed.data.summary.as_deref(), Some("done"));
    }

    #[test]
    fn blocked_can_resume() {
        let task = Task::new(test_data());
        let executing = task.execute();
        let blocked = executing.block();
        let resumed = blocked.execute();

        assert_eq!(resumed.to_summary().status, TaskStatus::Executing);
    }

    #[test]
    fn roundtrip_through_summary() {
        let task = Task::new(test_data());
        let executing = task.execute();
        let summary = executing.to_summary();

        assert_eq!(summary.status, TaskStatus::Executing);

        match summary.into_typed() {
            AnyTask::Executing(t) => {
                let reviewed = t.review();
                assert_eq!(reviewed.to_summary().status, TaskStatus::Reviewing);
            }
            _ => panic!("expected Executing"),
        }
    }

    #[test]
    fn any_task_transition_valid() {
        let any = Task::new(test_data()).to_summary().into_typed();
        let result = any.transition(TaskStatus::Executing);
        assert_eq!(result.unwrap().status, TaskStatus::Executing);
    }

    #[test]
    fn any_task_transition_invalid() {
        let any = Task::new(test_data()).to_summary().into_typed();
        let err = any.transition(TaskStatus::Completed).unwrap_err();
        assert_eq!(err, TransitionError {
            from: TaskStatus::Conceptualizing,
            to: TaskStatus::Completed,
        });
    }

    #[test]
    fn any_task_complete_from_executing() {
        let any = Task::new(test_data()).execute().to_summary().into_typed();
        let result = any.complete("shipped".into()).unwrap();
        assert_eq!(result.status, TaskStatus::Completed);
        assert_eq!(result.summary.as_deref(), Some("shipped"));
    }

    #[test]
    fn any_task_complete_from_wrong_state() {
        let any = Task::new(test_data()).to_summary().into_typed();
        let err = any.complete("nope".into()).unwrap_err();
        assert_eq!(err.from, TaskStatus::Conceptualizing);
    }

    #[test]
    fn stale_can_resume_to_multiple_states() {
        let data = test_data();

        let t1 = Task::<Stale> { data: data.clone(), _state: PhantomData };
        assert_eq!(t1.resume_planning().to_summary().status, TaskStatus::Planning);

        let t2 = Task::<Stale> { data: data.clone(), _state: PhantomData };
        assert_eq!(t2.resume_executing().to_summary().status, TaskStatus::Executing);

        let t3 = Task::<Stale> { data, _state: PhantomData };
        assert_eq!(t3.resume_conceptualizing().to_summary().status, TaskStatus::Conceptualizing);
    }
}
