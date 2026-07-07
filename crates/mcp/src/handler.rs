use std::sync::Arc;

use rmcp::handler::server::wrapper::Parameters;
use rmcp::model::{CallToolResult, ContentBlock};
use rmcp::{ErrorData, ServerHandler, tool, tool_handler, tool_router};

use godchat_core::ports::{InsightStore, ProjectManager, TaskManager};
use godchat_core::types::*;

use crate::format;
use crate::input::*;

pub struct GodchatMcp {
    projects: Arc<dyn ProjectManager>,
    tasks: Arc<dyn TaskManager>,
    insights: Arc<dyn InsightStore>,
}

impl GodchatMcp {
    pub fn new(
        projects: Arc<dyn ProjectManager>,
        tasks: Arc<dyn TaskManager>,
        insights: Arc<dyn InsightStore>,
    ) -> Self {
        Self { projects, tasks, insights }
    }
}

#[tool_router]
impl GodchatMcp {
    #[tool(description = "Get project context: metadata, active tasks, blocked/stale tasks, completion stats. Call this at session start to orient yourself.")]
    async fn project_context(
        &self,
        Parameters(input): Parameters<ProjectContextInput>,
    ) -> Result<CallToolResult, ErrorData> {
        let pid = ProjectId::parse(&input.project_id).map_err(|e| {
            ErrorData::invalid_params(e.to_string(), None)
        })?;

        match self.projects.overview(&pid) {
            Some(overview) => Ok(CallToolResult::success(vec![
                ContentBlock::text(format::format_overview(&overview)),
            ])),
            None => Ok(CallToolResult::error(vec![
                ContentBlock::text(format!("project '{}' not found", input.project_id)),
            ])),
        }
    }

    #[tool(description = "Branch a new task: registers it, generates a context brief and spawn command. Use when work deserves its own session.")]
    async fn branch_task(
        &self,
        Parameters(input): Parameters<BranchTaskInput>,
    ) -> Result<CallToolResult, ErrorData> {
        let pid = ProjectId::parse(&input.project_id).map_err(|e| {
            ErrorData::invalid_params(e.to_string(), None)
        })?;
        let name = TaskName::parse(&input.name).map_err(|e| {
            ErrorData::invalid_params(e.to_string(), None)
        })?;
        let parent_id = input
            .parent_id
            .map(|id| TaskId::parse(id))
            .transpose()
            .map_err(|e| ErrorData::invalid_params(e.to_string(), None))?;

        match self.tasks.branch(&pid, name, input.title, input.context_brief, parent_id) {
            Ok(result) => Ok(CallToolResult::success(vec![
                ContentBlock::text(format::format_branch_result(&result)),
            ])),
            Err(e) => Ok(CallToolResult::error(vec![
                ContentBlock::text(e.to_string()),
            ])),
        }
    }

    #[tool(description = "Transition a task to a new status. Valid transitions depend on current state (e.g. conceptualizing->planning, executing->reviewing).")]
    async fn transition_task(
        &self,
        Parameters(input): Parameters<TransitionTaskInput>,
    ) -> Result<CallToolResult, ErrorData> {
        let tid = TaskId::parse(input.task_id).map_err(|e| {
            ErrorData::invalid_params(e.to_string(), None)
        })?;
        let to: TaskStatus = input.to.parse().map_err(|_| {
            ErrorData::invalid_params(
                format!("invalid status '{}' — use: conceptualizing, planning, executing, reviewing, blocked, stale", input.to),
                None,
            )
        })?;

        match self.tasks.transition(&tid, to) {
            Ok(summary) => Ok(CallToolResult::success(vec![
                ContentBlock::text(format::format_task_summary(&summary)),
            ])),
            Err(e) => Ok(CallToolResult::error(vec![
                ContentBlock::text(e.to_string()),
            ])),
        }
    }

    #[tool(description = "Complete a task with a one-line summary. Only works from executing or reviewing state.")]
    async fn complete_task(
        &self,
        Parameters(input): Parameters<CompleteTaskInput>,
    ) -> Result<CallToolResult, ErrorData> {
        let tid = TaskId::parse(input.task_id).map_err(|e| {
            ErrorData::invalid_params(e.to_string(), None)
        })?;

        match self.tasks.complete(&tid, &input.summary) {
            Ok(summary) => Ok(CallToolResult::success(vec![
                ContentBlock::text(format::format_task_summary(&summary)),
            ])),
            Err(e) => Ok(CallToolResult::error(vec![
                ContentBlock::text(e.to_string()),
            ])),
        }
    }

    #[tool(description = "Search for relevant insights by meaning. Returns ranked results with links to projects/tasks/topics.")]
    async fn search_insights(
        &self,
        Parameters(input): Parameters<SearchInsightsInput>,
    ) -> Result<CallToolResult, ErrorData> {
        let results = self.insights.search(&input.query);
        if results.is_empty() {
            return Ok(CallToolResult::success(vec![
                ContentBlock::text("No insights found."),
            ]));
        }
        let text: Vec<String> = results.iter().map(format::format_insight).collect();
        Ok(CallToolResult::success(vec![
            ContentBlock::text(text.join("\n\n")),
        ]))
    }

    #[tool(description = "Store a lightweight insight with links to projects, tasks, topics, or other insights. Keep it short — signpost, not dump.")]
    async fn store_insight(
        &self,
        Parameters(input): Parameters<StoreInsightInput>,
    ) -> Result<CallToolResult, ErrorData> {
        let links: Result<Vec<InsightLink>, ErrorData> = input
            .links
            .iter()
            .map(|l| {
                let target_kind = match l.kind.as_str() {
                    "project" => Ok(LinkTarget::Project),
                    "task" => Ok(LinkTarget::Task),
                    "insight" => Ok(LinkTarget::Insight),
                    "topic" => Ok(LinkTarget::Topic),
                    other => Err(ErrorData::invalid_params(
                        format!("invalid link kind '{other}' — use: project, task, insight, topic"),
                        None,
                    )),
                }?;
                Ok(InsightLink {
                    target_kind,
                    target_id: l.target.clone(),
                })
            })
            .collect();
        let links = links?;

        let insight = self.insights.add(&input.content, &links);
        Ok(CallToolResult::success(vec![
            ContentBlock::text(format::format_insight(&insight)),
        ]))
    }
}

#[tool_handler(
    name = "godchat",
    version = "0.1.0",
    instructions = "godchat project management hub. Use project_context at session start to orient. Use branch_task to spawn subtasks. Signal transitions as you work."
)]
impl ServerHandler for GodchatMcp {}

#[cfg(test)]
mod tests {
    use super::*;

    use godchat_core::mocks::*;
    use godchat_core::mocks::fixtures::pid;
    use godchat_core::ports::ProjectRepo;
    use godchat_domain::services::{ProjectService, TaskService};

    const ALPHA: &str = "alpha";

    fn harness() -> GodchatMcp {
        let projects = Arc::new(InMemoryProjectRepo::new());
        let tasks = Arc::new(InMemoryTaskRepo::new());
        let insights = Arc::new(StubInsightStore::new());
        let spawner = Arc::new(EchoSpawner::new());

        projects.upsert(&Project {
            id: pid(ALPHA),
            name: "Alpha".into(),
            tier: Tier::Critical,
            status: ProjectStatus::Active,
        });

        let project_svc = Arc::new(ProjectService::new(projects.clone(), tasks.clone()));
        let task_svc = Arc::new(TaskService::new(projects, tasks, insights.clone(), spawner));

        GodchatMcp::new(project_svc, task_svc, insights)
    }

    fn text_of(result: &CallToolResult) -> &str {
        result
            .content
            .first()
            .and_then(|c| c.as_text())
            .map(|t| t.text.as_str())
            .expect("expected text content")
    }

    fn is_error(result: &CallToolResult) -> bool {
        result.is_error == Some(true)
    }

    // -- project_context --

    #[tokio::test]
    async fn project_context_returns_overview() {
        let mcp = harness();
        let result = mcp
            .project_context(Parameters(ProjectContextInput {
                project_id: ALPHA.into(),
            }))
            .await
            .unwrap();

        assert!(!is_error(&result));
        let text = text_of(&result);
        assert!(text.contains("Alpha"));
        assert!(text.contains("critical"));
    }

    #[tokio::test]
    async fn project_context_missing_project() {
        let mcp = harness();
        let result = mcp
            .project_context(Parameters(ProjectContextInput {
                project_id: "nonexistent".into(),
            }))
            .await
            .unwrap();

        assert!(is_error(&result));
        assert!(text_of(&result).contains("not found"));
    }

    #[tokio::test]
    async fn project_context_invalid_id() {
        let mcp = harness();
        let result = mcp
            .project_context(Parameters(ProjectContextInput {
                project_id: "INVALID!!".into(),
            }))
            .await;

        assert!(result.is_err());
    }

    // -- branch_task --

    #[tokio::test]
    async fn branch_task_creates_and_returns_spawn() {
        let mcp = harness();
        let result = mcp
            .branch_task(Parameters(BranchTaskInput {
                project_id: ALPHA.into(),
                name: "fix-auth".into(),
                title: "Fix authentication".into(),
                context_brief: "Auth is broken".into(),
                parent_id: None,
            }))
            .await
            .unwrap();

        let text = text_of(&result);
        assert!(!is_error(&result));
        assert!(text.contains("Task #"));
        assert!(text.contains("Spawn:"));
    }

    #[tokio::test]
    async fn branch_task_unknown_project() {
        let mcp = harness();
        let result = mcp
            .branch_task(Parameters(BranchTaskInput {
                project_id: "nonexistent".into(),
                name: "whatever".into(),
                title: "nope".into(),
                context_brief: "nope".into(),
                parent_id: None,
            }))
            .await
            .unwrap();

        assert!(is_error(&result));
        assert!(text_of(&result).contains("project not found"));
    }

    #[tokio::test]
    async fn branch_task_invalid_name() {
        let mcp = harness();
        let result = mcp
            .branch_task(Parameters(BranchTaskInput {
                project_id: ALPHA.into(),
                name: "INVALID NAME!!".into(),
                title: "whatever".into(),
                context_brief: "whatever".into(),
                parent_id: None,
            }))
            .await;

        assert!(result.is_err());
    }

    // -- transition_task --

    #[tokio::test]
    async fn transition_task_valid() {
        let mcp = harness();

        mcp.branch_task(Parameters(BranchTaskInput {
            project_id: ALPHA.into(),
            name: "my-task".into(),
            title: "My task".into(),
            context_brief: "brief".into(),
            parent_id: None,
        }))
        .await
        .unwrap();

        let result = mcp
            .transition_task(Parameters(TransitionTaskInput {
                task_id: 1,
                to: "executing".into(),
            }))
            .await
            .unwrap();

        assert!(!is_error(&result));
        assert!(text_of(&result).contains("executing"));
    }

    #[tokio::test]
    async fn transition_task_invalid_status_string() {
        let mcp = harness();

        mcp.branch_task(Parameters(BranchTaskInput {
            project_id: ALPHA.into(),
            name: "my-task".into(),
            title: "My task".into(),
            context_brief: "brief".into(),
            parent_id: None,
        }))
        .await
        .unwrap();

        let result = mcp
            .transition_task(Parameters(TransitionTaskInput {
                task_id: 1,
                to: "nonsense".into(),
            }))
            .await;

        assert!(result.is_err());
    }

    #[tokio::test]
    async fn transition_task_not_found() {
        let mcp = harness();
        let result = mcp
            .transition_task(Parameters(TransitionTaskInput {
                task_id: 999,
                to: "executing".into(),
            }))
            .await
            .unwrap();

        assert!(is_error(&result));
        assert!(text_of(&result).contains("not found"));
    }

    // -- complete_task --

    #[tokio::test]
    async fn complete_task_from_executing() {
        let mcp = harness();

        mcp.branch_task(Parameters(BranchTaskInput {
            project_id: ALPHA.into(),
            name: "completable".into(),
            title: "Completable".into(),
            context_brief: "brief".into(),
            parent_id: None,
        }))
        .await
        .unwrap();

        mcp.transition_task(Parameters(TransitionTaskInput {
            task_id: 1,
            to: "executing".into(),
        }))
        .await
        .unwrap();

        let result = mcp
            .complete_task(Parameters(CompleteTaskInput {
                task_id: 1,
                summary: "shipped it".into(),
            }))
            .await
            .unwrap();

        let text = text_of(&result);
        assert!(!is_error(&result));
        assert!(text.contains("completed"));
        assert!(text.contains("shipped it"));
    }

    #[tokio::test]
    async fn complete_task_from_wrong_state() {
        let mcp = harness();

        mcp.branch_task(Parameters(BranchTaskInput {
            project_id: ALPHA.into(),
            name: "not-ready".into(),
            title: "Not ready".into(),
            context_brief: "brief".into(),
            parent_id: None,
        }))
        .await
        .unwrap();

        let result = mcp
            .complete_task(Parameters(CompleteTaskInput {
                task_id: 1,
                summary: "nope".into(),
            }))
            .await
            .unwrap();

        assert!(is_error(&result));
    }

    // -- search_insights --

    #[tokio::test]
    async fn search_insights_empty() {
        let mcp = harness();
        let result = mcp
            .search_insights(Parameters(SearchInsightsInput {
                query: "anything".into(),
            }))
            .await
            .unwrap();

        assert!(!is_error(&result));
        assert!(text_of(&result).contains("No insights found"));
    }

    // -- store_insight --

    #[tokio::test]
    async fn store_insight_returns_created() {
        let mcp = harness();
        let result = mcp
            .store_insight(Parameters(StoreInsightInput {
                content: "gRPC reconnects need backoff".into(),
                links: vec![LinkInput {
                    kind: "project".into(),
                    target: ALPHA.into(),
                }],
            }))
            .await
            .unwrap();

        assert!(!is_error(&result));
        assert!(text_of(&result).contains("gRPC reconnects need backoff"));
    }

    #[tokio::test]
    async fn store_insight_invalid_link_kind() {
        let mcp = harness();
        let result = mcp
            .store_insight(Parameters(StoreInsightInput {
                content: "whatever".into(),
                links: vec![LinkInput {
                    kind: "bogus".into(),
                    target: "x".into(),
                }],
            }))
            .await;

        assert!(result.is_err());
    }
}
