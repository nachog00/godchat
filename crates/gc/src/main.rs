use anyhow::Result;
use clap::Parser;

use godchat_cli::{Cli, Ctx};
use godchat_core::mocks::*;
use godchat_domain::services::{ProjectService, TaskService};

fn main() -> Result<()> {
    let cli = Cli::parse();

    let projects = InMemoryProjectRepo::new();
    let tasks = InMemoryTaskRepo::new();
    let insights = StubInsightStore::new();
    let spawner = EchoSpawner::new();

    let project_svc = ProjectService::new(&projects, &tasks);
    let task_svc = TaskService::new(&projects, &tasks, &insights, &spawner);

    let ctx = Ctx {
        projects: &project_svc,
        tasks: &task_svc,
    };

    godchat_cli::run(&cli, &ctx)?;
    Ok(())
}
