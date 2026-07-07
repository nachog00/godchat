use std::sync::Arc;

use anyhow::{Context, Result};
use clap::Parser;

use godchat_cli::{Cli, Command, Ctx};
use godchat_core::mocks::{EchoSpawner, StubInsightStore};
use godchat_domain::services::{ProjectService, TaskService};
use godchat_installer::Paths;
use godchat_mcp::GodchatMcp;
use rmcp::ServiceExt;
use godchat_persistence::{SqliteProjectRepo, SqliteTaskRepo};

fn main() -> Result<()> {
    let cli = Cli::parse();

    match &cli.command {
        Command::Setup => run_setup(),
        Command::Uninstall => run_uninstall(),
        Command::Status(args) => with_ctx(|ctx| {
            godchat_cli::commands::status::run(args, ctx);
            Ok(())
        }),
        Command::Project(cmd) => with_ctx(|ctx| Ok(godchat_cli::commands::project::run(cmd, ctx)?)),
        Command::Task(cmd) => with_ctx(|ctx| Ok(godchat_cli::commands::task::run(cmd, ctx)?)),
        Command::Start(args) => with_ctx(|ctx| Ok(godchat_cli::commands::start::run(args, ctx)?)),
        Command::Mcp => run_mcp(),
    }
}

fn with_ctx(f: impl FnOnce(&Ctx) -> Result<()>) -> Result<()> {
    let paths = Paths::resolve().context("failed to resolve godchat paths")?;
    let conn = godchat_persistence::open(&paths.db_file())
        .context("failed to open database")?;

    let projects: Arc<SqliteProjectRepo> = Arc::new(SqliteProjectRepo::new(conn.clone()));
    let tasks: Arc<SqliteTaskRepo> = Arc::new(SqliteTaskRepo::new(conn));
    let insights: Arc<StubInsightStore> = Arc::new(StubInsightStore::new());
    let spawner: Arc<EchoSpawner> = Arc::new(EchoSpawner::new());

    let project_svc = ProjectService::new(projects.clone(), tasks.clone());
    let task_svc = TaskService::new(projects, tasks, insights, spawner);

    let ctx = Ctx {
        projects: Arc::new(project_svc),
        tasks: Arc::new(task_svc),
    };

    f(&ctx)
}

fn run_setup() -> Result<()> {
    let report = godchat_installer::setup()?;
    for step in &report.steps {
        println!("{step}");
    }
    Ok(())
}

fn run_uninstall() -> Result<()> {
    let report = godchat_installer::uninstall()?;
    for step in &report.steps {
        println!("{step}");
    }
    Ok(())
}

fn run_mcp() -> Result<()> {
    let paths = Paths::resolve().context("failed to resolve godchat paths")?;
    let conn = godchat_persistence::open(&paths.db_file())
        .context("failed to open database")?;

    let projects: Arc<SqliteProjectRepo> = Arc::new(SqliteProjectRepo::new(conn.clone()));
    let tasks: Arc<SqliteTaskRepo> = Arc::new(SqliteTaskRepo::new(conn));
    let insights: Arc<StubInsightStore> = Arc::new(StubInsightStore::new());
    let spawner: Arc<EchoSpawner> = Arc::new(EchoSpawner::new());

    let project_svc = Arc::new(ProjectService::new(projects.clone(), tasks.clone()));
    let task_svc = Arc::new(TaskService::new(projects, tasks, insights.clone(), spawner));

    let handler = GodchatMcp::new(project_svc, task_svc, insights);

    tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .context("failed to create tokio runtime")?
        .block_on(async {
            let transport = rmcp::transport::io::stdio();
            let server = handler.serve(transport).await
                .context("failed to start MCP server")?;
            server.waiting().await
                .map_err(|e| anyhow::anyhow!("MCP server error: {e}"))?;
            Ok(())
        })
}
