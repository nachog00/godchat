use std::cell::RefCell;
use std::collections::HashMap;

use crate::ports::ProjectRepo;
use crate::types::*;

pub struct InMemoryProjectRepo {
    projects: RefCell<HashMap<ProjectId, Project>>,
}

impl InMemoryProjectRepo {
    pub fn new() -> Self {
        Self {
            projects: RefCell::new(HashMap::new()),
        }
    }
}

impl ProjectRepo for InMemoryProjectRepo {
    fn list(&self) -> Vec<Project> {
        self.projects.borrow().values().cloned().collect()
    }

    fn get(&self, id: &ProjectId) -> Option<Project> {
        self.projects.borrow().get(id).cloned()
    }

    fn upsert(&self, project: &Project) {
        self.projects
            .borrow_mut()
            .insert(project.id.clone(), project.clone());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn test_project() -> Project {
        Project {
            id: ProjectId::parse("zaino").unwrap(),
            name: "Zaino".into(),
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
        assert_eq!(found.name, "Zaino");
    }

    #[test]
    fn get_missing_returns_none() {
        let repo = InMemoryProjectRepo::new();
        let id = ProjectId::parse("nonexistent").unwrap();
        assert!(repo.get(&id).is_none());
    }

    #[test]
    fn list_returns_all() {
        let repo = InMemoryProjectRepo::new();

        repo.upsert(&test_project());
        repo.upsert(&Project {
            id: ProjectId::parse("godchat").unwrap(),
            name: "Godchat".into(),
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
