# Layering and hot reload

`vaelx-laravel-config` adapts [`neotales-config`](https://github.com/neotales/rs-config) to `laravel-rust` (`ApplicationBuilder`) without invoking `dotenv::export` or process-wide `setenv`.

## Source precedence

Each call on `LaravelConfigBridge` appends a layer to the underlying `neotales_config::Builder`. Later layers win over earlier ones, and every key keeps its source name for `NeotalesConfig::origin(key)`.

Typical order:

1. Packaged defaults or base TOML/JSON/YAML/INI files (`toml_file`, `json_file`, `yaml_file`, `ini_file`)
2. `.env` document (`dotenv_file`) or secret stores (`keepass` feature)
3. Process environment (`environment`, using `Environment::process().separator("_").case(Case::Lower)` to match nested lowercase keys)
4. CLI overrides or in-memory maps (`arguments`, `memory`)

## Hydrating Laravel `Env` before boot

Laravel Rust validates built-in config sections (`app`, `queue`, `cache`, `session`, `server`) from `laravel::config::Env`. `with_neotales_config` extracts values via `extract_env_vars` and overlays them using `with_envs` by default, preserving `#![forbid(unsafe_code)]`. Existing `.env` and process defaults remain for unmapped keys. Set `replace_env(true)` to replace that environment instead.

Mapped config values override Laravel's existing environment. Plain `Environment::process()` preserves case and uses `.` as its separator: `DATABASE_URL` remains a flat root key rather than overriding `database.url`. Add a final process layer with an explicit separator and lowercase conversion to override the same nested file keys:

```rust,no_run
use vaelx_laravel_config::neotales_config::{Case, Environment, TomlFile};
use vaelx_laravel_config::LaravelConfigBridge;

let bridge = LaravelConfigBridge::new()
    .toml_file("base", TomlFile::new("config/app.toml"))
    .environment("process", Environment::process().separator("_").case(Case::Lower));
```

This maps `DATABASE_URL` to `database.url`. Use `.separator("__").case(Case::Lower)` instead if your variable is `DATABASE__URL`. Alternatively, keep a final flat `.environment("process", Environment::process())` layer and add `.map_env("DATABASE_URL", "DATABASE_URL")` to override Laravel's startup `Env` explicitly; this does not change the nested `database.url` value.

Built-in keys mapped automatically when present:

- `app.name` -> `APP_NAME`
- `app.url` -> `APP_URL`
- `cache.store` / `cache.default` -> `CACHE_STORE`
- `queue.connection` / `queue.default` -> `QUEUE_CONNECTION`
- `session.driver` -> `SESSION_DRIVER`
- `db.url` / `database.url` -> `DATABASE_URL`, which Laravel Rust 0.4 reads
- `db.connection` / `database.default` -> `DB_CONNECTION`
- `log.level` / `logging.level` -> `LOG_LEVEL`

Canonical keys (`cache.default`, `queue.default`, `database.default`, `database.url`, `logging.level`) beat their fallback aliases. Additional mappings declared with `LaravelConfigBridge::map_env(config_path, env_key)` override built-ins; the last valid mapping wins and each environment key appears once.

Empty keys and keys containing `=`, NUL, CR, LF, or ASCII whitespace are skipped. Values containing NUL, CR, or LF are skipped, as are non-scalar values.

## Atomic hot reload

Under the default `reload` feature, calling `with_reloadable_neotales_config` registers both `NeotalesConfig` (initial snapshot) and `NeotalesConfigReload` (live watcher + subscriber handle) in Laravel's container so HTTP handlers and background workers can poll or subscribe to validated configuration updates.

`Section<NeotalesConfig>` and `Inject<NeotalesConfig>` keep the startup snapshot. Call `NeotalesConfigReload::snapshot()` for live reloaded values. A pinned snapshot retains its original values; failed refreshes preserve the last good snapshot. Reload does not rehydrate Laravel's startup `Env`. Later `with_config` replacements of either section also apply to its injected binding.

`NeotalesConfig` has redacted `Debug` output, but `NeotalesConfig::value()` returns a raw `neotales_config::Value` whose `Debug` prints plaintext values. Do not log raw values that may contain secrets.
