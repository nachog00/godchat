# godchat MCP server -- design doc

## Decision: use rmcp

**Crate**: `rmcp` 2.x ([crates.io](https://crates.io/crates/rmcp), [github](https://github.com/modelcontextprotocol/rust-sdk))
**Status**: official Rust SDK under the `modelcontextprotocol` org. ~3600 stars, active development (last push July 2026). Originally by 4t145, adopted into the official org.

### Why rmcp

- Official SDK -- lowest risk of diverging from the MCP spec.
- Proc-macro tool definition (`#[tool_router]`, `#[tool]`) eliminates boilerplate.
- JSON schema generation via `schemars 1.0` -- tool inputs get typed automatically.
- State sharing is idiomatic Rust: your handler struct holds `Arc<dyn Trait>` fields, tools access them via `&self`.
- Stdio transport is a single feature flag away (`transport-io`).

### Limitations and risks

- **Tokio hard dependency**. The crate uses `tokio::spawn`, tokio channels, tokio I/O. No runtime-agnostic option. This is fine -- we have no reason to use a different async runtime.
- **API instability**. The crate went 0.x -> 1.x -> 2.x with breaking changes. Key structs are `#[non_exhaustive]`. Pin to `"2"` for patch updates but expect breakage on 3.0. Mitigation: our MCP adapter is thin, so migration cost is low.
- **schemars 1.0 (not 0.8)**. If any other dependency pulls in schemars 0.8, there will be conflicts. Currently no conflict in our tree.
- **Async everywhere**. Tool handlers are async. Our domain services are currently sync. We'll call sync code from async handlers, which is fine for SQLite (fast, no blocking I/O worth spawning). If we later add slow I/O, we'd need `spawn_blocking`.

### Alternatives considered

| Alternative | Why not |
|---|---|
| Hand-roll JSON-RPC over stdio | More control but significant boilerplate: protocol framing, schema generation, error mapping. Not worth it for 6 tools. |
| `mcp-server` crate (if any) | No mature alternative exists in the Rust ecosystem. rmcp is the only official one. |

### Tradeoffs accepted

1. **Tokio in the binary**. The `gc` binary is currently sync. Adding the MCP server means the MCP binary (or a subcommand) needs `#[tokio::main]`. We can keep `gc` sync and have a separate `gc-mcp` binary, or add a `serve` subcommand that enters the tokio runtime. Decision: **separate binary** (`gc-mcp`) to keep the CLI fast and dependency-light.
2. **schemars on MCP input types only**. Domain types don't need `JsonSchema`. We define small input structs in the MCP crate that deserialize tool arguments, then convert to domain calls. This is the adapter layer.
3. **Sync domain called from async handlers**. Acceptable for SQLite. If latency becomes an issue, wrap calls in `spawn_blocking`.

---

## MCP tool surface

The "user" is a claude agent with directives. It calls these tools during normal work sessions.

### Tools

#### `project_context`
**Story**: "Orient me" -- agent calls this at session start.
**Input**: `{ project_id: string }`
**Output**: project metadata + active tasks (with status) + stale tasks + recent completions.
**Maps to**: `ProjectManager::overview` (or a composite of `get` + task list).
**Design note**: single call returns everything needed to orient. No pagination -- project task lists are bounded by human attention.

#### `branch_task`
**Story**: "This needs its own thread."
**Input**: `{ project_id: string, name: string, title: string, context_brief: string, parent_id?: number }`
**Output**: `{ task_id, session_name, spawn_command }`
**Maps to**: `TaskManager::branch`

#### `transition_task`
**Story**: "Moving on" -- agent signals task state change.
**Input**: `{ task_id: number, to: string }`
**Output**: updated task summary.
**Maps to**: `TaskManager::transition`

#### `complete_task`
**Story**: "I'm done."
**Input**: `{ task_id: number, summary: string }`
**Output**: final task summary.
**Maps to**: `TaskManager::complete`

#### `search_insights`
**Story**: "What do I need to know about X?"
**Input**: `{ query: string }`
**Output**: ranked list of insights with links.
**Maps to**: `InsightStore::search`

#### `store_insight`
**Story**: "Here's something worth remembering."
**Input**: `{ content: string, links: [{ kind: string, target: string }] }`
**Output**: created insight with ID.
**Maps to**: `InsightStore::add`

---

## Architecture

```
stdio
  |
  v
rmcp transport (tokio)
  |
  v
GodchatMcp (handler struct)
  |-- projects: Arc<dyn ProjectManager>
  |-- tasks: Arc<dyn TaskManager>
  |-- insights: Arc<dyn InsightStore>    (stub for now)
  |
  v
#[tool] handlers -- thin adapters
  |-- deserialize MCP input structs
  |-- call driving port methods
  |-- format CallToolResult
```

The handler struct holds `Arc<dyn DrivingPort>` -- same types the CLI uses. The MCP crate depends on `godchat-core` (for port traits + types) and `godchat-domain` (for service impls). A new binary crate (`gc-mcp` or a `serve` subcommand) wires persistence + services + MCP handler + stdio transport.

### Cargo dependencies (mcp crate)

```toml
[dependencies]
godchat-core = { path = "../core" }
godchat-domain = { path = "../domain" }
rmcp = { version = "2", features = ["server", "transport-io", "macros"] }
schemars = "1"
serde = { version = "1", features = ["derive"] }
tokio = { version = "1", features = ["macros", "rt"] }
```

### MCP input types (adapter layer)

Small structs with `Deserialize + JsonSchema` that live in the MCP crate. Not domain types -- these are the MCP protocol boundary. They convert to domain calls inside the tool handler.

```rust
#[derive(Deserialize, JsonSchema)]
struct ProjectContextInput {
    project_id: String,
}

#[derive(Deserialize, JsonSchema)]
struct BranchTaskInput {
    project_id: String,
    name: String,
    title: String,
    context_brief: String,
    parent_id: Option<i64>,
}
```

### Error strategy

- Domain errors (e.g., `TaskError::TaskNotFound`) -> `CallToolResult::error(...)` (tool-level failure, not protocol error).
- Invalid input (bad project_id format) -> `CallToolResult::error(...)` with descriptive message.
- Infrastructure panic -> protocol-level error (rmcp handles this).

Tool-level errors are preferred because the agent can read the error message and react. Protocol errors are opaque.

---

## Decisions

1. **Subcommand, not separate binary.** `gc mcp serve` -- avoids a second install target. Tokio runtime only activates for that subcommand.
2. **`project_context` scope**: project-level only for now. Parent chain for tasks can be added later if needed.

## Open questions

1. **Insight store backend**: currently stubbed. When we implement it, basic-memory or sqlite-vec are the candidates. Not blocking MCP implementation.
