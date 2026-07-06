use crate::types::*;

pub trait ProjectRepo {
    fn list(&self) -> Vec<Project>;
    fn get(&self, id: &str) -> Option<Project>;
    fn upsert(&self, project: &Project);
}

pub trait TaskRepo {
    fn create(&self, task: &Task) -> i64;
    fn get(&self, id: i64) -> Option<Task>;
    fn list_by_project(&self, project_id: &str) -> Vec<Task>;
    fn update_status(&self, id: i64, status: TaskStatus);
    fn complete(&self, id: i64, summary: &str);
    fn children(&self, parent_id: i64) -> Vec<Task>;
}

pub trait InsightStore {
    fn add(&self, content: &str, links: &[InsightLink]) -> i64;
    fn search(&self, query: &str) -> Vec<Insight>;
    fn related(&self, target: &InsightLink) -> Vec<Insight>;
}

pub trait Spawner {
    fn spawn_command(&self, task: &Task, brief: &ContextBrief) -> String;
}
