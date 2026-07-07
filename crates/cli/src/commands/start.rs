use std::process::Command as Process;

use clap::Parser;

use godchat_core::types::*;

use crate::context::Ctx;

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("invalid task ref '{0}': expected format 'project/task-name'")]
    InvalidTaskRef(String),
    #[error(transparent)]
    InvalidProjectId(#[from] InvalidProjectId),
    #[error(transparent)]
    InvalidTaskName(#[from] InvalidTaskName),
    #[error(transparent)]
    Task(#[from] TaskError),
    #[error("failed to spawn process: {0}")]
    Spawn(#[from] std::io::Error),
}

#[derive(Parser)]
pub struct Args {
    /// Task reference as "project/task-name"
    pub task_ref: String,

    /// Print the spawn command instead of executing it
    #[arg(long)]
    pub dry_run: bool,
}

pub fn run(args: &Args, ctx: &Ctx) -> Result<(), Error> {
    let (project_id, task_name) = parse_task_ref(&args.task_ref)?;
    let brief = ctx.tasks.context(&project_id, &task_name)?;
    let prompt = format_prompt(&brief);
    let session_name = brief.task.claude_session.as_deref()
        .unwrap_or_else(|| brief.task.name.as_str());

    if args.dry_run {
        println!("{}", spawn_command(session_name, &prompt));
        return Ok(());
    }

    if std::env::var("ZELLIJ").is_ok() {
        spawn_zellij(&brief.task.name, session_name, &prompt)?;
    } else {
        spawn_direct(session_name, &prompt)?;
    }

    Ok(())
}

fn parse_task_ref(task_ref: &str) -> Result<(ProjectId, TaskName), Error> {
    let (project, name) = task_ref
        .split_once('/')
        .ok_or_else(|| Error::InvalidTaskRef(task_ref.to_string()))?;
    Ok((ProjectId::parse(project)?, TaskName::parse(name)?))
}

fn format_prompt(brief: &ContextBrief) -> String {
    let t = &brief.task;
    let p = &brief.project;

    let mut out = format!(
        "You are picking up task \"{}\" ({}) in project {} ({}).\n\
         Status: {} | Tier: {}\n",
        t.title, t.name, p.name, p.id, t.status, p.tier,
    );

    if let Some(ref context) = t.context_brief {
        out.push_str(&format!("\n## Brief\n{context}\n"));
    }

    if !brief.parent_chain.is_empty() {
        out.push_str("\n## Parent chain\n");
        for parent in &brief.parent_chain {
            out.push_str(&format!(
                "- #{} {} [{}] — {}\n",
                parent.id, parent.name, parent.status, parent.title,
            ));
        }
    }

    if !brief.relevant_insights.is_empty() {
        out.push_str("\n## Relevant insights\n");
        for insight in &brief.relevant_insights {
            out.push_str(&format!("- {}\n", insight.content));
        }
    }

    out.push_str("\nReview this context and continue working on the task.");
    out
}

fn spawn_command(session_name: &str, prompt: &str) -> String {
    let escaped = prompt.replace('\'', "'\\''");
    format!("claude -n '{session_name}' '{escaped}'")
}

fn spawn_zellij(task_name: &TaskName, session_name: &str, prompt: &str) -> Result<(), Error> {
    Process::new("zellij")
        .args(["action", "new-pane", "-n", task_name.as_str(), "--"])
        .args(["claude", "-n", session_name, prompt])
        .status()?;
    Ok(())
}

fn spawn_direct(session_name: &str, prompt: &str) -> Result<(), Error> {
    let status = Process::new("claude")
        .args(["-n", session_name, prompt])
        .status()?;

    if !status.success() {
        eprintln!("claude exited with {status}");
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_valid_task_ref() {
        let (pid, name) = parse_task_ref("alpha/fix-auth").unwrap();
        assert_eq!(pid, ProjectId::parse("alpha").unwrap());
        assert_eq!(name, TaskName::parse("fix-auth").unwrap());
    }

    #[test]
    fn parse_invalid_task_ref_no_slash() {
        let err = parse_task_ref("no-slash").unwrap_err();
        assert!(matches!(err, Error::InvalidTaskRef(_)));
    }

    #[test]
    fn parse_invalid_project_id() {
        let err = parse_task_ref("UPPER/fix-auth").unwrap_err();
        assert!(matches!(err, Error::InvalidProjectId(_)));
    }

    #[test]
    fn format_prompt_basic() {
        let brief = ContextBrief {
            task: TaskSummary {
                id: TaskId::parse(1).unwrap(),
                project_id: ProjectId::parse("alpha").unwrap(),
                parent_id: None,
                name: TaskName::parse("fix-auth").unwrap(),
                title: "Fix authentication".into(),
                status: TaskStatus::Executing,
                context_brief: Some("Auth tokens expire too quickly".into()),
                summary: None,
                claude_session: None,
                created_at: Utc::now(),
                updated_at: Utc::now(),
            },
            project: Project {
                id: ProjectId::parse("alpha").unwrap(),
                name: "Alpha".into(),
                tier: Tier::Critical,
                status: ProjectStatus::Active,
            },
            parent_chain: vec![],
            relevant_insights: vec![],
        };

        let prompt = format_prompt(&brief);
        assert!(prompt.contains("Fix authentication"));
        assert!(prompt.contains("alpha"));
        assert!(prompt.contains("Auth tokens expire too quickly"));
        assert!(prompt.contains("executing"));
    }

    #[test]
    fn format_prompt_with_parent_chain() {
        let brief = ContextBrief {
            task: TaskSummary {
                id: TaskId::parse(2).unwrap(),
                project_id: ProjectId::parse("alpha").unwrap(),
                parent_id: Some(TaskId::parse(1).unwrap()),
                name: TaskName::parse("subtask").unwrap(),
                title: "A subtask".into(),
                status: TaskStatus::Conceptualizing,
                context_brief: None,
                summary: None,
                claude_session: None,
                created_at: Utc::now(),
                updated_at: Utc::now(),
            },
            project: Project {
                id: ProjectId::parse("alpha").unwrap(),
                name: "Alpha".into(),
                tier: Tier::Active,
                status: ProjectStatus::Active,
            },
            parent_chain: vec![TaskSummary {
                id: TaskId::parse(1).unwrap(),
                project_id: ProjectId::parse("alpha").unwrap(),
                parent_id: None,
                name: TaskName::parse("parent-task").unwrap(),
                title: "The parent".into(),
                status: TaskStatus::Executing,
                context_brief: None,
                summary: None,
                claude_session: None,
                created_at: Utc::now(),
                updated_at: Utc::now(),
            }],
            relevant_insights: vec![],
        };

        let prompt = format_prompt(&brief);
        assert!(prompt.contains("## Parent chain"));
        assert!(prompt.contains("parent-task"));
    }
}
