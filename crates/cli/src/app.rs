use clap::{Parser, Subcommand};

use crate::commands::{project, status, task};

#[derive(Parser)]
#[command(name = "gc", about = "godchat — personal project management hub")]
pub struct Cli {
    #[command(subcommand)]
    pub command: Command,
}

#[derive(Subcommand)]
pub enum Command {
    /// Show status report across all active projects
    Status(status::Args),

    /// Manage projects
    #[command(subcommand)]
    Project(project::Command),

    /// Manage tasks
    #[command(subcommand)]
    Task(task::Command),
}
