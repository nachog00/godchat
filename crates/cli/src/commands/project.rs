use clap::Subcommand;

use godchat_core::types::*;

use crate::context::Ctx;
use crate::error::CliError;
use crate::format;

#[derive(Subcommand)]
pub enum Command {
    /// List all projects
    List,

    /// Show project overview with task breakdown
    Overview {
        /// Project identifier (slug)
        project_id: String,
    },

    /// Add or update a project
    Add {
        /// Project identifier (slug)
        project_id: String,

        /// Display name
        #[arg(long)]
        name: String,

        /// Priority tier
        #[arg(long)]
        tier: Tier,
    },
}

pub fn run(cmd: &Command, ctx: &Ctx) -> Result<(), CliError> {
    match cmd {
        Command::List => run_list(ctx),
        Command::Overview { project_id } => run_overview(project_id, ctx),
        Command::Add {
            project_id,
            name,
            tier,
        } => run_add(project_id, name, *tier, ctx),
    }
}

fn run_list(ctx: &Ctx) -> Result<(), CliError> {
    let projects = ctx.projects.list();

    if projects.is_empty() {
        println!("no projects");
        return Ok(());
    }

    for p in &projects {
        println!("{} — {} ({}, {})", p.id, p.name, p.tier, p.status);
    }

    Ok(())
}

fn run_overview(id: &str, ctx: &Ctx) -> Result<(), CliError> {
    let project_id = ProjectId::parse(id)
        .map_err(|_| CliError::InvalidInput(format!("invalid project id: {id}")))?;

    let overview = ctx
        .projects
        .overview(&project_id)
        .ok_or_else(|| CliError::InvalidInput(format!("project '{id}' not found")))?;

    format::print_overview(&overview);
    Ok(())
}

fn run_add(id: &str, name: &str, tier: Tier, ctx: &Ctx) -> Result<(), CliError> {
    let project_id = ProjectId::parse(id)
        .map_err(|_| CliError::InvalidInput(format!("invalid project id: {id}")))?;

    ctx.projects.upsert(&Project {
        id: project_id,
        name: name.to_string(),
        tier,
        status: ProjectStatus::Active,
    });

    println!("project '{id}' saved");
    Ok(())
}
