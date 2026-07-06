# godchat — Install & Integration Surface

How godchat integrates with the host system and Claude Code.

## Binary

Single Rust binary (`gc`) installed natively (cargo install or release binary).
Embeds SQLite (rusqlite), MCP server (rmcp), and CLI (clap).

```
gc serve     → MCP server (stdio)
gc status    → query state directly
gc spawn     → open a task session
gc setup     → install integration points
gc uninstall → remove integration points
```

Nix flake planned for reproducible builds, not an MVP concern.

## File layout

Godchat owns its files in standard locations:

| Purpose | Path | Contents |
|---------|------|----------|
| Config | `~/.config/godchat/` | settings, project defs, claude directives, skills |
| State | `~/.local/share/godchat/` | SQLite db, knowledge data |
| Cache | `~/.cache/godchat/` | embedding cache, hot-cold sets |

## Claude integration

Godchat's config dir is the source of truth. Claude sees it through
lightweight, additive pointers — no copying, no clobbering.

### Directives

Claude CLAUDE.md supports `@import` syntax for including external files.
Godchat ships its directives at `~/.config/godchat/claude-directives.md`.

`gc setup` appends one line to `~/.claude/CLAUDE.md`:
```
@~/.config/godchat/claude-directives.md
```

`gc uninstall` removes that one line. No backup/restore needed.

### Skills

Godchat ships skills in `~/.config/godchat/skills/`.

`gc setup` creates a symlink:
```
~/.claude/skills/godchat → ~/.config/godchat/skills/
```

### MCP server

`gc setup` adds an entry to `~/.claude/.mcp.json`:
```json
{
  "mcpServers": {
    "godchat": {
      "command": "gc",
      "args": ["serve"]
    }
  }
}
```

`gc uninstall` removes the `"godchat"` key.

## Install / uninstall surface

`gc setup` does exactly three things:
1. Appends `@import` line to `~/.claude/CLAUDE.md`
2. Creates skills symlink
3. Adds MCP entry to `~/.claude/.mcp.json`

`gc uninstall` reverses exactly those three.

All additive — nothing is replaced or overwritten.
