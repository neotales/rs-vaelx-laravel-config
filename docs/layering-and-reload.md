# Layering and hot reload

`vaelx-laravel-config` adapts [`neotales-config`](https://github.com/neotales/rs-config) to `laravel-rust` (`ApplicationBuilder`) without invoking `dotenv::export` or process-wide `setenv`.

## Source precedence

Each call on `LaravelConfigBridge` appends a layer to the underlying `neotales_config::Builder`. Later layers win over earlier ones, and every key keeps its source name for `NeotalesConfig::origin(key)`.

Typical order:

1. Packaged defaults or base TOML/JSON/YAML/INI files (`toml_file`, `json_file`, `yaml_file`, `ini_file`)
2. `.env` document (`dotenv_file`) or secret stores (`keepass` feature)
3. Process environment (`env` / `env_vars`)
4. CLI overrides or in-memory maps (`memory`, argv bindings)

## Hydrating Laravel `Env` before boot

Laravel Rust validates built-in config sections (`app`, `queue`, `cache`, `session`, `server`) from `laravel::config::Env`. `with_neotales_config` extracts values via `extract_env_vars` and passes them through `Application::configure().replace_env(...)`, preserving `#![forbid(unsafe_code)]`.

Built-in keys mapped automatically when present:

- `app.name` -> `APP_NAME`
- `app.url` -> `APP_URL`
- `cache.store` / `cache.default` -> `CACHE_STORE`
- `queue.connection` / `queue.default` -> `QUEUE_CONNECTION`
- `session.driver` -> `SESSION_DRIVER`

Additional mappings can be declared with `LaravelConfigBridge::map_env(config_path, env_key)`.

## Atomic hot reload

Under the default `reload` feature, calling `with_reloadable_neotales_config` registers both `NeotalesConfig` (initial snapshot) and `NeotalesConfigReload` (live watcher + subscriber handle) in Laravel's container so HTTP handlers and background workers can poll or subscribe to validated configuration updates.
