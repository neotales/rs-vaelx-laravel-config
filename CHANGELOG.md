# Changelog

All notable changes to this project are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Changed

- Upgrade `laravel-rust` from `0.2.0` to caret `0.4.0`, preserving
  `default-features = false`. This is a breaking upgrade: framework types
  (`ApplicationBuilder`, `ServiceProvider`, `Section`, `Inject`, `Env`) are
  exposed in this crate's public API, so applications must move to
  `laravel-rust` 0.4 together with the unreleased `vaelx-laravel-config` 0.2.0.
- Features (`reload` default, `json5`, `jsonc`, `keepass`) are unchanged,
  and no `sqlx` dependency is introduced; Laravel 0.4's internal driver
  layer handles `DATABASE_URL` as before.

## [0.1.0] - 2026-12-14

### Added

- Regression tests for environment projection safety, precedence, and section replacement.

### Changed

- Upgrade `neotales-config` and optional `neotales-config-keepass` to `0.1.0`.
- Allow compatible `laravel-rust` 0.2 updates instead of an exact version pin.
- Exclude `.github/` and `RELEASE.md` from the crate archive.
- Document startup snapshots, live reload, environment overlays, and current source APIs.

### Security

- Skip malformed environment keys and values containing NUL, CR, or LF.
- Warn that raw `neotales_config::Value` debug output contains plaintext values.

### Fixed

- Project database URLs into Laravel's supported `DATABASE_URL` key.
- Prefer canonical keys over fallback aliases and explicit mappings over built-ins,
  with one output pair per environment key.
- Keep injected bindings consistent with later `with_config` section replacements.
- Handle non-exhaustive dependency enums and compile tests and rustdoc without default features.

[Unreleased]: https://github.com/neotales/rs-vaelx-laravel-config/compare/v0.1.0...dev
[0.1.0]: https://github.com/neotales/rs-vaelx-laravel-config/releases/tag/v0.1.0
