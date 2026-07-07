use schemars::JsonSchema;
use serde::Deserialize;

#[derive(Deserialize, JsonSchema)]
pub struct ProjectContextInput {
    /// Project slug (e.g. "zaino", "godchat")
    pub project_id: String,
}

#[derive(Deserialize, JsonSchema)]
pub struct BranchTaskInput {
    /// Project slug
    pub project_id: String,
    /// Task slug (e.g. "fix-auth", "grpc-redesign")
    pub name: String,
    /// Human-readable title
    pub title: String,
    /// Brief context for the new session
    pub context_brief: String,
    /// Parent task ID, if this is a subtask
    pub parent_id: Option<i64>,
}

#[derive(Deserialize, JsonSchema)]
pub struct TransitionTaskInput {
    /// Task ID (numeric)
    pub task_id: i64,
    /// Target status: planning, executing, reviewing, blocked, stale, conceptualizing
    pub to: String,
}

#[derive(Deserialize, JsonSchema)]
pub struct CompleteTaskInput {
    /// Task ID (numeric)
    pub task_id: i64,
    /// One-line completion summary
    pub summary: String,
}

#[derive(Deserialize, JsonSchema)]
pub struct SearchInsightsInput {
    /// Search query
    pub query: String,
}

#[derive(Deserialize, JsonSchema)]
pub struct LinkInput {
    /// Link target kind: project, task, insight, topic
    pub kind: String,
    /// Target identifier
    pub target: String,
}

#[derive(Deserialize, JsonSchema)]
pub struct StoreInsightInput {
    /// Insight content (keep it short -- signpost, not dump)
    pub content: String,
    /// Links to projects, tasks, topics, or other insights
    pub links: Vec<LinkInput>,
}
