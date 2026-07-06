use crate::types::*;

pub trait ProjectRepo {
    fn list(&self) -> Vec<Project>;
    fn get(&self, id: &ProjectId) -> Option<Project>;
    fn upsert(&self, project: &Project);
}

pub trait TaskRepo {
    fn create(&self, task: &Task) -> TaskId;
    fn get(&self, id: &TaskId) -> Option<Task>;
    fn list_by_project(&self, project_id: &ProjectId) -> Vec<Task>;
    fn update_status(&self, id: &TaskId, status: TaskStatus);
    fn complete(&self, id: &TaskId, summary: &str);
    fn children(&self, parent_id: &TaskId) -> Vec<Task>;
}

pub trait InsightStore {
    fn add(&self, content: &str, links: &[InsightLink]) -> Insight;
    fn search(&self, query: &str) -> Vec<Insight>;
    fn related(&self, target: &InsightLink) -> Vec<Insight>;
}

pub trait Spawner {
    fn spawn_command(&self, task: &Task, brief: &ContextBrief) -> String;
}
