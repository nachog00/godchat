use std::cell::RefCell;
use std::collections::HashMap;

use crate::ports::TaskRepo;
use crate::types::*;

pub struct InMemoryTaskRepo {
    tasks: RefCell<HashMap<TaskId, Task>>,
    next_id: RefCell<i64>,
}

impl InMemoryTaskRepo {
    pub fn new() -> Self {
        Self {
            tasks: RefCell::new(HashMap::new()),
            next_id: RefCell::new(1),
        }
    }
}

impl TaskRepo for InMemoryTaskRepo {
    fn create(&self, task: &Task) -> TaskId {
        let mut next = self.next_id.borrow_mut();
        let id = TaskId::parse(*next).unwrap();
        *next += 1;

        let mut stored = task.clone();
        stored.id = id.clone();
        self.tasks.borrow_mut().insert(id.clone(), stored);
        id
    }

    fn get(&self, id: &TaskId) -> Option<Task> {
        self.tasks.borrow().get(id).cloned()
    }

    fn list_by_project(&self, project_id: &ProjectId) -> Vec<Task> {
        self.tasks
            .borrow()
            .values()
            .filter(|t| t.project_id == *project_id)
            .cloned()
            .collect()
    }

    fn update_status(&self, id: &TaskId, status: TaskStatus) {
        if let Some(task) = self.tasks.borrow_mut().get_mut(id) {
            task.status = status;
        }
    }

    fn complete(&self, id: &TaskId, summary: &str) {
        if let Some(task) = self.tasks.borrow_mut().get_mut(id) {
            task.status = TaskStatus::Completed;
            task.summary = Some(summary.to_owned());
        }
    }

    fn children(&self, parent_id: &TaskId) -> Vec<Task> {
        self.tasks
            .borrow()
            .values()
            .filter(|t| t.parent_id.as_ref() == Some(parent_id))
            .cloned()
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn test_task() -> Task {
        Task {
            id: TaskId::parse(1).unwrap(),
            project_id: ProjectId::parse("zaino").unwrap(),
            parent_id: None,
            name: TaskName::parse("fix-auth").unwrap(),
            title: "Fix authentication".into(),
            status: TaskStatus::Conceptualizing,
            context_brief: None,
            summary: None,
            claude_session: None,
        }
    }

    #[test]
    fn create_assigns_id() {
        let repo = InMemoryTaskRepo::new();
        let id = repo.create(&test_task());
        assert_eq!(id.as_i64(), 1);
    }

    #[test]
    fn create_increments_id() {
        let repo = InMemoryTaskRepo::new();
        let id1 = repo.create(&test_task());
        let id2 = repo.create(&test_task());
        assert_eq!(id1.as_i64(), 1);
        assert_eq!(id2.as_i64(), 2);
    }

    #[test]
    fn get_after_create() {
        let repo = InMemoryTaskRepo::new();
        let id = repo.create(&test_task());
        let found = repo.get(&id).unwrap();
        assert_eq!(found.name, TaskName::parse("fix-auth").unwrap());
    }

    #[test]
    fn update_status() {
        let repo = InMemoryTaskRepo::new();
        let id = repo.create(&test_task());

        repo.update_status(&id, TaskStatus::Executing);

        let found = repo.get(&id).unwrap();
        assert_eq!(found.status, TaskStatus::Executing);
    }

    #[test]
    fn complete_sets_status_and_summary() {
        let repo = InMemoryTaskRepo::new();
        let id = repo.create(&test_task());

        repo.complete(&id, "done: cursor-based resume");

        let found = repo.get(&id).unwrap();
        assert_eq!(found.status, TaskStatus::Completed);
        assert_eq!(found.summary.as_deref(), Some("done: cursor-based resume"));
    }

    #[test]
    fn list_by_project_filters() {
        let repo = InMemoryTaskRepo::new();
        repo.create(&test_task());
        repo.create(&Task {
            project_id: ProjectId::parse("other").unwrap(),
            ..test_task()
        });

        let zaino_tasks = repo.list_by_project(&ProjectId::parse("zaino").unwrap());
        assert_eq!(zaino_tasks.len(), 1);
    }

    #[test]
    fn children_finds_subtasks() {
        let repo = InMemoryTaskRepo::new();
        let parent_id = repo.create(&test_task());
        repo.create(&Task {
            parent_id: Some(parent_id.clone()),
            name: TaskName::parse("subtask").unwrap(),
            ..test_task()
        });

        let kids = repo.children(&parent_id);
        assert_eq!(kids.len(), 1);
    }
}
