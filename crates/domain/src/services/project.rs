use std::sync::Arc;

use godchat_core::ports::{ProjectRepo, TaskRepo, ProjectManager};
use godchat_core::types::*;

pub struct ProjectService {
    projects: Arc<dyn ProjectRepo>,
    tasks: Arc<dyn TaskRepo>,
}

impl ProjectService {
    pub fn new(projects: Arc<dyn ProjectRepo>, tasks: Arc<dyn TaskRepo>) -> Self {
        Self { projects, tasks }
    }
}

impl ProjectManager for ProjectService {
    fn list(&self) -> Vec<Project> {
        self.projects.list()
    }

    fn get(&self, id: &ProjectId) -> Option<Project> {
        self.projects.get(id)
    }

    fn upsert(&self, project: &Project) {
        self.projects.upsert(project);
    }

    fn overview(&self, id: &ProjectId) -> Option<ProjectOverview> {
        let project = self.projects.get(id)?;
        let tasks = self.tasks.list_by_project(id);
        Some(ProjectOverview::from_tasks(project, tasks))
    }

    fn status_report(&self) -> StatusReport {
        let overviews = self
            .projects
            .list()
            .iter()
            .filter(|p| p.status != ProjectStatus::Archived)
            .filter_map(|p| self.overview(&p.id))
            .collect();

        StatusReport::from_overviews(overviews)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use godchat_core::mocks::*;
    use godchat_core::mocks::fixtures::{pid, tname};

    const ALPHA: &str = "alpha";

    fn setup() -> (Arc<InMemoryProjectRepo>, Arc<InMemoryTaskRepo>) {
        let projects = Arc::new(InMemoryProjectRepo::new());
        let tasks = Arc::new(InMemoryTaskRepo::new());

        projects.upsert(&Project {
            id: pid(ALPHA),
            name: "Alpha".into(),
            tier: Tier::Critical,
            status: ProjectStatus::Active,
        });

        projects.upsert(&Project {
            id: pid("beta"),
            name: "Beta".into(),
            tier: Tier::Side,
            status: ProjectStatus::Active,
        });

        (projects, tasks)
    }

    fn insert_task(tasks: &dyn TaskRepo, project: &str, name: &str, status: TaskStatus) {
        let now = Utc::now();
        let task = Task::new(TaskData {
            id: TaskId::parse(1).unwrap(),
            project_id: pid(project),
            parent_id: None,
            name: tname(name),
            title: name.into(),
            context_brief: None,
            summary: None,
            claude_session: None,
            created_at: now,
            updated_at: now,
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
        insert_task(tasks.as_ref(), ALPHA, "fix-auth", TaskStatus::Executing);
        insert_task(tasks.as_ref(), ALPHA, "grpc-redesign", TaskStatus::Planning);
        insert_task(tasks.as_ref(), ALPHA, "stale-thing", TaskStatus::Stale);
        insert_task(tasks.as_ref(), ALPHA, "done-thing", TaskStatus::Completed);

        let svc = ProjectService::new(projects.clone(), tasks.clone());
        let overview = svc.overview(&pid(ALPHA)).unwrap();

        assert_eq!(overview.active_tasks.len(), 2);
        assert_eq!(overview.blocked_tasks.len(), 1);
        assert_eq!(overview.completed_count, 1);
        assert_eq!(overview.total_count, 4);
    }

    #[test]
    fn overview_missing_project_returns_none() {
        let (projects, tasks) = setup();
        let svc = ProjectService::new(projects.clone(), tasks.clone());

        assert!(svc.overview(&pid("nonexistent")).is_none());
    }

    #[test]
    fn status_report_excludes_archived() {
        let (projects, tasks) = setup();
        projects.upsert(&Project {
            id: pid("old-stuff"),
            name: "Old".into(),
            tier: Tier::Idea,
            status: ProjectStatus::Archived,
        });

        let svc = ProjectService::new(projects.clone(), tasks.clone());
        let report = svc.status_report();

        assert_eq!(report.overviews.len(), 2);
        assert!(report.overviews.iter().all(|o| o.project.status != ProjectStatus::Archived));
    }

    #[test]
    fn status_report_empty_projects_have_zero_tasks() {
        let (projects, tasks) = setup();
        let svc = ProjectService::new(projects.clone(), tasks.clone());
        let report = svc.status_report();

        assert!(report.overviews.iter().all(|o| o.total_count == 0));
    }
}
