use clap::Subcommand;

use godchat_core::types::*;

use crate::context::Ctx;
use crate::format;

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error(transparent)]
    InvalidProjectId(#[from] InvalidProjectId),
    #[error("project not found")]
    NotFound,
}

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

pub fn run(cmd: &Command, ctx: &Ctx) -> Result<(), Error> {
    match cmd {
        Command::List => {
            run_list(ctx);
            Ok(())
        }
        Command::Overview { project_id } => run_overview(project_id, ctx),
        Command::Add {
            project_id,
            name,
            tier,
        } => run_add(project_id, name, *tier, ctx),
    }
}

fn run_list(ctx: &Ctx) {
    let projects = ctx.projects.list();

    if projects.is_empty() {
        println!("no projects");
        return;
    }

    for p in &projects {
        println!("{} — {} ({}, {})", p.id, p.name, p.tier, p.status);
    }
}

fn run_overview(id: &str, ctx: &Ctx) -> Result<(), Error> {
    let project_id = ProjectId::parse(id)?;

    let overview = ctx
        .projects
        .overview(&project_id)
        .ok_or(Error::NotFound)?;

    format::print_overview(&overview);
    Ok(())
}

fn run_add(id: &str, name: &str, tier: Tier, ctx: &Ctx) -> Result<(), Error> {
    let project_id = ProjectId::parse(id)?;

    ctx.projects.upsert(&Project {
        id: project_id,
        name: name.to_string(),
        tier,
        status: ProjectStatus::Active,
    });

    println!("project '{id}' saved");
    Ok(())
}
