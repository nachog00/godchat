use clap::{Parser, Subcommand};

use crate::commands::{project, start, status, task};

#[derive(Parser)]
#[command(name = "godchat", about = "godchat — personal project management hub")]
pub struct Cli {
    #[command(subcommand)]
    pub command: Command,
}

#[derive(Subcommand)]
pub enum Command {
    /// Set up godchat integration (directives, skills, MCP)
    Setup,

    /// Remove godchat integration points
    Uninstall,

    /// Show status report across all active projects
    Status(status::Args),

    /// Manage projects
    #[command(subcommand)]
    Project(project::Command),

    /// Manage tasks
    #[command(subcommand)]
    Task(task::Command),

    /// Launch a claude session for a task
    Start(start::Args),

    /// Start the MCP server (stdio transport)
    Mcp,
}
