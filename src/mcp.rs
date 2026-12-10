//! MCP stdio server.
//!
//! Exposes SimAgentation's seven annotation tools under the same names and
//! parameters, proxied through [`UpstreamClient`], plus a new `sim_snapshot`
//! tool that pulls a fresh accessibility tree and still over the simulator
//! websocket ([`Bridge`]).
//!
//! | tool              | params                          | upstream                                  |
//! |-------------------|---------------------------------|-------------------------------------------|
//! | `sim_get_pending` | none                            | `GET /api/annotations?status=pending`     |
//! | `sim_get_all`     | none                            | `GET /api/annotations`                    |
//! | `sim_watch`       | `timeout_seconds` (max 110)     | `GET /api/wait?timeout=`                  |
//! | `sim_acknowledge` | `id`                            | `PATCH /api/annotations/<id>`             |
//! | `sim_resolve`     | `id`, `summary`                 | `PATCH /api/annotations/<id>`             |
//! | `sim_dismiss`     | `id`, `reason`                  | `PATCH /api/annotations/<id>`             |
//! | `sim_reply`       | `id`, `message`                 | `PATCH /api/annotations/<id>`             |
//! | `sim_snapshot`    | none                            | websocket `/ws/<udid>`, `describe_ui`     |
//!
//! Scaffold: every tool returns `is_error: true` with "not implemented yet".

use std::sync::Arc;

use rmcp::{
    ErrorData as McpError, ServerHandler, ServiceExt,
    handler::server::{router::tool::ToolRouter, wrapper::Parameters},
    model::{CallToolResult, ContentBlock, Implementation, ServerCapabilities, ServerConfig},
    tool, tool_handler, tool_router,
    transport::stdio,
};
use schemars::JsonSchema;
use serde::Deserialize;

use crate::bridge::Bridge;
use crate::config::Config;
use crate::upstream::UpstreamClient;

/// Largest `timeout_seconds` SimAgentation accepts for `sim_watch`.
pub const SIM_WATCH_MAX_TIMEOUT_SECONDS: f64 = 110.0;

#[derive(Debug, Clone, Default, Deserialize, JsonSchema)]
pub struct WatchParams {
    /// Max wait in seconds, default 100, max 110.
    #[serde(default)]
    pub timeout_seconds: Option<f64>,
}

#[derive(Debug, Clone, Deserialize, JsonSchema)]
pub struct IdParams {
    /// Annotation id (prefix is fine).
    pub id: String,
}

#[derive(Debug, Clone, Deserialize, JsonSchema)]
pub struct ResolveParams {
    /// Annotation id (prefix is fine).
    pub id: String,
    /// One-line summary of the change.
    pub summary: String,
}

#[derive(Debug, Clone, Deserialize, JsonSchema)]
pub struct DismissParams {
    /// Annotation id (prefix is fine).
    pub id: String,
    /// Why the annotation was declined.
    pub reason: String,
}

#[derive(Debug, Clone, Deserialize, JsonSchema)]
pub struct ReplyParams {
    /// Annotation id (prefix is fine).
    pub id: String,
    /// Message to post on the annotation, e.g. a question for the user.
    pub message: String,
}

/// The simtandem MCP server.
#[derive(Clone)]
pub struct SimtandemServer {
    config: Arc<Config>,
    upstream: Arc<UpstreamClient>,
    tool_router: ToolRouter<Self>,
}

impl SimtandemServer {
    pub fn new(config: Arc<Config>, upstream: Arc<UpstreamClient>) -> Self {
        Self {
            config,
            upstream,
            tool_router: Self::tool_router(),
        }
    }

    fn not_implemented(tool: &str) -> CallToolResult {
        CallToolResult::error(vec![ContentBlock::text(format!(
            "{tool}: not implemented yet (simtandem scaffold)"
        ))])
    }

    /// Bridge to the configured simulator, if a UDID was given.
    fn bridge(&self) -> Option<Bridge> {
        let udid = self.config.udid.as_deref()?;
        let ws_url = self.config.ws_url(udid).ok()?;
        Some(Bridge::new(ws_url, udid))
    }
}

#[tool_router(router = tool_router)]
impl SimtandemServer {
    /// List pending UI annotations the user drew on the iOS simulator, with element info and screenshot paths.
    #[tool(name = "sim_get_pending")]
    pub async fn sim_get_pending(&self) -> Result<CallToolResult, McpError> {
        let _ = &self.upstream;
        Ok(Self::not_implemented("sim_get_pending"))
    }

    /// List every annotation, including acknowledged, resolved and dismissed ones.
    #[tool(name = "sim_get_all")]
    pub async fn sim_get_all(&self) -> Result<CallToolResult, McpError> {
        Ok(Self::not_implemented("sim_get_all"))
    }

    /// Wait until the user submits at least one annotation, then return the pending list. Use in a loop for hands-free mode.
    #[tool(name = "sim_watch")]
    pub async fn sim_watch(
        &self,
        Parameters(_params): Parameters<WatchParams>,
    ) -> Result<CallToolResult, McpError> {
        Ok(Self::not_implemented("sim_watch"))
    }

    /// Mark an annotation as being worked on. The user sees this in the browser.
    #[tool(name = "sim_acknowledge")]
    pub async fn sim_acknowledge(
        &self,
        Parameters(_params): Parameters<IdParams>,
    ) -> Result<CallToolResult, McpError> {
        Ok(Self::not_implemented("sim_acknowledge"))
    }

    /// Mark an annotation as fixed, with a one-line summary of the change.
    #[tool(name = "sim_resolve")]
    pub async fn sim_resolve(
        &self,
        Parameters(_params): Parameters<ResolveParams>,
    ) -> Result<CallToolResult, McpError> {
        Ok(Self::not_implemented("sim_resolve"))
    }

    /// Decline an annotation, with the reason.
    #[tool(name = "sim_dismiss")]
    pub async fn sim_dismiss(
        &self,
        Parameters(_params): Parameters<DismissParams>,
    ) -> Result<CallToolResult, McpError> {
        Ok(Self::not_implemented("sim_dismiss"))
    }

    /// Post a message on an annotation, e.g. a question for the user.
    #[tool(name = "sim_reply")]
    pub async fn sim_reply(
        &self,
        Parameters(_params): Parameters<ReplyParams>,
    ) -> Result<CallToolResult, McpError> {
        Ok(Self::not_implemented("sim_reply"))
    }

    /// Take a fresh snapshot of the simulator: accessibility tree plus a still, over the live websocket.
    #[tool(name = "sim_snapshot")]
    pub async fn sim_snapshot(&self) -> Result<CallToolResult, McpError> {
        let _ = self.bridge();
        Ok(Self::not_implemented("sim_snapshot"))
    }
}

#[tool_handler(router = self.tool_router)]
impl ServerHandler for SimtandemServer {
    fn get_info(&self) -> ServerConfig {
        ServerConfig::new(ServerCapabilities::builder().enable_tools().build())
            .with_server_info(Implementation::new("simtandem", env!("CARGO_PKG_VERSION")))
            .with_instructions(
                "simtandem wraps SimAgentation's annotation tools (sim_get_pending, sim_get_all, \
             sim_watch, sim_acknowledge, sim_resolve, sim_dismiss, sim_reply) and adds \
             sim_snapshot for a fresh accessibility tree and still. Scaffold: tools are not \
             implemented yet.",
            )
    }
}

/// Run the MCP server on stdio until the client disconnects.
///
/// stdin/stdout carry JSON-RPC; all logging must go to stderr.
pub async fn serve_stdio(config: Arc<Config>, upstream: Arc<UpstreamClient>) -> anyhow::Result<()> {
    let server = SimtandemServer::new(config, upstream);
    tracing::info!("mcp stdio server starting");
    let running = server.serve(stdio()).await?;
    running.waiting().await?;
    tracing::info!("mcp stdio server stopped");
    Ok(())
}
