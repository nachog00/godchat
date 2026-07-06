use godchat_core::ports::{ProjectRepo, TaskRepo, InsightStore, Spawner};
use godchat_core::types::*;

pub struct TaskService<'a> {
    projects: &'a dyn ProjectRepo,
    tasks: &'a dyn TaskRepo,
    insights: &'a dyn InsightStore,
    spawner: &'a dyn Spawner,
}

#[derive(Debug)]
pub struct BranchResult {
    pub task_id: TaskId,
    pub claude_session: String,
    pub spawn_command: String,
}

#[derive(Debug, PartialEq, Eq)]
pub enum TaskError {
    ProjectNotFound,
    TaskNotFound,
    InvalidTransition { from: TaskStatus, to: TaskStatus },
    AlreadyCompleted,
}

impl<'a> TaskService<'a> {
    pub fn new(
        projects: &'a dyn ProjectRepo,
        tasks: &'a dyn TaskRepo,
        insights: &'a dyn InsightStore,
        spawner: &'a dyn Spawner,
    ) -> Self {
        Self { projects, tasks, insights, spawner }
    }

    pub fn branch(
        &self,
        project_id: &ProjectId,
        name: TaskName,
        title: String,
        context_brief: String,
        parent_id: Option<TaskId>,
    ) -> Result<BranchResult, TaskError> {
        if self.projects.get(project_id).is_none() {
            return Err(TaskError::ProjectNotFound);
        }

        let claude_session = format!("{}-{}", project_id, name);

        let task = Task::new(TaskData {
            id: TaskId::parse(1).unwrap(),
            project_id: project_id.clone(),
            parent_id,
            name,
            title,
            context_brief: Some(context_brief),
            summary: None,
            claude_session: Some(claude_session.clone()),
        });

        let task_id = self.tasks.create(&task);

        let created = self.tasks.get(&task_id).unwrap();
        let project = self.projects.get(project_id).unwrap();

        let parent_chain = self.build_parent_chain(created.parent_id.as_ref());
        let relevant_insights = self.insights.search(created.context_brief.as_deref().unwrap_or(""));

        let brief = ContextBrief {
            task: created,
            project,
            parent_chain,
            relevant_insights,
        };

        let spawn_command = self.spawner.spawn_command(&brief.task, &brief);

        Ok(BranchResult {
            task_id,
            claude_session,
            spawn_command,
        })
    }

    pub fn transition(&self, id: &TaskId, to: TaskStatus) -> Result<TaskSummary, TaskError> {
        let summary = self.tasks.get(id).ok_or(TaskError::TaskNotFound)?;
        let from = summary.status;
        let typed = summary.into_typed();

        let new_summary = match (typed, to) {
            (AnyTask::Conceptualizing(t), TaskStatus::Planning) => t.plan().to_summary(),
            (AnyTask::Conceptualizing(t), TaskStatus::Executing) => t.execute().to_summary(),
            (AnyTask::Planning(t), TaskStatus::Executing) => t.execute().to_summary(),
            (AnyTask::Planning(t), TaskStatus::Blocked) => t.block().to_summary(),
            (AnyTask::Executing(t), TaskStatus::Reviewing) => t.review().to_summary(),
            (AnyTask::Executing(t), TaskStatus::Blocked) => t.block().to_summary(),
            (AnyTask::Reviewing(t), TaskStatus::Executing) => t.revise().to_summary(),
            (AnyTask::Blocked(t), TaskStatus::Planning) => t.plan().to_summary(),
            (AnyTask::Blocked(t), TaskStatus::Executing) => t.execute().to_summary(),
            (AnyTask::Stale(t), TaskStatus::Conceptualizing) => t.resume_conceptualizing().to_summary(),
            (AnyTask::Stale(t), TaskStatus::Planning) => t.resume_planning().to_summary(),
            (AnyTask::Stale(t), TaskStatus::Executing) => t.resume_executing().to_summary(),
            _ => return Err(TaskError::InvalidTransition { from, to }),
        };

        self.tasks.save(&new_summary);
        Ok(new_summary)
    }

    pub fn complete(&self, id: &TaskId, summary: &str) -> Result<TaskSummary, TaskError> {
        let task_summary = self.tasks.get(id).ok_or(TaskError::TaskNotFound)?;
        let from = task_summary.status;
        let typed = task_summary.into_typed();

        let new_summary = match typed {
            AnyTask::Executing(t) => t.complete(summary.into()).to_summary(),
            AnyTask::Reviewing(t) => t.complete(summary.into()).to_summary(),
            AnyTask::Completed(_) => return Err(TaskError::AlreadyCompleted),
            _ => return Err(TaskError::InvalidTransition { from, to: TaskStatus::Completed }),
        };

        self.tasks.save(&new_summary);
        Ok(new_summary)
    }

    pub fn get(&self, id: &TaskId) -> Option<TaskSummary> {
        self.tasks.get(id)
    }

    pub fn children(&self, id: &TaskId) -> Vec<TaskSummary> {
        self.tasks.children(id)
    }

    fn build_parent_chain(&self, parent_id: Option<&TaskId>) -> Vec<TaskSummary> {
        let mut chain = Vec::new();
        let mut current = parent_id.cloned();

        while let Some(id) = current {
            if let Some(task) = self.tasks.get(&id) {
                current = task.parent_id.clone();
                chain.push(task);
            } else {
                break;
            }
        }

        chain
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use godchat_core::mocks::*;

    const ZAINO: &str = "zaino";

    struct Harness {
        projects: InMemoryProjectRepo,
        tasks: InMemoryTaskRepo,
        insights: StubInsightStore,
        spawner: EchoSpawner,
    }

    impl Harness {
        fn new() -> Self {
            let h = Self {
                projects: InMemoryProjectRepo::new(),
                tasks: InMemoryTaskRepo::new(),
                insights: StubInsightStore::new(),
                spawner: EchoSpawner::new(),
            };

            h.projects.upsert(&Project {
                id: ProjectId::parse(ZAINO).unwrap(),
                name: "Zaino".into(),
                tier: Tier::Critical,
                status: ProjectStatus::Active,
            });

            h
        }

        fn service(&self) -> TaskService<'_> {
            TaskService::new(&self.projects, &self.tasks, &self.insights, &self.spawner)
        }
    }

    #[test]
    fn branch_creates_task_and_returns_spawn_command() {
        let h = Harness::new();
        let svc = h.service();

        let result = svc
            .branch(
                &ProjectId::parse(ZAINO).unwrap(),
                TaskName::parse("fix-auth").unwrap(),
                "Fix authentication".into(),
                "Auth is broken because...".into(),
                None,
            )
            .unwrap();

        assert_eq!(result.claude_session, "zaino-fix-auth");
        assert_eq!(result.spawn_command, "gc start zaino/fix-auth");

        let task = svc.get(&result.task_id).unwrap();
        assert_eq!(task.status, TaskStatus::Conceptualizing);
        assert_eq!(task.context_brief.as_deref(), Some("Auth is broken because..."));
    }

    #[test]
    fn branch_fails_for_unknown_project() {
        let h = Harness::new();
        let svc = h.service();

        let err = svc
            .branch(
                &ProjectId::parse("nonexistent").unwrap(),
                TaskName::parse("whatever").unwrap(),
                "nope".into(),
                "nope".into(),
                None,
            )
            .unwrap_err();

        assert_eq!(err, TaskError::ProjectNotFound);
    }

    #[test]
    fn branch_with_parent_builds_chain() {
        let h = Harness::new();
        let svc = h.service();

        let parent = svc
            .branch(
                &ProjectId::parse(ZAINO).unwrap(),
                TaskName::parse("grpc-redesign").unwrap(),
                "Redesign gRPC".into(),
                "top level".into(),
                None,
            )
            .unwrap();

        let child = svc
            .branch(
                &ProjectId::parse(ZAINO).unwrap(),
                TaskName::parse("handle-reconnects").unwrap(),
                "Handle reconnects".into(),
                "child context".into(),
                Some(parent.task_id.clone()),
            )
            .unwrap();

        let children = svc.children(&parent.task_id);
        assert_eq!(children.len(), 1);
        assert_eq!(children[0].name, TaskName::parse("handle-reconnects").unwrap());

        let _ = child;
    }

    #[test]
    fn valid_transitions() {
        let h = Harness::new();
        let svc = h.service();

        let result = svc
            .branch(
                &ProjectId::parse(ZAINO).unwrap(),
                TaskName::parse("task-a").unwrap(),
                "Task A".into(),
                "brief".into(),
                None,
            )
            .unwrap();

        assert!(svc.transition(&result.task_id, TaskStatus::Planning).is_ok());
        assert!(svc.transition(&result.task_id, TaskStatus::Executing).is_ok());
        assert!(svc.transition(&result.task_id, TaskStatus::Reviewing).is_ok());
        assert!(svc.complete(&result.task_id, "done").is_ok());
    }

    #[test]
    fn invalid_transition_rejected() {
        let h = Harness::new();
        let svc = h.service();

        let result = svc
            .branch(
                &ProjectId::parse(ZAINO).unwrap(),
                TaskName::parse("task-b").unwrap(),
                "Task B".into(),
                "brief".into(),
                None,
            )
            .unwrap();

        let err = svc
            .transition(&result.task_id, TaskStatus::Completed)
            .unwrap_err();

        assert!(matches!(err, TaskError::InvalidTransition { .. }));
    }

    #[test]
    fn complete_sets_summary() {
        let h = Harness::new();
        let svc = h.service();

        let result = svc
            .branch(
                &ProjectId::parse(ZAINO).unwrap(),
                TaskName::parse("task-c").unwrap(),
                "Task C".into(),
                "brief".into(),
                None,
            )
            .unwrap();

        svc.transition(&result.task_id, TaskStatus::Executing).unwrap();
        svc.complete(&result.task_id, "done: cursor-based resume").unwrap();

        let task = svc.get(&result.task_id).unwrap();
        assert_eq!(task.status, TaskStatus::Completed);
        assert_eq!(task.summary.as_deref(), Some("done: cursor-based resume"));
    }

    #[test]
    fn complete_already_completed_is_error() {
        let h = Harness::new();
        let svc = h.service();

        let result = svc
            .branch(
                &ProjectId::parse(ZAINO).unwrap(),
                TaskName::parse("task-d").unwrap(),
                "Task D".into(),
                "brief".into(),
                None,
            )
            .unwrap();

        svc.transition(&result.task_id, TaskStatus::Executing).unwrap();
        svc.complete(&result.task_id, "done").unwrap();

        let err = svc.complete(&result.task_id, "done again").unwrap_err();
        assert_eq!(err, TaskError::AlreadyCompleted);
    }

    #[test]
    fn transition_unknown_task_is_error() {
        let h = Harness::new();
        let svc = h.service();

        let err = svc
            .transition(&TaskId::parse(999).unwrap(), TaskStatus::Executing)
            .unwrap_err();

        assert_eq!(err, TaskError::TaskNotFound);
    }
}
