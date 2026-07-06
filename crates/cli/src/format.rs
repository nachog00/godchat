use godchat_core::types::*;

pub fn print_overview(overview: &ProjectOverview) {
    let p = &overview.project;
    println!("{} ({}, {})", p.id, p.tier, p.status);

    if !overview.active_tasks.is_empty() {
        println!("  active:");
        for t in &overview.active_tasks {
            println!("    [{}] {} — {}", t.status, t.name, t.title);
        }
    }

    if !overview.blocked_tasks.is_empty() {
        println!("  blocked:");
        for t in &overview.blocked_tasks {
            println!("    [{}] {} — {}", t.status, t.name, t.title);
        }
    }

    println!(
        "  completed: {}/{}",
        overview.completed_count, overview.total_count,
    );
}

pub fn print_task(task: &TaskSummary) {
    println!("{} ({})", task.name, task.project_id);
    println!("  title:   {}", task.title);
    println!("  status:  {}", task.status);
    if let Some(ref session) = task.claude_session {
        println!("  session: {session}");
    }
    if let Some(ref brief) = task.context_brief {
        println!("  brief:   {brief}");
    }
    if let Some(ref summary) = task.summary {
        println!("  summary: {summary}");
    }
}
