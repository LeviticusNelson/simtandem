//! Runtime configuration shared by the MCP server and the change-feed server.

use url::Url;

/// Default base URL of a local `sim-agentation serve`.
pub const DEFAULT_SIM_URL: &str = "http://127.0.0.1:38470";

/// Default port for simtandem's own change-feed server.
pub const DEFAULT_FEED_PORT: u16 = 38471;

/// Where SimAgentation is and which simulator to talk to.
#[derive(Debug, Clone)]
pub struct Config {
    /// Base URL of the running SimAgentation server, e.g. `http://127.0.0.1:38470`.
    pub sim_url: Url,
    /// UDID of the booted simulator. `None` lets SimAgentation pick the booted one.
    pub udid: Option<String>,
    /// TCP port the axum change-feed server listens on (loopback only).
    pub feed_port: u16,
}

impl Config {
    /// Build the SimAgentation websocket URL for one simulator: `/ws/<udid>`.
    pub fn ws_url(&self, udid: &str) -> anyhow::Result<Url> {
        let mut url = self.sim_url.clone();
        let scheme = match url.scheme() {
            "https" => "wss",
            _ => "ws",
        };
        url.set_scheme(scheme)
            .map_err(|()| anyhow::anyhow!("could not set websocket scheme on {}", self.sim_url))?;
        url.set_path(&format!("/ws/{udid}"));
        Ok(url)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ws_url_swaps_scheme_and_sets_path() {
        let config = Config {
            sim_url: Url::parse("http://127.0.0.1:38470").unwrap(),
            udid: None,
            feed_port: DEFAULT_FEED_PORT,
        };
        assert_eq!(
            config.ws_url("ABC-123").unwrap().as_str(),
            "ws://127.0.0.1:38470/ws/ABC-123"
        );
    }
}
