#![forbid(unsafe_code)]
//! Layered configuration and hot-reload integration between [`neotales_config`] and Laravel Rust.
//!
//! Laravel Rust configures its built-in sections (`app`, `queue`, `cache`, `session`, `server`,
//! and user-defined `#[derive(Section)]` structs) from process environment variables and `.env`
//! via [`laravel::config::Env`].
//!
//! This crate bridges [`neotales_config`] on top of that startup flow so applications can:
//! - Layer TOML, JSON, JSON5, JSONC, YAML, INI, dotenv, CLI arguments, process environment,
//!   in-memory maps, and `KeePass` vaults (behind the optional `keepass` feature) in explicit
//!   precedence order.
//! - Auto-hydrate Laravel's startup `Env` (`APP_NAME`, `APP_URL`, `QUEUE_CONNECTION`,
//!   `CACHE_STORE`, and custom mappings) before Laravel validates its built-in config sections.
//! - Query per-key provenance via [`NeotalesConfig::origin`].
//! - Extract immutable snapshots via `laravel::config::Section<NeotalesConfig>` or
//!   `laravel::container::Inject<NeotalesConfig>`.
//! - Enable atomic hot reloads via [`NeotalesConfigReload`] under the default `reload` feature.

pub mod bridge;
pub mod provider;

pub use neotales_config;
#[cfg(feature = "keepass")]
pub use neotales_config_keepass;

#[cfg(feature = "reload")]
pub use crate::bridge::NeotalesConfigReload;
pub use crate::bridge::{LaravelConfigBridge, NeotalesConfig, extract_env_vars};
pub use crate::provider::{NeotalesConfigExt, NeotalesConfigServiceProvider};

#[cfg(feature = "reload")]
pub use neotales_config::{RefreshOutcome, Subscription, WatchError, Watcher};
