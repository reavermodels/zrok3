# Changelog

All notable changes to this project are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [0.1.0] - 2026-12-05

Initial release, extracted from the `zrok-rs` repository (now
[zrok-rust-sdk](https://github.com/aldan9610/zrok-rust-sdk)), where the client
was previously shipped as the `zrok-rs` binary.

### Added

- `zrok3` command line client for the zrok controller `api/v2` REST API,
  built on the `zrok-rs` SDK (pinned to `v0.1.1`):
  - `version`, `configuration`, `overview`
  - `account` (invite, verify, login with interactive password)
  - `env` (enable, disable)
  - `share` (list, get, create with names/basic auth/permission mode, update
    grants, delete, name and namespace listings, name registration)
  - `access` (list, create, delete)
  - `agent` (ping, status)
  - `admin` (frontends, namespaces, organizations, name lookup)
  - `metrics` (account, environment, share)
- JSON output for every command, `ZROK2_API_ENDPOINT` /
  `ZROK2_API_TOKEN` environment variables, auth hints on 401/502 errors.
- Smoke tests for the binary (`--version`, `--help`, unknown commands).
- CI (fmt, clippy, tests on Linux/macOS/Windows) and release workflow with
  prebuilt static binaries for Linux amd64/arm64, macOS amd64/arm64 and
  Windows amd64 with SHA-256 checksums.

[0.1.0]: https://github.com/aldan9610/zrok3/releases/tag/v0.1.0
