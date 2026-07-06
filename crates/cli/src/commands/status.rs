use clap;

use crate::context::Ctx;
use crate::format;

#[derive(clap::Args)]
pub struct Args;

pub fn run(_args: &Args, ctx: &Ctx) {
    let report = ctx.projects.status_report();

    if report.overviews.is_empty() {
        println!("no active projects");
        return;
    }

    for (i, overview) in report.overviews.iter().enumerate() {
        if i > 0 {
            println!();
        }
        format::print_overview(overview);
    }
}
