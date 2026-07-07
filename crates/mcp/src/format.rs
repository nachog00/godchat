use godchat_core::types::*;

pub fn format_overview(overview: &ProjectOverview) -> String {
    let p = &overview.project;
    let mut out = format!(
        "# {} ({})\nTier: {} | Status: {}\nTasks: {} total, {} completed\n",
        p.name, p.id, p.tier, p.status, overview.total_count, overview.completed_count
    );

    if !overview.active_tasks.is_empty() {
        out.push_str("\n## Active\n");
        for t in &overview.active_tasks {
            out.push_str(&format_task_line(t));
        }
    }

    if !overview.blocked_tasks.is_empty() {
        out.push_str("\n## Blocked / Stale\n");
        for t in &overview.blocked_tasks {
            out.push_str(&format_task_line(t));
        }
    }

    out
}

pub fn format_task_summary(t: &TaskSummary) -> String {
    let mut out = format!(
        "Task #{} — {} ({})\nProject: {} | Status: {}\n",
        t.id, t.title, t.name, t.project_id, t.status
    );
    if let Some(ref parent) = t.parent_id {
        out.push_str(&format!("Parent: #{parent}\n"));
    }
    if let Some(ref brief) = t.context_brief {
        out.push_str(&format!("Brief: {brief}\n"));
    }
    if let Some(ref summary) = t.summary {
        out.push_str(&format!("Summary: {summary}\n"));
    }
    out
}

pub fn format_branch_result(r: &BranchResult) -> String {
    format!(
        "Task #{} created.\nSession: {}\nSpawn: {}",
        r.task_id, r.claude_session, r.spawn_command
    )
}

pub fn format_insight(i: &Insight) -> String {
    let links: Vec<String> = i
        .links
        .iter()
        .map(|l| format!("{:?}:{}", l.target_kind, l.target_id))
        .collect();
    format!("Insight #{}: {}\nLinks: {}", i.id, i.content, links.join(", "))
}

fn format_task_line(t: &TaskSummary) -> String {
    format!("- #{} {} [{}] — {}\n", t.id, t.name, t.status, t.title)
}
