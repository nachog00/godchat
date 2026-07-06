mod app;
mod commands;
mod context;
mod error;
mod format;

pub use app::Cli;
pub use context::Ctx;
pub use error::CliError;

use app::Command;

pub fn run(cli: &Cli, ctx: &Ctx) -> Result<(), CliError> {
    match &cli.command {
        Command::Status(args) => commands::status::run(args, ctx),
        Command::Project(cmd) => commands::project::run(cmd, ctx),
        Command::Task(cmd) => commands::task::run(cmd, ctx),
    }
}
