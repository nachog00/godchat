use super::{Insight, Project, TaskSummary};

#[derive(Debug, Clone)]
pub struct ContextBrief {
    pub task: TaskSummary,
    pub project: Project,
    pub parent_chain: Vec<TaskSummary>,
    pub relevant_insights: Vec<Insight>,
}
