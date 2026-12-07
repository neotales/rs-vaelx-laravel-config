# vaelx-laravel-config

Layered `neotales-config` integration, startup `Env` hydration, and hot reload for Laravel Rust.

[![Neotales](https://github.com/neotales/brand/raw/main/assets/logo.png)](https://github.com/neotales/rs-vaelx-laravel-config)

By [x0craft](https://github.com/x0craft).

[![crates.io](https://img.shields.io/crates/v/vaelx-laravel-config.svg)](https://crates.io/crates/vaelx-laravel-config) [![docs.rs](https://docs.rs/vaelx-laravel-config/badge.svg)](https://docs.rs/vaelx-laravel-config) [![CI](https://github.com/neotales/rs-vaelx-laravel-config/actions/workflows/ci.yml/badge.svg)](https://github.com/neotales/rs-vaelx-laravel-config/actions/workflows/ci.yml)

## Install

```sh
cargo add vaelx-laravel-config
cargo add laravel-rust --no-default-features
```

Optional features:

- `reload` (default): enables `with_reloadable_neotales_config` and `NeotalesConfigReload`.
- `json5`: enables `LaravelConfigBridge::json5_file`.
- `jsonc`: enables `LaravelConfigBridge::jsonc_file`.
- `keepass`: re-exports `neotales_config_keepass` and enables KeePass KDBX vault layers.

## What you can do 🧩

**Layer files, `.env`, CLI flags, and overrides.** Add sources to `LaravelConfigBridge` in explicit precedence order so later layers override earlier ones without mutating process environment variables.

```rust,no_run
use laravel::Application;
use laravel::container::Inject;
use neotales_config::{TomlFile, Value};
use vaelx_laravel_config::{LaravelConfigBridge, NeotalesConfig, NeotalesConfigExt as _};

# fn main() -> Result<(), Box<dyn std::error::Error>> {
let bridge = LaravelConfigBridge::new()
    .toml_file("base", TomlFile::new("config/app.toml"))
    .memory(
        "override",
        Value::map([("app", Value::map([("name", Value::from("VaelApp"))]))]),
    );

let app = Application::configure()
    .with_neotales_config(bridge)?
    .with_routing(|routing, _| {
        routing.web(|route| {
            route.get("/info", |cfg: Inject<NeotalesConfig>| async move {
                let name: String = cfg.get_or("app.name", "App".into()).unwrap_or_default();
                let source = cfg.origin("app.name").unwrap_or("unknown").to_owned();
                format!("{name} (from {source})")
            });
        });
    });
# let _ = app;
# Ok(())
# }
```

**Hydrate Laravel's startup `Env` safely.** Built-in keys (`app.name`, `app.url`, `cache.store`, `queue.connection`, `session.driver`) and custom `map_env` bindings populate Laravel's `Env` snapshot before boot without calling `unsafe` `setenv`.

**Inspect source provenance.** Call `cfg.origin("app.name")` inside handlers or CLI tools to see which layer supplied the active value, or read [the layering and reload guide](docs/layering-and-reload.md).

**Reload config atomically.** Enable `reload` (on by default) and register `with_reloadable_neotales_config` to resolve `NeotalesConfigReload` from Laravel's container and publish validated config snapshots across running tasks.

## Licence

[MIT](LICENSE.md)
