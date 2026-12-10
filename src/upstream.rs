//! HTTP client for SimAgentation's REST API.
//!
//! Endpoints used (all served by `sim-agentation serve`):
//! - `GET  /api/annotations`                  every annotation
//! - `GET  /api/annotations?status=pending`   pending annotations
//! - `GET  /api/wait?timeout=<seconds>`       long-poll for new annotations
//! - `PATCH /api/annotations/<id>`            acknowledge, resolve, dismiss, reply
//! - `GET  /api/changes?since=<version>`      versioned change feed
//!
//! SimAgentation rejects browser requests from foreign `Origin` headers but
//! allows clients that send no `Origin` at all, so this client never sets one.
//!
//! Scaffold: the methods below return [`UpstreamError::NotImplemented`].

use serde::{Deserialize, Serialize};
use url::Url;

/// Error returned by the upstream HTTP client.
#[derive(Debug)]
pub enum UpstreamError {
    NotImplemented(&'static str),
    Http(reqwest::Error),
    Status { status: u16, message: String },
}

impl std::fmt::Display for UpstreamError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::NotImplemented(what) => write!(f, "not implemented yet: {what}"),
            Self::Http(err) => write!(f, "upstream request failed: {err}"),
            Self::Status { status, message } => {
                write!(f, "upstream returned HTTP {status}: {message}")
            }
        }
    }
}

impl std::error::Error for UpstreamError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Http(err) => Some(err),
            _ => None,
        }
    }
}

impl From<reqwest::Error> for UpstreamError {
    fn from(err: reqwest::Error) -> Self {
        Self::Http(err)
    }
}

/// Status filter for `GET /api/annotations`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AnnotationStatus {
    Pending,
    Acknowledged,
    Resolved,
    Dismissed,
}

/// One annotation as SimAgentation stores it. Fields are filled in as the
/// upstream schema is pinned down.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Annotation {
    pub id: String,
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

/// A page of the `/api/changes` feed.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Changes {
    /// Opaque version to pass back as `since` on the next call.
    pub version: Option<String>,
    #[serde(default)]
    pub items: Vec<serde_json::Value>,
}

/// Client for SimAgentation's HTTP API.
#[derive(Debug, Clone)]
pub struct UpstreamClient {
    base_url: Url,
    http: reqwest::Client,
}

impl UpstreamClient {
    /// Create a client for the SimAgentation server at `base_url`.
    pub fn new(base_url: Url) -> Self {
        Self {
            base_url,
            http: reqwest::Client::new(),
        }
    }

    /// Base URL this client talks to.
    pub fn base_url(&self) -> &Url {
        &self.base_url
    }

    /// Shared HTTP client, for callers that need raw requests.
    pub fn http(&self) -> &reqwest::Client {
        &self.http
    }

    /// `GET /api/annotations` (optionally `?status=pending`).
    pub async fn annotations(
        &self,
        _status: Option<AnnotationStatus>,
    ) -> Result<Vec<Annotation>, UpstreamError> {
        Err(UpstreamError::NotImplemented("GET /api/annotations"))
    }

    /// `GET /api/wait?timeout=<seconds>`: long-poll until an annotation arrives.
    pub async fn wait(
        &self,
        _timeout_seconds: Option<f64>,
    ) -> Result<Vec<Annotation>, UpstreamError> {
        Err(UpstreamError::NotImplemented("GET /api/wait"))
    }

    /// `GET /api/changes?since=<version>`: one page of the change feed.
    pub async fn changes(&self, _since: Option<&str>) -> Result<Changes, UpstreamError> {
        Err(UpstreamError::NotImplemented("GET /api/changes"))
    }

    /// `PATCH /api/annotations/<id>` with an arbitrary status/reply body.
    pub async fn patch_annotation(
        &self,
        _id: &str,
        _body: &serde_json::Value,
    ) -> Result<(), UpstreamError> {
        Err(UpstreamError::NotImplemented("PATCH /api/annotations/<id>"))
    }
}
