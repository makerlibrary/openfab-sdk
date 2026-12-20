//! Provides abstractions and utilities for managing plugins within the SDK, including plugin types, configurations, and versioning.

#[cfg(feature = "host")]
pub mod host;

#[cfg(all(feature = "host", target_arch = "wasm32"))]
compile_error!("The host functionality is restricted to bare metal");

#[cfg(all(feature = "guest", target_arch = "wasm32"))]
pub mod guest;

use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use thiserror::Error;
//use crate::manifest::Manifest;
use url::Url;

pub enum ComponentSource {
    /// Load the plugin from a local file path. If the expected version isn't found, loading the plugin should fail.
    File(PathBuf),
    /// Load the plugin from a remote URL. If the expected version isn't found, loading the plugin should fail.
    Url(Url),
    /// Load the plugin directly from memory, optionally specifying its version. If the expected version isn't found, loading the plugin should fail.
    Memory(Vec<u8>),
}

#[derive(Debug, Error)]
pub enum PluginError {
    #[cfg(feature = "api")]
    #[error("Request error: {0}")]
    RequestError(#[from] reqwest::Error),
}
