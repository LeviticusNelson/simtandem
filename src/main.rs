//! simtandem: a thin real-time co-editing layer on top of SimAgentation's MCP tools.

// Scaffold: the bridge and upstream stubs are typed but not wired up yet.
#![allow(dead_code)]

mod bridge;
mod config;
mod feed;
mod mcp;
mod upstream;

use std::sync::Arc;

use anyhow::Context;
use clap::{Args, Parser, Subcommand};
use tracing_subscriber::EnvFilter;
use url::Url;

use crate::config::{Config, DEFAULT_FEED_PORT, DEFAULT_SIM_URL};
use crate::upstream::UpstreamClient;

#[derive(Debug, Parser)]
#[command(name = "simtandem", version, about, long_about = None)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Debug, Subcommand)]
enum Command {
    /// Run the MCP stdio server and the change-feed HTTP server.
    Serve(ServeArgs),
}

#[derive(Debug, Args)]
struct ServeArgs {
    /// Base URL of the running SimAgentation server.
    #[arg(long, env = "SIMTANDEM_SIM_URL", default_value = DEFAULT_SIM_URL)]
    sim_url: Url,

    /// UDID of the booted simulator to attach to.
    #[arg(long, env = "SIMTANDEM_UDID")]
    udid: Option<String>,

    /// Port for simtandem's change-feed server (loopback only).
    #[arg(long, env = "SIMTANDEM_FEED_PORT", default_value_t = DEFAULT_FEED_PORT)]
    feed_port: u16,
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // stdout is the MCP JSON-RPC channel, so logs go to stderr.
    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::try_from_default_env().unwrap_or_else(|_| "info".into()))
        .with_writer(std::io::stderr)
        .with_ansi(false)
        .init();

    let cli = Cli::parse();
    match cli.command {
        Command::Serve(args) => serve(args).await,
    }
}

async fn serve(args: ServeArgs) -> anyhow::Result<()> {
    let config = Arc::new(Config {
        sim_url: args.sim_url,
        udid: args.udid,
        feed_port: args.feed_port,
    });
    let upstream = Arc::new(UpstreamClient::new(config.sim_url.clone()));

    tracing::info!(
        sim_url = %config.sim_url,
        udid = config.udid.as_deref().unwrap_or("<booted>"),
        feed_port = config.feed_port,
        "simtandem starting (scaffold)"
    );

    let mut feed = tokio::spawn(feed::serve(config.clone(), upstream.clone()));
    let mcp = mcp::serve_stdio(config.clone(), upstream.clone());
    tokio::pin!(mcp);

    tokio::select! {
        result = &mut mcp => {
            result.context("mcp stdio server failed")?;
            feed.abort();
        }
        result = &mut feed => {
            result.context("change-feed task panicked")??;
            anyhow::bail!("change-feed server stopped unexpectedly");
        }
        _ = tokio::signal::ctrl_c() => {
            tracing::info!("interrupted, shutting down");
        }
    }
    Ok(())
}
