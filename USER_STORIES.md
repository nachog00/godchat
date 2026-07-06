# godchat — User Stories

## 1. "What's going on?" (per-project and global)

I haven't touched project zaino in 2 weeks. I open a session and ask
"what's the state of zaino?" I get:

- Active threads — what I was working on, what's in-progress, what's blocked
- Open questions — things I noted but didn't resolve
- Recent activity — last commits, last session dates
- Stale threads — things that have been sitting untouched

At the global level: same thing but spanning all projects. Which are hot,
which are stale, where did I leave off.

A web dashboard lets me see this visually — projects, threads, sub-threads,
status indicators. One glance.

This must work passively — no special EOD script. Data comes from normal
MCP usage during work.

## 2. Task branching

Mid-conversation, claude recognizes work that deserves its own session.
It asks: "This looks like a task. Want to branch it out?"

If yes:
1. Registers the task via MCP (child of current task if applicable)
2. Generates a context brief capturing relevant decisions and scope
3. Gives me a spawn command (or offers to open it in a new pane)

The new session starts with context already loaded — project background,
parent task decisions, task scope, relevant insights.

On completion, the result summary is stored and available to the parent
task/session.

## 3. Refs over content

During work, MCP calls store lightweight references — not full context
dumps. A session name, a one-liner note, pointers to relevant insights.

A future agent reads the ref and decides whether to dig deeper. If it
needs more, it follows the ref: loads the insight, reads the conversation,
queries the knowledge base. But the default is: the signpost is enough.

Minimal MCP chatter. 0-3 calls per session, only at lifecycle transitions.

## 4. Insights with links

While working on zaino, I discover that gRPC keepalive defaults are wrong
for mobile clients. This is useful beyond zaino.

I (or claude) store this as an insight, linked to zaino but also relevant
to gRPC in general. Later, when starting a new gRPC project, this surfaces
automatically.

Insights link to projects, tasks, and each other. Those links form a graph.
The graph implicitly reveals project relationships — "zaino and project-X
both touch gRPC streaming" — without explicit declarations. Claude can
traverse links to pull richer context when projects overlap.

## Design principles

- **Refs over content**: store signposts, follow on-demand
- **Ambient awareness**: every session knows godchat exists, only interacts
  at lifecycle transitions
- **Context as first-class artifact**: branching generates a self-contained brief
- **Passive data collection**: data flows from normal work, no special rituals
- **Abstractions early**: don't lock into specific integrations (zellij, tmux, etc).
  Develop core state/logic first. Integrations are addons, possibly feature-gated.
