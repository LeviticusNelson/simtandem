# simtandem

A thin real-time co-editing layer on top of [SimAgentation](https://github.com/lcandy2/sim-agentation)'s MCP tools, built for [Rex](https://github.com/acoyfellow/rexweb).

SimAgentation freezes a running iOS simulator in the browser, lets you click or
drag a box around elements, and hands the notes to a coding agent through an
MCP server. Today that is annotate, then the agent edits. simtandem wraps
SimAgentation (no fork) so annotations and agent state flow both ways while the
agent works, with the SimAgentation UI open in a Rex tab next to the agent.

**Status: scaffold, not functional yet.** The CLI, the MCP server and the feed
server start and answer, but every tool and client method returns
`not implemented yet`.

## install

From crates.io, once published:

```sh
cargo install simtandem
```

Prebuilt macOS binaries from [cargo-dist](https://opensource.axo.dev/cargo-dist/) releases are planned.

From source:

```sh
git clone https://github.com/LeviticusNelson/simtandem
cd simtandem
cargo build --release
```

Needs Rust 1.88 or newer (rmcp 3.13's minimum).

## usage

```sh
simtandem serve [--sim-url <url>] [--udid <udid>] [--feed-port <port>]
```

`serve` runs two things at once:

- an MCP server on stdio, which your coding agent launches and talks to
- a change-feed HTTP server on loopback: `GET /health` and `GET /changes` (SSE)

Logs go to stderr so they never mix with MCP JSON-RPC on stdout.

## config

| flag          | env var               | default                 | meaning                                          |
|---------------|-----------------------|-------------------------|--------------------------------------------------|
| `--sim-url`   | `SIMTANDEM_SIM_URL`   | `http://127.0.0.1:38470`| base URL of the running `sim-agentation serve`   |
| `--udid`      | `SIMTANDEM_UDID`      | unset                   | UDID of the booted simulator to attach to        |
| `--feed-port` | `SIMTANDEM_FEED_PORT` | `38471`                 | port for simtandem's change-feed server          |

Flags win over env vars.

## mcp client config

```json
{
  "mcpServers": {
    "simtandem": {
      "command": "simtandem",
      "args": ["serve"],
      "env": {
        "SIMTANDEM_SIM_URL": "http://127.0.0.1:38470",
        "SIMTANDEM_UDID": "<booted-simulator-udid>"
      }
    }
  }
}
```

## mcp tools

The first seven proxy SimAgentation's tools with the same names and
parameters. `sim_snapshot` is new.

| tool              | params                              | what it does                                                               |
|-------------------|-------------------------------------|----------------------------------------------------------------------------|
| `sim_get_pending` | none                                | list pending annotations, with element info and screenshot paths            |
| `sim_get_all`     | none                                | list every annotation, including acknowledged, resolved and dismissed ones  |
| `sim_watch`       | `timeout_seconds` (default 100, max 110) | long-poll until the user submits an annotation, then return pending ones |
| `sim_acknowledge` | `id`                                | mark an annotation as being worked on                                       |
| `sim_resolve`     | `id`, `summary`                     | mark an annotation as fixed, with a one-line summary                        |
| `sim_dismiss`     | `id`, `reason`                      | decline an annotation, with the reason                                      |
| `sim_reply`       | `id`, `message`                     | post a message on an annotation, e.g. a question for the user               |
| `sim_snapshot`    | none                                | fresh accessibility tree and still over the `/ws/<udid>` websocket          |

## rex

See [examples/rex/README.md](examples/rex/README.md) for running the
SimAgentation UI in a Rex tab with rexweb.

## architecture

See [docs/architecture.md](docs/architecture.md).

## license

Apache-2.0. See [LICENSE](LICENSE) and [NOTICE](NOTICE). SimAgentation is also
Apache-2.0; simtandem does not bundle its code.
