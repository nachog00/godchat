use godchat_core::ports::{ProjectRepo, TaskRepo};
use godchat_core::types::*;

pub struct ProjectService<'a> {
    projects: &'a dyn ProjectRepo,
    tasks: &'a dyn TaskRepo,
}

pub struct ProjectOverview {
    pub project: Project,
    pub active_tasks: Vec<TaskSummary>,
    pub blocked_tasks: Vec<TaskSummary>,
    pub completed_count: usize,
    pub total_count: usize,
}

pub struct StatusReport {
    pub overviews: Vec<ProjectOverview>,
}

impl<'a> ProjectService<'a> {
    pub fn new(projects: &'a dyn ProjectRepo, tasks: &'a dyn TaskRepo) -> Self {
        Self { projects, tasks }
    }

    pub fn list(&self) -> Vec<Project> {
        self.projects.list()
    }

    pub fn get(&self, id: &ProjectId) -> Option<Project> {
        self.projects.get(id)
    }

    pub fn upsert(&self, project: &Project) {
        self.projects.upsert(project);
    }

    pub fn overview(&self, id: &ProjectId) -> Option<ProjectOverview> {
        let project = self.projects.get(id)?;
        let all_tasks = self.tasks.list_by_project(id);

        let active_tasks: Vec<_> = all_tasks
            .iter()
            .filter(|t| matches!(
                t.status,
                TaskStatus::Conceptualizing
                    | TaskStatus::Planning
                    | TaskStatus::Executing
                    | TaskStatus::Reviewing
            ))
            .cloned()
            .collect();

        let blocked_tasks: Vec<_> = all_tasks
            .iter()
            .filter(|t| matches!(t.status, TaskStatus::Blocked | TaskStatus::Stale))
            .cloned()
            .collect();

        let completed_count = all_tasks
            .iter()
            .filter(|t| t.status == TaskStatus::Completed)
            .count();

        Some(ProjectOverview {
            project,
            active_tasks,
            blocked_tasks,
            completed_count,
            total_count: all_tasks.len(),
        })
    }

    pub fn status_report(&self) -> StatusReport {
        let overviews = self
            .projects
            .list()
            .iter()
            .filter(|p| p.status != ProjectStatus::Archived)
            .filter_map(|p| self.overview(&p.id))
            .collect();

        StatusReport { overviews }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use godchat_core::mocks::*;

    const ZAINO: &str = "zaino";

    fn setup() -> (InMemoryProjectRepo, InMemoryTaskRepo) {
        let projects = InMemoryProjectRepo::new();
        let tasks = InMemoryTaskRepo::new();

        projects.upsert(&Project {
            id: ProjectId::parse(ZAINO).unwrap(),
            name: "Zaino".into(),
            tier: Tier::Critical,
            status: ProjectStatus::Active,
        });

        projects.upsert(&Project {
            id: ProjectId::parse("godchat").unwrap(),
            name: "Godchat".into(),
            tier: Tier::Side,
            status: ProjectStatus::Active,
        });

        (projects, tasks)
    }

    fn insert_task(tasks: &InMemoryTaskRepo, project: &str, name: &str, status: TaskStatus) {
        let task = Task::new(TaskData {
            id: TaskId::parse(1).unwrap(),
            project_id: ProjectId::parse(project).unwrap(),
            parent_id: None,
            name: TaskName::parse(name).unwrap(),
            title: name.into(),
            context_brief: None,
            summary: None,
            claude_session: None,
        });
        let id = tasks.create(&task);
        if status != TaskStatus::Conceptualizing {
            let mut summary = tasks.get(&id).unwrap();
            summary.status = status;
            tasks.save(&summary);
        }
    }

    #[test]
    fn overview_splits_by_status() {
        let (projects, tasks) = setup();
        insert_task(&tasks, ZAINO, "fix-auth", TaskStatus::Executing);
        insert_task(&tasks, ZAINO, "grpc-redesign", TaskStatus::Planning);
        insert_task(&tasks, ZAINO, "stale-thing", TaskStatus::Stale);
        insert_task(&tasks, ZAINO, "done-thing", TaskStatus::Completed);

        let svc = ProjectService::new(&projects, &tasks);
        let overview = svc.overview(&ProjectId::parse(ZAINO).unwrap()).unwrap();

        assert_eq!(overview.active_tasks.len(), 2);
        assert_eq!(overview.blocked_tasks.len(), 1);
        assert_eq!(overview.completed_count, 1);
        assert_eq!(overview.total_count, 4);
    }

    #[test]
    fn overview_missing_project_returns_none() {
        let (projects, tasks) = setup();
        let svc = ProjectService::new(&projects, &tasks);

        assert!(svc.overview(&ProjectId::parse("nonexistent").unwrap()).is_none());
    }

    #[test]
    fn status_report_excludes_archived() {
        let (projects, tasks) = setup();
        projects.upsert(&Project {
            id: ProjectId::parse("old-stuff").unwrap(),
            name: "Old".into(),
            tier: Tier::Idea,
            status: ProjectStatus::Archived,
        });

        let svc = ProjectService::new(&projects, &tasks);
        let report = svc.status_report();

        assert_eq!(report.overviews.len(), 2);
        assert!(report.overviews.iter().all(|o| o.project.status != ProjectStatus::Archived));
    }

    #[test]
    fn status_report_empty_projects_have_zero_tasks() {
        let (projects, tasks) = setup();
        let svc = ProjectService::new(&projects, &tasks);
        let report = svc.status_report();

        assert!(report.overviews.iter().all(|o| o.total_count == 0));
    }
}
