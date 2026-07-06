use super::{Insight, Project, Task};

#[derive(Debug, Clone)]
pub struct ContextBrief {
    pub task: Task,
    pub project: Project,
    pub parent_chain: Vec<Task>,
    pub relevant_insights: Vec<Insight>,
}
