# godchat — Design

Derived from user stories in USER_STORIES.md.

## Query type taxonomy

All capabilities godchat needs fall into three query types. This taxonomy
drives architecture: each type has different backing requirements, different
intelligence profiles, and can be built incrementally.

### Type A: Structured

Deterministic lookups. SQL WHERE/JOIN. No intelligence needed.

Examples: list projects, filter tasks by status, detect staleness by
timestamp, read a task's completion summary, traverse parent chain.

Backing: relational DB (SQLite). Strict schemas, fast, predictable.

### Type B: Semantic

Meaning-based search. The query describes an intent, the store matches
by similarity, returns ranked results.

Examples: "find insights about keepalive timeouts", "what do I know about
auth token storage".

Backing: vector embeddings + similarity search. Existing tools cover this
well (basic-memory, ChromaDB, sqlite-vec).

### Type C: Associative pollination

The store does work on its own — at write-time or in the background —
to pre-compute associations across projects and insights. No one asks;
the store maintains a warm web of cross-references.

Examples: "project-X also touches gRPC — here's what was learned in zaino",
insight hot-cold ranking based on cross-project surfacing frequency.

Backing: link traversal + vector proximity + recency weighting. Partially
covered by basic-memory's knowledge graph. The proactive/hot-cold aspect
is custom.

## Capabilities by user story, classified

### Story 1: "What's going on?"

| Capability                        | Type |
|-----------------------------------|------|
| List projects                     | A    |
| List tasks under a project        | A    |
| Detect staleness                  | A    |
| Surface open threads              | A    |
| Expose state to any reader        | Architectural constraint |

### Story 2: Task branching

| Capability                        | Type |
|-----------------------------------|------|
| Create a task                     | A    |
| Store context brief               | A    |
| Generate spawn command            | A    |
| Complete task with summary        | A    |
| Read child summary from parent    | A    |
| Assemble full context document    | A+B+C (composition) |

Context assembly is the one capability that spans all three types:
project/task data (A), relevant insights (B), pre-computed cross-project
associations (C).

### Story 3: Refs over content

Not a query type. A storage constraint: all three types store lightweight
signposts, not content blobs. Consumers follow refs on-demand.

### Story 4: Insights with links

| Capability                        | Type |
|-----------------------------------|------|
| Store insight with links          | A (write) + C (triggers association) |
| Search insights by meaning        | B    |
| Traverse explicit links           | A    |
| Infer cross-project relationships | C    |

## Build order

Type A is the foundation. Stories 1 and 2 are almost entirely Type A.
A functional godchat can ship with only Type A.

Type B adds semantic insight search. Needed for story 4 and the insight
part of context assembly. Can start as a stub (keyword match) and evolve
to vector search. Existing tools (basic-memory) cover this well.

Type C adds proactive cross-pollination. Depends on Type B existing first.
Makes context assembly and story 4 feel alive. Comes last.

```
Type A (structured)     <- build first, everything depends on it
    |
Type B (semantic)       <- add when insight volume justifies it
    |
Type C (pollination)    <- add when cross-project associations matter
```

Each layer is independently useful. A alone is a functional project
manager. A+B is a project manager with a knowledge base. A+B+C is the
full vision.

## Backing tool strategy

No single existing tool covers A+B+C coherently.

- Type A: simple enough to own (thin SQLite + MCP wrapper). saga-mcp is
  an option but may be more structure than needed.
- Type B: basic-memory is a strong fit (semantic search, knowledge graph,
  markdown-backed, local-first). Stub it initially, plug in when ready.
- Type C: nothing does this out of the box. basic-memory's knowledge graph
  provides the link structure; the proactive association/hot-cold logic
  is custom work on top.

A and B stay separate because they want different things: A wants strict
schemas and deterministic queries (relational). B wants flexible content
and meaning-based retrieval (graph + vectors). They meet at context
assembly, where A's structured data gets enriched with B's semantic
results and C's pre-computed associations.
