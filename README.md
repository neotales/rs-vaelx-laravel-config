# vaelx-laravel-config

Layered `neotales-config` integration, startup `Env` hydration, and hot reload for Laravel Rust.

[![Neotales](https://github.com/neotales/brand/raw/main/assets/logo.png)](https://github.com/neotales/rs-vaelx-laravel-config)

By [x0craft](https://github.com/x0craft).

[![crates.io](https://img.shields.io/crates/v/vaelx-laravel-config.svg)](https://crates.io/crates/vaelx-laravel-config) [![docs.rs](https://docs.rs/vaelx-laravel-config/badge.svg)](https://docs.rs/vaelx-laravel-config) [![CI](https://github.com/neotales/rs-vaelx-laravel-config/actions/workflows/ci.yml/badge.svg)](https://github.com/neotales/rs-vaelx-laravel-config/actions/workflows/ci.yml)

## Install

```sh
cargo add vaelx-laravel-config
cargo add laravel-rust@0.4 --no-default-features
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
use vaelx_laravel_config::neotales_config::{TomlFile, Value};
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

**Hydrate Laravel's startup `Env` safely.** Built-in keys and custom `map_env` bindings overlay Laravel's `Env` before boot without process-wide `setenv`. `database.url` maps to `DATABASE_URL`. Canonical keys beat fallback aliases; explicit mappings win last. Plain `Environment::process()` preserves case and uses `.` as its separator: `DATABASE_URL` stays a flat root key, not an override of `database.url`. To override nested file keys, add a final `Environment::process().separator("_").case(Case::Lower)` layer (`Case` and `Environment` are re-exported by `vaelx_laravel_config::neotales_config`). Alternatively, use a final flat `Environment::process()` layer with `.map_env("DATABASE_URL", "DATABASE_URL")` to override Laravel's startup `Env` explicitly.

**Inspect source provenance.** Call `cfg.origin("app.name")` inside handlers or CLI tools to see which layer supplied the active value, or read [the layering and reload guide](https://github.com/neotales/rs-vaelx-laravel-config/blob/dev/docs/layering-and-reload.md). Raw `cfg.value()` nodes print plaintext values with `Debug`; do not log secrets.

**Reload config atomically.** Register `with_reloadable_neotales_config` with the default `reload` feature. `Section<NeotalesConfig>` keeps the startup snapshot; `NeotalesConfigReload::snapshot()` reads live updates. Pinned snapshots keep their original values. Reload does not update Laravel's startup `Env`.

## Licence

[MIT](https://github.com/neotales/rs-vaelx-laravel-config/blob/dev/LICENSE.md)
