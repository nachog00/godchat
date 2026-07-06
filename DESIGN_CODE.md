# godchat — Code Architecture

Hexagonal / ports-and-adapters layout. Driving adapters (inbound) and
driven adapters (outbound) are peers — neither wraps the other. Both
meet at the domain through core-defined port traits.

## Crate layout

```
godchat/
├── Cargo.toml                    (workspace)
├── crates/
│   ├── core/                     godchat-core
│   ├── domain/                   godchat-domain
│   ├── persistence/              godchat-persistence
│   ├── knowledge/                godchat-knowledge
│   ├── cli/                      godchat-cli
│   ├── mcp/                      godchat-mcp
│   └── gc/                       gc (binary)
```

## Crate responsibilities

### godchat-core (crates/core)

Types and port traits. No logic, no IO, no heavy deps.

Types: Project, Task, Insight, ContextBrief, TaskStatus, Tier, etc.

Port traits (driven):
- ProjectRepo — CRUD projects, list, filter
- TaskRepo — CRUD tasks, lifecycle transitions, tree traversal
- InsightStore — store/search/link insights
- Spawner — produce session start commands
- Installer — manage Claude integration surface

### godchat-domain (crates/domain)

Application logic. Services are generic over port traits.

- ProjectService — project CRUD, status reports, staleness
- TaskService — create, transition, complete, validate rules
- ContextService — assemble briefs from repos + insights
- SetupService — install/uninstall orchestration

Depends on: core.

### godchat-persistence (crates/persistence)

Driven adapter: implements ProjectRepo and TaskRepo.
SQLite is an internal detail — not visible in the public API.

Depends on: core.

### godchat-knowledge (crates/knowledge)

Driven adapter: implements InsightStore.
Starts as a stub (keyword match / no-op).
Future: semantic search via sqlite-vec, basic-memory bridge, etc.

Depends on: core.

### godchat-cli (crates/cli)

Driving adapter: human interface via clap.
Translates CLI commands into domain service calls.
Formats output for terminal (tables, trees, colors).

Depends on: domain, core.

### godchat-mcp (crates/mcp)

Driving adapter: LLM interface via rmcp.
Translates MCP tool calls into domain service calls.
Returns structured data (JSON).

Depends on: domain, core.

### gc (crates/gc)

Binary. The composition root.
Picks concrete driven adapter implementations, injects them into
domain services, exposes driving adapters over those services.

This is the only crate that knows about all implementations.

Depends on: all crates.

## Dependency inversion

```
                godchat-core             (depends on nothing)
                 ▲       ▲
                 │       │
        godchat-domain   │               (depends on core only)
          ▲    ▲         │
          │    │         │
godchat-cli  godchat-mcp │               (driving, depend on domain)
                         │
            godchat-persistence          (driven, depend on core only)
            godchat-knowledge            (driven, depend on core only)

                  gc                     (composition root, all)
```

Driven adapters never see domain. Domain never sees adapters.
Only gc knows what's concrete.

## Design principles applied

- Driving adapters (CLI, MCP) are separate use cases over the same
  domain logic — neither wraps the other
- Driven adapter crate names reflect the port role, not the
  technology (persistence, not sqlite)
- Core compiles instantly — no proc macros, no IO crates
- Swap any adapter without touching domain or the other adapters
- Test domain with in-memory fakes implementing core traits
