use std::collections::HashMap;
use std::sync::Mutex;

use crate::ports::ProjectRepo;
use crate::types::*;

pub struct InMemoryProjectRepo {
    projects: Mutex<HashMap<ProjectId, Project>>,
}

impl InMemoryProjectRepo {
    pub fn new() -> Self {
        Self {
            projects: Mutex::new(HashMap::new()),
        }
    }
}

impl ProjectRepo for InMemoryProjectRepo {
    fn list(&self) -> Vec<Project> {
        self.projects.lock().unwrap().values().cloned().collect()
    }

    fn get(&self, id: &ProjectId) -> Option<Project> {
        self.projects.lock().unwrap().get(id).cloned()
    }

    fn upsert(&self, project: &Project) {
        self.projects
            .lock()
            .unwrap()
            .insert(project.id.clone(), project.clone());
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mocks::fixtures::pid;

    fn test_project() -> Project {
        Project {
            id: pid("alpha"),
            name: "Alpha".into(),
            tier: Tier::Critical,
            status: ProjectStatus::Active,
        }
    }

    #[test]
    fn upsert_and_get() {
        let repo = InMemoryProjectRepo::new();
        let project = test_project();

        repo.upsert(&project);

        let found = repo.get(&project.id).unwrap();
        assert_eq!(found.id, project.id);
        assert_eq!(found.name, project.name);
    }

    #[test]
    fn get_missing_returns_none() {
        let repo = InMemoryProjectRepo::new();
        assert!(repo.get(&pid("nonexistent")).is_none());
    }

    #[test]
    fn list_returns_all() {
        let repo = InMemoryProjectRepo::new();

        repo.upsert(&test_project());
        repo.upsert(&Project {
            id: pid("beta"),
            name: "Beta".into(),
            tier: Tier::Side,
            status: ProjectStatus::Active,
        });

        assert_eq!(repo.list().len(), 2);
    }

    #[test]
    fn upsert_overwrites() {
        let repo = InMemoryProjectRepo::new();
        let mut project = test_project();

        repo.upsert(&project);
        project.tier = Tier::Side;
        repo.upsert(&project);

        let found = repo.get(&project.id).unwrap();
        assert_eq!(found.tier, Tier::Side);
    }
}
