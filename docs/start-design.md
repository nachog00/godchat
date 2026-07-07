# `godchat start` — design doc

## User stories

### 1. Agent hands off work
After `branch_task`, the MCP response includes a spawn command (`godchat start project/task-name`).
The agent or user runs it. A new zellij pane opens with claude pre-loaded with the task's context brief — project info, task details, parent chain, relevant insights.

### 2. Deferred start
`godchat start --dry-run project/task-name` prints the command that *would* launch the session, so the user can run it later, paste it elsewhere, or script around it.

### 3. Non-zellij fallback
If not inside a zellij session, `start` execs claude directly in the current shell.

---

## CLI interface

```
godchat start <project>/<task-name> [--dry-run]
```

- `task-ref` is `project-id/task-name` (split on first `/`).
- `--dry-run` prints the spawn command instead of executing it.

## Behavior

1. Parse task-ref → (ProjectId, TaskName)
2. Look up task by project + name (new `get_by_name` on TaskRepo)
3. Build `ContextBrief` (project, parent chain, insights)
4. Format brief as an initial prompt for claude
5. Decide spawn mode:
   - `--dry-run` → print the command
   - `ZELLIJ` env var set → `zellij action new-pane -n "<name>" -- claude "<prompt>"`
   - otherwise → exec `claude "<prompt>"` in current shell

## Changes required

### Ports
- `TaskRepo::get_by_name(project_id, name) -> Option<TaskSummary>`
- `TaskManager::context(project_id, name) -> Result<ContextBrief, TaskError>`

### Domain
- `TaskService::context` — reuses parent-chain + insights logic extracted from `branch`

### Persistence
- `SqliteTaskRepo::get_by_name` — `SELECT ... WHERE project_id = ? AND name = ?`
- `InMemoryTaskRepo::get_by_name` — filter in-memory vec

### CLI
- New `Start` variant in `Command` enum
- New `start.rs` command module
- Prompt formatter for ContextBrief → claude initial message

### Not doing (yet)
- Auto-transition to executing on start (claude session can do this via MCP)
- `--resume` with claude session id (need to understand claude CLI resume semantics first)
