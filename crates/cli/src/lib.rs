mod app;
mod commands;
mod context;
mod format;

pub use app::Cli;
pub use context::Ctx;

use app::Command;

pub fn run(cli: &Cli, ctx: &Ctx) -> Result<(), Box<dyn std::error::Error>> {
    match &cli.command {
        Command::Status(args) => {
            commands::status::run(args, ctx);
            Ok(())
        }
        Command::Project(cmd) => Ok(commands::project::run(cmd, ctx)?),
        Command::Task(cmd) => Ok(commands::task::run(cmd, ctx)?),
    }
}
