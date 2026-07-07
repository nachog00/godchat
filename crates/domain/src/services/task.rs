use std::sync::Arc;

use godchat_core::ports::{ProjectRepo, TaskRepo, InsightStore, Spawner, TaskManager};
use godchat_core::types::*;

pub struct TaskService {
    projects: Arc<dyn ProjectRepo>,
    tasks: Arc<dyn TaskRepo>,
    insights: Arc<dyn InsightStore>,
    spawner: Arc<dyn Spawner>,
}

impl TaskService {
    pub fn new(
        projects: Arc<dyn ProjectRepo>,
        tasks: Arc<dyn TaskRepo>,
        insights: Arc<dyn InsightStore>,
        spawner: Arc<dyn Spawner>,
    ) -> Self {
        Self { projects, tasks, insights, spawner }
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

    fn build_brief(&self, task: TaskSummary) -> Result<ContextBrief, TaskError> {
        let project = self.projects.get(&task.project_id)
            .ok_or(TaskError::ProjectNotFound)?;
        let parent_chain = self.build_parent_chain(task.parent_id.as_ref());
        let relevant_insights = self.insights.search(task.context_brief.as_deref().unwrap_or(""));

        Ok(ContextBrief {
            task,
            project,
            parent_chain,
            relevant_insights,
        })
    }
}

impl TaskManager for TaskService {
    fn branch(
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

        let now = Utc::now();
        let task = Task::new(TaskData {
            id: TaskId::parse(1).unwrap(),
            project_id: project_id.clone(),
            parent_id,
            name,
            title,
            context_brief: Some(context_brief),
            summary: None,
            claude_session: Some(claude_session.clone()),
            created_at: now,
            updated_at: now,
        });

        let task_id = self.tasks.create(&task);

        let created = self.tasks.get(&task_id).unwrap();
        let brief = self.build_brief(created)?;
        let spawn_command = self.spawner.spawn_command(&brief.task, &brief);

        Ok(BranchResult {
            task_id,
            claude_session,
            spawn_command,
        })
    }

    fn transition(&self, id: &TaskId, to: TaskStatus) -> Result<TaskSummary, TaskError> {
        let summary = self.tasks.get(id).ok_or(TaskError::TaskNotFound)?;
        let mut new_summary = summary.into_typed().transition(to)?;
        new_summary.updated_at = Utc::now();
        self.tasks.save(&new_summary);
        Ok(new_summary)
    }

    fn complete(&self, id: &TaskId, text: &str) -> Result<TaskSummary, TaskError> {
        let summary = self.tasks.get(id).ok_or(TaskError::TaskNotFound)?;
        if summary.status == TaskStatus::Completed {
            return Err(TaskError::AlreadyCompleted);
        }
        let mut new_summary = summary.into_typed().complete(text.into())?;
        new_summary.updated_at = Utc::now();
        self.tasks.save(&new_summary);
        Ok(new_summary)
    }

    fn get(&self, id: &TaskId) -> Option<TaskSummary> {
        self.tasks.get(id)
    }

    fn context(&self, project_id: &ProjectId, name: &TaskName) -> Result<ContextBrief, TaskError> {
        let task = self.tasks.get_by_name(project_id, name)
            .ok_or(TaskError::TaskNotFound)?;
        self.build_brief(task)
    }

    fn children(&self, id: &TaskId) -> Vec<TaskSummary> {
        self.tasks.children(id)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use godchat_core::mocks::*;
    use godchat_core::mocks::fixtures::{pid, tid, tname};

    const ALPHA: &str = "alpha";

    struct Harness {
        projects: Arc<InMemoryProjectRepo>,
        tasks: Arc<InMemoryTaskRepo>,
        insights: Arc<StubInsightStore>,
        spawner: Arc<EchoSpawner>,
    }

    impl Harness {
        fn new() -> Self {
            let h = Self {
                projects: Arc::new(InMemoryProjectRepo::new()),
                tasks: Arc::new(InMemoryTaskRepo::new()),
                insights: Arc::new(StubInsightStore::new()),
                spawner: Arc::new(EchoSpawner::new()),
            };

            h.projects.upsert(&Project {
                id: pid(ALPHA),
                name: "Alpha".into(),
                tier: Tier::Critical,
                status: ProjectStatus::Active,
            });

            h
        }

        fn service(&self) -> TaskService {
            TaskService::new(
                self.projects.clone(),
                self.tasks.clone(),
                self.insights.clone(),
                self.spawner.clone(),
            )
        }
    }

    #[test]
    fn branch_creates_task_and_returns_spawn_command() {
        let h = Harness::new();
        let svc = h.service();

        let result = svc
            .branch(
                &pid(ALPHA),
                tname("fix-auth"),
                "Fix authentication".into(),
                "Auth is broken because...".into(),
                None,
            )
            .unwrap();

        assert_eq!(result.claude_session, format!("{ALPHA}-fix-auth"));
        assert_eq!(result.spawn_command, format!("godchat start {ALPHA}/fix-auth"));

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
                &pid("nonexistent"),
                tname("whatever"),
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
                &pid(ALPHA),
                tname("grpc-redesign"),
                "Redesign gRPC".into(),
                "top level".into(),
                None,
            )
            .unwrap();

        let child = svc
            .branch(
                &pid(ALPHA),
                tname("handle-reconnects"),
                "Handle reconnects".into(),
                "child context".into(),
                Some(parent.task_id.clone()),
            )
            .unwrap();

        let children = svc.children(&parent.task_id);
        assert_eq!(children.len(), 1);
        assert_eq!(children[0].name, tname("handle-reconnects"));

        let _ = child;
    }

    #[test]
    fn valid_transitions() {
        let h = Harness::new();
        let svc = h.service();

        let result = svc
            .branch(
                &pid(ALPHA),
                tname("task-a"),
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
                &pid(ALPHA),
                tname("task-b"),
                "Task B".into(),
                "brief".into(),
                None,
            )
            .unwrap();

        let err = svc
            .transition(&result.task_id, TaskStatus::Completed)
            .unwrap_err();

        assert!(matches!(err, TaskError::InvalidTransition(_)));
    }

    #[test]
    fn complete_sets_summary() {
        let h = Harness::new();
        let svc = h.service();

        let result = svc
            .branch(
                &pid(ALPHA),
                tname("task-c"),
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
                &pid(ALPHA),
                tname("task-d"),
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
    fn context_returns_brief_for_existing_task() {
        let h = Harness::new();
        let svc = h.service();

        svc.branch(
            &pid(ALPHA),
            tname("fix-auth"),
            "Fix authentication".into(),
            "Auth is broken".into(),
            None,
        )
        .unwrap();

        let brief = svc.context(&pid(ALPHA), &tname("fix-auth")).unwrap();
        assert_eq!(brief.task.name, tname("fix-auth"));
        assert_eq!(brief.project.id, pid(ALPHA));
        assert_eq!(brief.task.context_brief.as_deref(), Some("Auth is broken"));
    }

    #[test]
    fn context_not_found() {
        let h = Harness::new();
        let svc = h.service();

        let err = svc.context(&pid(ALPHA), &tname("nonexistent")).unwrap_err();
        assert_eq!(err, TaskError::TaskNotFound);
    }

    #[test]
    fn transition_unknown_task_is_error() {
        let h = Harness::new();
        let svc = h.service();

        let err = svc
            .transition(&tid(999), TaskStatus::Executing)
            .unwrap_err();

        assert_eq!(err, TaskError::TaskNotFound);
    }
}
