//! Small axum server that fans SimAgentation's `/api/changes` feed out to
//! anything that wants live updates (the browser UI in a Rex tab, scripts).
//!
//! - `GET /health`   liveness check
//! - `GET /changes`  server-sent events stream of change-feed pages (stub)
//!
//! Scaffold: `/changes` opens an SSE stream that only sends keep-alives.

use std::convert::Infallible;
use std::net::{Ipv4Addr, SocketAddr};
use std::sync::Arc;
use std::time::Duration;

use axum::Router;
use axum::extract::State;
use axum::response::sse::{Event, KeepAlive, Sse};
use axum::response::{IntoResponse, Json};
use axum::routing::get;
use futures_util::stream::{self, Stream};
use serde_json::json;

use crate::config::Config;
use crate::upstream::UpstreamClient;

#[derive(Clone)]
struct FeedState {
    config: Arc<Config>,
    upstream: Arc<UpstreamClient>,
}

/// Build the feed router.
pub fn router(config: Arc<Config>, upstream: Arc<UpstreamClient>) -> Router {
    Router::new()
        .route("/health", get(health))
        .route("/changes", get(changes))
        .with_state(FeedState { config, upstream })
}

async fn health(State(state): State<FeedState>) -> impl IntoResponse {
    Json(json!({
        "status": "ok",
        "service": "simtandem",
        "version": env!("CARGO_PKG_VERSION"),
        "sim_url": state.config.sim_url.as_str(),
        "udid": state.config.udid,
        "scaffold": true,
    }))
}

/// SSE stub. Will poll upstream `/api/changes?since=` and emit each page as an event.
async fn changes(
    State(state): State<FeedState>,
) -> Sse<impl Stream<Item = Result<Event, Infallible>>> {
    let _ = &state.upstream;
    let stream = stream::once(async {
        Ok(Event::default()
            .event("scaffold")
            .data("not implemented yet: /api/changes fan-out"))
    });
    Sse::new(stream).keep_alive(KeepAlive::new().interval(Duration::from_secs(15)))
}

/// Bind the feed server on loopback and serve until the process exits.
pub async fn serve(config: Arc<Config>, upstream: Arc<UpstreamClient>) -> anyhow::Result<()> {
    let addr = SocketAddr::from((Ipv4Addr::LOCALHOST, config.feed_port));
    let listener = tokio::net::TcpListener::bind(addr).await?;
    tracing::info!(%addr, "change-feed server listening");
    axum::serve(listener, router(config, upstream)).await?;
    Ok(())
}
