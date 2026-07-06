use clap::Subcommand;

use godchat_core::types::*;

use crate::context::Ctx;
use crate::error::CliError;
use crate::format;

#[derive(Subcommand)]
pub enum Command {
    /// Branch a new task from a project
    Branch {
        /// Project identifier (slug)
        project_id: String,

        /// Task name (slug)
        name: String,

        /// Human-readable title
        #[arg(long)]
        title: String,

        /// Context brief for the new session
        #[arg(long)]
        brief: String,

        /// Parent task id for subtasks
        #[arg(long)]
        parent: Option<i64>,
    },

    /// Transition a task to a new status
    Transition {
        /// Task id
        id: i64,

        /// Target status
        status: TaskStatus,
    },

    /// Complete a task with a summary
    Complete {
        /// Task id
        id: i64,

        /// Completion summary
        #[arg(long)]
        summary: String,
    },

    /// Show task details
    Get {
        /// Task id
        id: i64,
    },
}

pub fn run(cmd: &Command, ctx: &Ctx) -> Result<(), CliError> {
    match cmd {
        Command::Branch {
            project_id,
            name,
            title,
            brief,
            parent,
        } => run_branch(project_id, name, title, brief, *parent, ctx),
        Command::Transition { id, status } => run_transition(*id, *status, ctx),
        Command::Complete { id, summary } => run_complete(*id, summary, ctx),
        Command::Get { id } => run_get(*id, ctx),
    }
}

fn run_branch(
    project_id: &str,
    name: &str,
    title: &str,
    brief: &str,
    parent: Option<i64>,
    ctx: &Ctx,
) -> Result<(), CliError> {
    let project_id = ProjectId::parse(project_id)
        .map_err(|_| CliError::InvalidInput(format!("invalid project id: {project_id}")))?;
    let task_name = TaskName::parse(name)
        .map_err(|_| CliError::InvalidInput(format!("invalid task name: {name}")))?;
    let parent_id = parent
        .map(|id| TaskId::parse(id)
            .map_err(|_| CliError::InvalidInput(format!("invalid task id: {id}"))))
        .transpose()?;

    let result = ctx.tasks.branch(
        &project_id,
        task_name,
        title.to_string(),
        brief.to_string(),
        parent_id,
    )?;

    println!("task {} created", result.task_id);
    println!("  session: {}", result.claude_session);
    println!("  spawn:   {}", result.spawn_command);
    Ok(())
}

fn run_transition(id: i64, status: TaskStatus, ctx: &Ctx) -> Result<(), CliError> {
    let task_id = TaskId::parse(id)
        .map_err(|_| CliError::InvalidInput(format!("invalid task id: {id}")))?;
    let updated = ctx.tasks.transition(&task_id, status)?;
    println!("{} → {}", updated.name, updated.status);
    Ok(())
}

fn run_complete(id: i64, summary: &str, ctx: &Ctx) -> Result<(), CliError> {
    let task_id = TaskId::parse(id)
        .map_err(|_| CliError::InvalidInput(format!("invalid task id: {id}")))?;
    let updated = ctx.tasks.complete(&task_id, summary)?;
    println!("{} completed", updated.name);
    Ok(())
}

fn run_get(id: i64, ctx: &Ctx) -> Result<(), CliError> {
    let task_id = TaskId::parse(id)
        .map_err(|_| CliError::InvalidInput(format!("invalid task id: {id}")))?;

    let task = ctx
        .tasks
        .get(&task_id)
        .ok_or_else(|| CliError::InvalidInput(format!("task {id} not found")))?;

    format::print_task(&task);
    Ok(())
}
