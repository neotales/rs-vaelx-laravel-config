# Changelog

All notable changes to this project are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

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

[0.1.0]: https://github.com/neotales/rs-vaelx-laravel-config/releases/tag/v0.1.0
