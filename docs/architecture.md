# architecture

simtandem is a thin real-time co-editing layer on top of
[SimAgentation](https://github.com/lcandy2/sim-agentation) (Apache-2.0). It lets
a person annotate a running iOS simulator in the SimAgentation browser UI while
a coding agent works, with annotations and agent state flowing both ways.

## wrap, don't fork

simtandem talks to an unmodified `sim-agentation serve` over its public HTTP
API and its `/ws/<udid>` websocket. It does not vendor or patch SimAgentation.
Upgrading upstream is a version bump, not a merge.

```
  SimAgentation browser UI                 coding agent (Claude Code, Codex, Cursor)
  (rexweb pane in a Rex tab)                          │  MCP over stdio
          │  http + ws                                ▼
          ▼                                    ┌─────────────┐
  ┌──────────────────────┐   http /api/*       │             │
  │ sim-agentation serve │ ◄────────────────── │  simtandem  │
  │  127.0.0.1:38470     │ ◄────────────────── │             │
  └──────────────────────┘   ws /ws/<udid>     └──────┬──────┘
                                                      │  sse /changes (feed port 38471)
                                                      ▼
                                            live listeners (ui overlay, scripts)
```

## modules

| module            | job                                                                                  |
|-------------------|--------------------------------------------------------------------------------------|
| `src/main.rs`     | clap CLI, `serve` subcommand, starts the MCP and feed servers                         |
| `src/config.rs`   | sim URL, simulator UDID, feed port                                                   |
| `src/mcp.rs`      | rmcp stdio server: the 7 proxied SimAgentation tools plus `sim_snapshot`              |
| `src/upstream.rs` | reqwest client for `/api/annotations`, `/api/wait`, `/api/changes`                    |
| `src/bridge.rs`   | tokio-tungstenite client for `/ws/<udid>`: `describe_ui` snapshots, "now editing" markers |
| `src/feed.rs`     | axum server: `GET /health`, `GET /changes` (SSE) fan-out of upstream `/api/changes`   |

## live updates: push vs loop

- SimAgentation streams the simulator to the browser at about 60 fps over
  `/ws/<udid>`. Its MCP tools, though, are point-in-time: six are snapshots and
  `sim_watch` is a long-poll (max 110 s).
- The one push path upstream has is a Claude Code channel behind a dev flag, so
  only Claude Code gets notified without asking.
- For Codex, Cursor and other MCP clients, the agent loops on `sim_watch`.
- simtandem adds two things on the agent-to-UI side: `sim_snapshot`, which asks
  the simulator websocket for a fresh accessibility tree and still, and the
  `/changes` feed server, which re-emits upstream `/api/changes` as SSE so
  listeners don't have to poll. Agent "now editing" markers go back over the
  websocket so the user sees what the agent is working on.

## origin checks

SimAgentation allows requests that send no `Origin` header (non-browser
clients such as its own MCP server) and rejects foreign browser origins. The
upstream client in simtandem never sets `Origin`.

## status

Scaffold. Every tool and client method returns "not implemented yet".
