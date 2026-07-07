use std::cell::RefCell;
use std::collections::HashMap;

use crate::ports::TaskRepo;
use crate::types::*;

pub struct InMemoryTaskRepo {
    tasks: RefCell<HashMap<TaskId, TaskSummary>>,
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
    fn create(&self, task: &Task<Conceptualizing>) -> TaskId {
        let mut next = self.next_id.borrow_mut();
        let id = TaskId::parse(*next).unwrap();
        *next += 1;

        let mut summary = task.to_summary();
        summary.id = id.clone();
        self.tasks.borrow_mut().insert(id.clone(), summary);
        id
    }

    fn get(&self, id: &TaskId) -> Option<TaskSummary> {
        self.tasks.borrow().get(id).cloned()
    }

    fn list_by_project(&self, project_id: &ProjectId) -> Vec<TaskSummary> {
        self.tasks
            .borrow()
            .values()
            .filter(|t| t.project_id == *project_id)
            .cloned()
            .collect()
    }

    fn save(&self, task: &TaskSummary) {
        self.tasks
            .borrow_mut()
            .insert(task.id.clone(), task.clone());
    }

    fn children(&self, parent_id: &TaskId) -> Vec<TaskSummary> {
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

    const ZAINO: &str = "zaino";

    fn test_task() -> Task<Conceptualizing> {
        Task::new(TaskData {
            id: TaskId::parse(1).unwrap(),
            project_id: ProjectId::parse(ZAINO).unwrap(),
            parent_id: None,
            name: TaskName::parse("fix-auth").unwrap(),
            title: "Fix authentication".into(),
            context_brief: None,
            summary: None,
            claude_session: None,
            created_at: Utc::now(),
            updated_at: Utc::now(),
        })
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
        assert_eq!(found.status, TaskStatus::Conceptualizing);
    }

    #[test]
    fn save_persists_state_change() {
        let repo = InMemoryTaskRepo::new();
        let id = repo.create(&test_task());

        let summary = repo.get(&id).unwrap();
        let typed = summary.into_typed();
        match typed {
            AnyTask::Conceptualizing(task) => {
                let executing = task.execute();
                repo.save(&executing.to_summary());
            }
            _ => panic!("expected Conceptualizing"),
        }

        let found = repo.get(&id).unwrap();
        assert_eq!(found.status, TaskStatus::Executing);
    }

    #[test]
    fn list_by_project_filters() {
        let repo = InMemoryTaskRepo::new();
        repo.create(&test_task());
        repo.create(&Task::new(TaskData {
            project_id: ProjectId::parse("other").unwrap(),
            ..test_task().data
        }));

        let zaino_tasks = repo.list_by_project(&ProjectId::parse(ZAINO).unwrap());
        assert_eq!(zaino_tasks.len(), 1);
    }

    #[test]
    fn children_finds_subtasks() {
        let repo = InMemoryTaskRepo::new();
        let parent_id = repo.create(&test_task());
        repo.create(&Task::new(TaskData {
            parent_id: Some(parent_id.clone()),
            name: TaskName::parse("subtask").unwrap(),
            ..test_task().data
        }));

        let kids = repo.children(&parent_id);
        assert_eq!(kids.len(), 1);
    }
}
