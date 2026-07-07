use anyhow::{Context, Result};
use clap::Parser;

use godchat_cli::{Cli, Command, Ctx};
use godchat_core::mocks::{EchoSpawner, StubInsightStore};
use godchat_domain::services::{ProjectService, TaskService};
use godchat_installer::Paths;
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
    }
}

fn with_ctx(f: impl FnOnce(&Ctx) -> Result<()>) -> Result<()> {
    let paths = Paths::resolve().context("failed to resolve godchat paths")?;
    let conn = godchat_persistence::open(&paths.db_file())
        .context("failed to open database")?;

    let projects = SqliteProjectRepo::new(&conn);
    let tasks = SqliteTaskRepo::new(&conn);
    let insights = StubInsightStore::new();
    let spawner = EchoSpawner::new();

    let project_svc = ProjectService::new(&projects, &tasks);
    let task_svc = TaskService::new(&projects, &tasks, &insights, &spawner);

    let ctx = Ctx {
        projects: &project_svc,
        tasks: &task_svc,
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
