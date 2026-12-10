//! Websocket client for SimAgentation's simulator stream: `/ws/<udid>`.
//!
//! The socket carries screen frames out (H.265, falling back to JPEG) and input
//! plus `describe_ui` requests in. simtandem uses it to take a fresh
//! accessibility-tree snapshot on demand (`sim_snapshot`) and to push agent
//! "now editing" markers back into the browser UI so the user sees what the
//! agent is working on.
//!
//! Scaffold: the methods below return [`BridgeError::NotImplemented`].

use serde::{Deserialize, Serialize};
use url::Url;

/// Error returned by the websocket bridge.
#[derive(Debug)]
pub enum BridgeError {
    NotImplemented(&'static str),
    Connect(tokio_tungstenite::tungstenite::Error),
    InvalidUrl(String),
}

impl std::fmt::Display for BridgeError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::NotImplemented(what) => write!(f, "not implemented yet: {what}"),
            Self::Connect(err) => write!(f, "websocket connection failed: {err}"),
            Self::InvalidUrl(url) => write!(f, "invalid websocket url: {url}"),
        }
    }
}

impl std::error::Error for BridgeError {}

impl From<tokio_tungstenite::tungstenite::Error> for BridgeError {
    fn from(err: tokio_tungstenite::tungstenite::Error) -> Self {
        Self::Connect(err)
    }
}

/// One node of the simulator's accessibility tree.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AccessibilityNode {
    pub role: Option<String>,
    pub label: Option<String>,
    pub identifier: Option<String>,
    /// `[x, y, width, height]` in simulator points.
    pub frame: Option<[f64; 4]>,
    #[serde(default)]
    pub children: Vec<AccessibilityNode>,
}

/// A fresh point-in-time view of the simulator: accessibility tree plus a still.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Snapshot {
    pub udid: String,
    pub tree: Option<AccessibilityNode>,
    /// Base64-encoded still of the screen, when one was captured.
    pub image_base64: Option<String>,
    pub image_mime: Option<String>,
}

/// An agent "now editing" marker drawn over the simulator in the browser UI.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EditingMarker {
    /// Annotation this marker relates to, if any.
    pub annotation_id: Option<String>,
    /// Short label shown next to the marker, e.g. the agent's name.
    pub label: String,
    /// `[x, y, width, height]` in simulator points.
    pub frame: Option<[f64; 4]>,
}

/// Connection to one simulator's `/ws/<udid>` stream.
#[derive(Debug)]
pub struct Bridge {
    ws_url: Url,
    udid: String,
}

impl Bridge {
    /// Prepare a bridge for `udid`. Does not connect until a method needs it.
    pub fn new(ws_url: Url, udid: impl Into<String>) -> Self {
        Self {
            ws_url,
            udid: udid.into(),
        }
    }

    /// Websocket URL this bridge connects to.
    pub fn ws_url(&self) -> &Url {
        &self.ws_url
    }

    /// Simulator UDID this bridge is bound to.
    pub fn udid(&self) -> &str {
        &self.udid
    }

    /// Send a `describe_ui` message and collect the accessibility tree and a still.
    pub async fn snapshot(&self) -> Result<Snapshot, BridgeError> {
        Err(BridgeError::NotImplemented(
            "describe_ui snapshot over /ws/<udid>",
        ))
    }

    /// Show an agent "now editing" marker in the SimAgentation browser UI.
    pub async fn set_editing_marker(&self, _marker: &EditingMarker) -> Result<(), BridgeError> {
        Err(BridgeError::NotImplemented("agent now-editing marker"))
    }

    /// Remove the agent "now editing" marker.
    pub async fn clear_editing_marker(&self) -> Result<(), BridgeError> {
        Err(BridgeError::NotImplemented("clear now-editing marker"))
    }
}
