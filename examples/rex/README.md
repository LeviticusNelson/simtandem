# simtandem in Rex with rexweb

Goal: the SimAgentation browser UI visible in a Rex tab, with the coding agent
in another pane, and simtandem in between.

Rex is a terminal multiplexer. It has no native web pane, so the browser UI
comes from [rexweb](https://github.com/acoyfellow/rexweb), which lays a WebKit
window over a placeholder terminal pane. rexweb needs macOS 14 or newer, the
`rex` command, the Xcode command line tools and `jq`.

## layout

```
┌───────────────────────────────┬───────────────────────────────┐
│ pane 1: terminals             │ pane 2: rexweb browser pane   │
│  sim-agentation serve         │  SimAgentation UI             │
│  simtandem serve (logs)       │  localhost:38470              │
├───────────────────────────────┴───────────────────────────────┤
│ pane 3: coding agent (mcp client configured for simtandem)    │
└──────────────────────────────────────────────────────────────┘
```

The browser pane is its own pane. rexweb cannot draw on top of the pane that
runs the simtandem CLI, so give the UI a split or a tab of its own.

## steps

1. Start SimAgentation in pane 1:

   ```sh
   sim-agentation serve
   ```

2. Open the SimAgentation UI as a rexweb pane next to it:

   ```sh
   rexweb open --tab localhost:38470
   ```

   Use `-b` with rexweb to split beside an existing pane instead of a new tab.

3. Start simtandem. MCP clients usually launch it themselves over stdio (see
   the README), so this is only for running it by hand to watch its logs and
   feed server:

   ```sh
   SIMTANDEM_UDID=<booted-simulator-udid> simtandem serve
   ```

4. Start the coding agent in another pane and point it at `simtandem serve`.

## quirks

- Rex's title bar dims while you click inside the web page.
- Agent-driven clicks in the web pane only work while the pane is on screen.
- If the Rex server restarts, web panes come back as plain shells.
- H.265 playback of the simulator stream in WebKit is untested; upstream falls
  back to JPEG.
