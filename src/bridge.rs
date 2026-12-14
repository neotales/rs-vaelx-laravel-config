//! Bridges [`neotales_config`] layered snapshots and hot reload into Laravel Rust.

use std::fmt;
#[cfg(feature = "reload")]
use std::time::Duration;

#[cfg(feature = "json5")]
use neotales_config::Json5File;
#[cfg(feature = "jsonc")]
use neotales_config::JsoncFile;
use neotales_config::{
    Arguments, Builder, Config as InnerConfig, DotenvFile, Environment, Error, IniFile, JsonFile,
    Source, TomlFile, Value, YamlFile,
};
#[cfg(feature = "reload")]
use neotales_config::{RefreshOutcome, Reload as InnerReload, Subscription, WatchError, Watcher};
use serde::de::DeserializeOwned;

/// Well-known nested configuration paths mapped automatically to Laravel environment variables.
const BUILTIN_ENV_MAPPINGS: &[(&[&str], &str)] = &[
    (&["app", "name"], "APP_NAME"),
    (&["app", "env"], "APP_ENV"),
    (&["app", "debug"], "APP_DEBUG"),
    (&["app", "url"], "APP_URL"),
    (&["app", "key"], "APP_KEY"),
    (&["app", "timezone"], "APP_TIMEZONE"),
    (&["app", "locale"], "APP_LOCALE"),
    (&["server", "host"], "SERVER_HOST"),
    (&["server", "port"], "SERVER_PORT"),
    (&["cache", "store"], "CACHE_STORE"),
    (&["cache", "default"], "CACHE_STORE"),
    (&["session", "driver"], "SESSION_DRIVER"),
    (&["queue", "connection"], "QUEUE_CONNECTION"),
    (&["queue", "default"], "QUEUE_CONNECTION"),
    (&["db", "connection"], "DB_CONNECTION"),
    (&["database", "default"], "DB_CONNECTION"),
    (&["db", "url"], "DATABASE_URL"),
    (&["database", "url"], "DATABASE_URL"),
    (&["db", "host"], "DB_HOST"),
    (&["db", "port"], "DB_PORT"),
    (&["db", "database"], "DB_DATABASE"),
    (&["db", "username"], "DB_USERNAME"),
    (&["db", "password"], "DB_PASSWORD"),
    (&["log", "level"], "LOG_LEVEL"),
    (&["logging", "level"], "LOG_LEVEL"),
];

/// Immutable configuration snapshot managed by [`neotales_config`].
///
/// Bound into Laravel's configuration system as `laravel::config::Section<NeotalesConfig>` and
/// into the dependency container as `laravel::container::Inject<NeotalesConfig>`.
///
/// [`fmt::Debug`] delegates to [`neotales_config::Config`], which never prints values.
#[derive(Clone, Debug)]
pub struct NeotalesConfig {
    inner: InnerConfig,
}

impl NeotalesConfig {
    /// Wraps an existing [`neotales_config::Config`] snapshot.
    #[must_use]
    pub const fn new(inner: InnerConfig) -> Self {
        Self { inner }
    }

    /// Returns a reference to the underlying [`neotales_config::Config`] snapshot.
    #[must_use]
    pub const fn inner(&self) -> &InnerConfig {
        &self.inner
    }

    /// Consumes the wrapper and returns the inner [`neotales_config::Config`].
    #[must_use]
    pub fn into_inner(self) -> InnerConfig {
        self.inner
    }

    /// Focuses a nested map at `path` within this snapshot.
    ///
    /// # Errors
    ///
    /// Returns [`Error::is_invalid_path`] when `path` is empty or has an empty component, and
    /// [`Error::is_missing`] when the path is absent.
    pub fn child(&self, path: &str) -> Result<Self, Error> {
        self.inner.child(path).map(Self::new)
    }

    /// Tests whether `path` is present in the snapshot without deserializing it.
    ///
    /// # Errors
    ///
    /// Returns [`Error::is_invalid_path`] when `path` is empty or has an empty component.
    pub fn has(&self, path: &str) -> Result<bool, Error> {
        self.inner.has(path)
    }

    /// Deserializes a value at `path` using strict type matching.
    ///
    /// # Errors
    ///
    /// Returns [`Error::is_invalid_path`], [`Error::is_missing`], or [`Error::is_type_mismatch`].
    pub fn get<T: DeserializeOwned>(&self, path: &str) -> Result<T, Error> {
        self.inner.get(path)
    }

    /// Returns the value at `path`, or `default` if the path is absent.
    ///
    /// # Errors
    ///
    /// Returns [`Error::is_invalid_path`] or [`Error::is_type_mismatch`] when present with the
    /// wrong type.
    pub fn get_or<T: DeserializeOwned>(&self, path: &str, default: T) -> Result<T, Error> {
        self.inner.get_or(path, default)
    }

    /// Deserializes the focused subtree as `T`.
    ///
    /// # Errors
    ///
    /// Returns [`Error::is_missing`] or [`Error::is_type_mismatch`].
    pub fn load<T: DeserializeOwned>(&self) -> Result<T, Error> {
        self.inner.load()
    }

    /// Returns the source name that introduced or last replaced `path`.
    ///
    /// # Errors
    ///
    /// Returns [`Error::is_invalid_path`] or [`Error::is_missing`].
    pub fn origin(&self, path: &str) -> Result<&str, Error> {
        self.inner.origin(path)
    }

    /// Returns the raw [`Value`] node focused by this handle, if present.
    ///
    /// Unlike this wrapper, raw `neotales_config::Value` prints plaintext values with `Debug`.
    /// Do not log it when configuration may contain secrets.
    #[must_use]
    pub fn value(&self) -> Option<&Value> {
        self.inner.value()
    }
}

impl From<InnerConfig> for NeotalesConfig {
    fn from(value: InnerConfig) -> Self {
        Self::new(value)
    }
}

/// Reloadable holder publishing atomic [`NeotalesConfig`] snapshots.
///
/// Registered when configuring an application with `with_reloadable_neotales_config`. Handlers can
/// inject `laravel::container::Inject<NeotalesConfigReload>` and read the latest snapshot via
/// [`NeotalesConfigReload::snapshot`].
#[cfg(feature = "reload")]
#[derive(Clone, Debug)]
pub struct NeotalesConfigReload {
    inner: InnerReload,
}

#[cfg(feature = "reload")]
impl NeotalesConfigReload {
    /// Wraps an existing [`neotales_config::Reload`] holder.
    #[must_use]
    pub const fn new(inner: InnerReload) -> Self {
        Self { inner }
    }

    /// Returns the underlying [`neotales_config::Reload`] holder.
    #[must_use]
    pub const fn inner(&self) -> &InnerReload {
        &self.inner
    }

    /// Consumes the wrapper and returns the inner [`neotales_config::Reload`].
    #[must_use]
    pub fn into_inner(self) -> InnerReload {
        self.inner
    }

    /// Returns the currently published [`NeotalesConfig`] snapshot.
    #[must_use]
    pub fn snapshot(&self) -> NeotalesConfig {
        NeotalesConfig::new(self.inner.config())
    }

    /// Reloads all registered sources and publishes a new snapshot if anything changed.
    #[must_use]
    pub fn refresh(&self) -> RefreshOutcome {
        self.inner.refresh()
    }

    /// Reloads only when a watched file changed, a previous load failed, or a path is unreadable.
    #[must_use]
    pub fn refresh_if_changed(&self) -> RefreshOutcome {
        self.inner.refresh_if_changed()
    }

    /// Subscribes to future snapshot change generations.
    #[must_use]
    pub fn subscribe(&self) -> Subscription {
        self.inner.subscribe()
    }

    /// Starts a background polling watcher thread for watched files.
    ///
    /// # Errors
    ///
    /// Returns [`WatchError`] if no sources are watchable, `interval` is zero, or thread spawn
    /// fails.
    pub fn start_watching(&self, interval: Duration) -> Result<Watcher, WatchError> {
        self.inner.start_watching(interval)
    }

    /// Returns the sanitized error from the most recent failed refresh, if any.
    #[must_use]
    pub fn last_error(&self) -> Option<Error> {
        self.inner.last_error()
    }

    /// Returns the number of published snapshots so far (`0` initially).
    #[must_use]
    pub fn generation(&self) -> u64 {
        self.inner.generation()
    }

    /// Returns the number of distinct files observed by the polling watcher.
    #[must_use]
    pub fn watched_path_count(&self) -> usize {
        self.inner.watched_path_count()
    }
}

#[cfg(feature = "reload")]
impl From<InnerReload> for NeotalesConfigReload {
    fn from(value: InnerReload) -> Self {
        Self::new(value)
    }
}

/// Built snapshot plus hydrated environment pairs prepared by [`LaravelConfigBridge`].
pub(crate) struct BuiltLaravelConfig {
    pub(crate) config: NeotalesConfig,
    pub(crate) env_vars: Vec<(String, String)>,
    pub(crate) replace_env: bool,
}

impl fmt::Debug for BuiltLaravelConfig {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let keys: Vec<&str> = self.env_vars.iter().map(|(k, _)| k.as_str()).collect();
        f.debug_struct("BuiltLaravelConfig")
            .field("config", &self.config)
            .field("env_keys", &keys)
            .field("replace_env", &self.replace_env)
            .finish()
    }
}

/// Built reloadable holder plus initial hydrated environment pairs prepared by [`LaravelConfigBridge`].
#[cfg(feature = "reload")]
pub(crate) struct BuiltReloadableLaravelConfig {
    pub(crate) reload: NeotalesConfigReload,
    pub(crate) env_vars: Vec<(String, String)>,
    pub(crate) replace_env: bool,
}

#[cfg(feature = "reload")]
impl fmt::Debug for BuiltReloadableLaravelConfig {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let keys: Vec<&str> = self.env_vars.iter().map(|(k, _)| k.as_str()).collect();
        f.debug_struct("BuiltReloadableLaravelConfig")
            .field("reload", &self.reload)
            .field("env_keys", &keys)
            .field("replace_env", &self.replace_env)
            .finish()
    }
}

/// Fluent builder uniting [`neotales_config::Builder`] sources with Laravel's environment config.
///
/// Layered TOML, YAML, JSON, INI, dotenv, process environment, CLI arguments, `KeePass` vaults, or
/// custom sources merge in registration order. Scalar values under well-known Laravel paths such as
/// `app.name` (`APP_NAME`), `app.url` (`APP_URL`), or `queue.connection` (`QUEUE_CONNECTION`) are
/// automatically projected into Laravel's startup `Env` unless [`Self::auto_hydrate_env`] is disabled.
/// Custom mappings can be added via [`Self::map_env`].
///
/// Automatic hydration overlays Laravel's `Env` via `with_envs`. Plain
/// `Environment::process()` preserves case and uses `.` as its separator, so `DATABASE_URL`
/// stays a flat root key rather than overriding `database.url`. To override nested file keys,
/// add a final `Environment::process().separator("_").case(Case::Lower)` layer
/// (`Case` is [`neotales_config::Case`]). Alternatively, add a final flat
/// `Environment::process()` layer with `.map_env("DATABASE_URL", "DATABASE_URL")`
/// to override Laravel's startup `Env` explicitly, leaving `database.url` unchanged.
/// `Section<NeotalesConfig>` holds the startup snapshot, not live updates.
/// With `reload`, `NeotalesConfigReload::snapshot()` reads the live snapshot;
/// a pinned snapshot retains its original values.
pub struct LaravelConfigBridge {
    builder: Builder,
    auto_hydrate_env: bool,
    replace_env: bool,
    explicit_mappings: Vec<(String, String)>,
}

impl fmt::Debug for LaravelConfigBridge {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mapped_keys: Vec<&str> = self
            .explicit_mappings
            .iter()
            .map(|(_, k)| k.as_str())
            .collect();
        f.debug_struct("LaravelConfigBridge")
            .field("auto_hydrate_env", &self.auto_hydrate_env)
            .field("replace_env", &self.replace_env)
            .field("mapped_env_keys", &mapped_keys)
            .finish_non_exhaustive()
    }
}

impl Default for LaravelConfigBridge {
    fn default() -> Self {
        Self::new()
    }
}

impl LaravelConfigBridge {
    /// Creates an empty bridge backed by [`Builder::new`].
    #[must_use]
    pub fn new() -> Self {
        Self::from_builder(Builder::new())
    }

    /// Creates a bridge wrapping an existing [`neotales_config::Builder`].
    #[must_use]
    pub fn from_builder(builder: Builder) -> Self {
        Self {
            builder,
            auto_hydrate_env: true,
            replace_env: false,
            explicit_mappings: Vec::new(),
        }
    }

    /// Enables or disables automatic projection of standard Laravel paths into `Env`.
    ///
    /// Enabled by default.
    #[must_use]
    pub const fn auto_hydrate_env(mut self, enabled: bool) -> Self {
        self.auto_hydrate_env = enabled;
        self
    }

    /// Replaces Laravel's default `.env` + process environment instead of layering over it.
    ///
    /// Defaults to `false`, meaning mapped keys layer via [`laravel::foundation::ApplicationBuilder::with_envs`]
    /// on top of `.env` or test harness defaults.
    #[must_use]
    pub const fn replace_env(mut self, replace: bool) -> Self {
        self.replace_env = replace;
        self
    }

    /// Maps a configuration path to a specific Laravel environment variable name.
    ///
    /// Applied after any automatic Laravel path mappings.
    #[must_use]
    pub fn map_env(mut self, config_path: impl Into<String>, env_key: impl Into<String>) -> Self {
        self.explicit_mappings
            .push((config_path.into(), env_key.into()));
        self
    }

    /// Customizes the underlying [`neotales_config::Builder`] directly.
    #[must_use]
    pub fn configure(mut self, configure: impl FnOnce(Builder) -> Builder) -> Self {
        self.builder = configure(self.builder);
        self
    }

    /// Sets the key path delimiter on the underlying [`Builder`].
    #[must_use]
    pub fn delimiter(mut self, delimiter: char) -> Self {
        self.builder = self.builder.delimiter(delimiter);
        self
    }

    /// Registers an in-memory source.
    #[must_use]
    pub fn memory(mut self, name: impl Into<String>, value: Value) -> Self {
        self.builder = self.builder.memory(name, value);
        self
    }

    /// Registers a custom [`Source`] implementation or closure.
    #[must_use]
    pub fn source(mut self, name: impl Into<String>, source: impl Source + 'static) -> Self {
        self.builder = self.builder.source(name, source);
        self
    }

    /// Registers a process CLI argument source.
    #[must_use]
    pub fn arguments(mut self, name: impl Into<String>, arguments: Arguments) -> Self {
        self.builder = self.builder.arguments(name, arguments);
        self
    }

    /// Registers a process environment source.
    ///
    /// Plain [`Environment::process()`] preserves case and uses `.` as its separator:
    /// `DATABASE_URL` stays a flat root key. To override nested `database.url`, register
    /// `Environment::process().separator("_").case(Case::Lower)` last
    /// (`Case` is [`neotales_config::Case`]). Alternatively, register a final flat process
    /// layer and call `.map_env("DATABASE_URL", "DATABASE_URL")` to override only Laravel's
    /// startup `Env`, not the nested config value.
    #[must_use]
    pub fn environment(mut self, name: impl Into<String>, environment: Environment) -> Self {
        self.builder = self.builder.environment(name, environment);
        self
    }

    /// Registers a `.env` file source.
    #[must_use]
    pub fn dotenv_file(mut self, name: impl Into<String>, file: DotenvFile) -> Self {
        self.builder = self.builder.dotenv_file(name, file);
        self
    }

    /// Registers a TOML file source.
    #[must_use]
    pub fn toml_file(mut self, name: impl Into<String>, file: TomlFile) -> Self {
        self.builder = self.builder.toml_file(name, file);
        self
    }

    /// Registers a JSON file source.
    #[must_use]
    pub fn json_file(mut self, name: impl Into<String>, file: JsonFile) -> Self {
        self.builder = self.builder.json_file(name, file);
        self
    }

    /// Registers a JSON5 file source.
    #[cfg(feature = "json5")]
    #[must_use]
    pub fn json5_file(mut self, name: impl Into<String>, file: Json5File) -> Self {
        self.builder = self.builder.json5_file(name, file);
        self
    }

    /// Registers a JSONC file source.
    #[cfg(feature = "jsonc")]
    #[must_use]
    pub fn jsonc_file(mut self, name: impl Into<String>, file: JsoncFile) -> Self {
        self.builder = self.builder.jsonc_file(name, file);
        self
    }

    /// Registers a YAML file source.
    #[must_use]
    pub fn yaml_file(mut self, name: impl Into<String>, file: YamlFile) -> Self {
        self.builder = self.builder.yaml_file(name, file);
        self
    }

    /// Registers an INI file source.
    #[must_use]
    pub fn ini_file(mut self, name: impl Into<String>, file: IniFile) -> Self {
        self.builder = self.builder.ini_file(name, file);
        self
    }

    pub(crate) fn build_snapshot(self) -> Result<BuiltLaravelConfig, Error> {
        let cfg = self.builder.build()?;
        let env_vars = extract_env_vars(&cfg, self.auto_hydrate_env, &self.explicit_mappings);
        Ok(BuiltLaravelConfig {
            config: NeotalesConfig::new(cfg),
            env_vars,
            replace_env: self.replace_env,
        })
    }

    #[cfg(feature = "reload")]
    pub(crate) fn build_reloadable_snapshot(self) -> Result<BuiltReloadableLaravelConfig, Error> {
        let reload = self.builder.build_reloadable()?;
        let initial = reload.config();
        let env_vars = extract_env_vars(&initial, self.auto_hydrate_env, &self.explicit_mappings);
        Ok(BuiltReloadableLaravelConfig {
            reload: NeotalesConfigReload::new(reload),
            env_vars,
            replace_env: self.replace_env,
        })
    }
}

/// Extracts scalar string values from `cfg` for Laravel's startup `Env`.
///
/// Fallback aliases precede canonical keys, then explicit mappings. Each environment key appears
/// once, at its last valid mapping's position. Empty keys or keys containing `=`, NUL, CR, LF,
/// or ASCII whitespace are skipped. Values containing NUL, CR, or LF are skipped.
/// Non-scalar and unknown value variants are skipped.
///
/// Automatic hydration overlays Laravel's `Env` via `with_envs`. Plain `Environment::process()`
/// preserves case and uses `.` as its separator, leaving `DATABASE_URL` as a flat root key.
/// To override nested `database.url`, add a final
/// `Environment::process().separator("_").case(Case::Lower)` layer
/// (`Case` is [`neotales_config::Case`]). Alternatively, use a final flat process layer with
/// `.map_env("DATABASE_URL", "DATABASE_URL")` to override only Laravel's startup `Env`.
/// This projection is startup-only:
/// `Section<NeotalesConfig>` remains the startup snapshot, while
/// `NeotalesConfigReload::snapshot()` (with `reload`) reads live snapshots. Pinned snapshots
/// retain their original values.
#[must_use]
pub fn extract_env_vars(
    cfg: &InnerConfig,
    auto_hydrate_env: bool,
    explicit_mappings: &[(String, String)],
) -> Vec<(String, String)> {
    let mut vars = Vec::new();
    if auto_hydrate_env && let Some(root) = cfg.value() {
        for (segments, env_key) in BUILTIN_ENV_MAPPINGS {
            if let Some(value) = resolve_segments(root, segments)
                && let Some(formatted) = value_to_env_string(value)
            {
                vars.push(((*env_key).to_owned(), formatted));
            }
        }
    }

    for (path, env_key) in explicit_mappings {
        if let Ok(child) = cfg.child(path)
            && let Some(value) = child.value()
            && let Some(formatted) = value_to_env_string(value)
        {
            vars.push((env_key.clone(), formatted));
        }
    }

    vars.retain(|(key, value)| {
        !key.is_empty()
            && !key
                .bytes()
                .any(|b| matches!(b, b'=' | 0 | b' ' | b'\t'..=b'\r'))
            && !value.bytes().any(|b| matches!(b, 0 | b'\r' | b'\n'))
    });
    let mut seen = std::collections::HashSet::new();
    vars.reverse();
    vars.retain(|(key, _)| seen.insert(key.clone()));
    vars.reverse();
    vars
}

fn resolve_segments<'a>(root: &'a Value, segments: &[&str]) -> Option<&'a Value> {
    let mut current = root;
    for segment in segments {
        current = current.as_map()?.get(*segment)?;
    }
    Some(current)
}

fn value_to_env_string(value: &Value) -> Option<String> {
    match value {
        Value::String(s) => Some(s.clone()),
        Value::Bool(b) => Some(if *b { "true" } else { "false" }.to_owned()),
        Value::Integer(i) => Some(i.to_string()),
        Value::Float(f) => Some(f.to_string()),
        Value::DateTime(dt) => Some(dt.to_string()),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // Public, pure projection contract: no Laravel application fixture is needed.
    #[test]
    fn env_projection_prefers_canonical_keys_then_explicit_mappings() {
        let cfg = Builder::new()
            .memory(
                "test",
                Value::map([
                    (
                        "cache",
                        Value::map([("store", "alias"), ("default", "canonical")]),
                    ),
                    (
                        "queue",
                        Value::map([("connection", "alias"), ("default", "canonical")]),
                    ),
                    (
                        "db",
                        Value::map([("connection", "alias"), ("url", "alias-url")]),
                    ),
                    (
                        "database",
                        Value::map([("default", "canonical"), ("url", "canonical-url")]),
                    ),
                    ("log", Value::map([("level", "alias")])),
                    ("logging", Value::map([("level", "canonical")])),
                    ("custom", Value::from("explicit")),
                ]),
            )
            .build()
            .expect("config");
        let canonical = extract_env_vars(&cfg, true, &[]);
        assert_eq!(
            canonical,
            [
                ("CACHE_STORE", "canonical"),
                ("QUEUE_CONNECTION", "canonical"),
                ("DB_CONNECTION", "canonical"),
                ("DATABASE_URL", "canonical-url"),
                ("LOG_LEVEL", "canonical"),
            ]
            .map(|(k, v)| (k.to_owned(), v.to_owned()))
        );
        let mappings = vec![
            ("custom".into(), "DATABASE_URL".into()),
            ("custom".into(), "CACHE_STORE".into()),
        ];
        let explicit = extract_env_vars(&cfg, true, &mappings);
        assert_eq!(explicit.len(), 5);
        assert_eq!(
            &explicit[3..],
            &[
                ("DATABASE_URL".into(), "explicit".into()),
                ("CACHE_STORE".into(), "explicit".into()),
            ]
        );

        let aliases = Builder::new()
            .memory(
                "aliases",
                Value::map([("db", Value::map([("url", "fallback-url")]))]),
            )
            .build()
            .expect("aliases");
        assert_eq!(
            extract_env_vars(&aliases, true, &[]),
            [("DATABASE_URL".into(), "fallback-url".into())]
        );
    }

    // Public, pure projection contract, including malformed input at the Env boundary.
    #[test]
    fn env_projection_skips_invalid_keys_values_and_non_scalars() {
        let cfg = Builder::new()
            .memory(
                "test",
                Value::map([
                    ("safe", Value::from("valid")),
                    ("nul", Value::from("bad\0value")),
                    ("cr", Value::from("bad\rvalue")),
                    ("lf", Value::from("bad\nINJECTED=value")),
                    ("empty", Value::from("")),
                    ("array", Value::Array(vec![])),
                    ("map", Value::map([("nested", "value")])),
                    ("null", Value::Null),
                    ("app", Value::map([("name", "bad\nname")])),
                ]),
            )
            .build()
            .expect("config");
        let mut mappings: Vec<_> = [
            "",
            "BAD=KEY",
            "BAD\0KEY",
            "BAD\rKEY",
            "BAD\nKEY",
            "BAD KEY",
            "BAD\tKEY",
            "BAD\u{000b}KEY",
            "BAD\u{000c}KEY",
        ]
        .into_iter()
        .map(|key| ("safe".into(), key.into()))
        .collect();
        for path in ["nul", "cr", "lf", "array", "map", "null"] {
            mappings.push((path.into(), "INVALID".into()));
        }
        mappings.extend([
            ("safe".into(), "VALID".into()),
            // An invalid later mapping must not discard a valid earlier one.
            ("lf".into(), "VALID".into()),
            ("empty".into(), "EMPTY".into()),
        ]);
        assert_eq!(
            extract_env_vars(&cfg, true, &mappings),
            [
                ("VALID".into(), "valid".into()),
                ("EMPTY".into(), String::new()),
            ]
        );
        assert_eq!(extract_env_vars(&cfg, false, &[]), []);
    }
}
