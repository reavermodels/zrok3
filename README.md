# zrok3

Command line client for [zrok](https://zrok.io), built on the
[`zrok-rs`](https://github.com/reavermodels/zrok-rust-sdk) Rust SDK.

[![CI](https://github.com/reavermodels/zrok3/actions/workflows/ci.yml/badge.svg)](https://github.com/reavermodels/zrok3/actions/workflows/ci.yml)
[![Release](https://github.com/reavermodels/zrok3/actions/workflows/release.yml/badge.svg)](https://github.com/reavermodels/zrok3/actions/workflows/release.yml)
[![Latest release](https://img.shields.io/github/v/release/reavermodels/zrok3)](https://github.com/reavermodels/zrok3/releases/latest)
[![License: Apache-2.0](https://img.shields.io/badge/license-Apache--2.0-blue.svg)](LICENSE)

[zrok](https://zrok.io) is an open-source, zero-trust sharing platform built on
[OpenZiti](https://openziti.io). `zrok3` talks to the zrok controller `api/v2`
REST API (zrok >= 2.0) and outputs JSON, so account, environment, share,
access, frontend and agent operations are easy to script from any shell.

## Compatibility

| | |
| --- | --- |
| API | zrok controller `api/v2` (zrok >= 2.0, e.g. `v2.0.11`) |
| Default endpoint | `https://api-v2.zrok.io` (the zrok.io service) |
| Authentication | account API token, sent as the `x-token` header |
| MSRV | Rust 1.85 (edition 2024) |

## Installation

Grab a prebuilt binary from the
[releases page](https://github.com/reavermodels/zrok3/releases/latest) — Linux
(amd64/arm64, static musl), macOS (amd64/arm64) and Windows (amd64) — or build
it from source (requires Rust 1.85+):

```bash
cargo install --git https://github.com/reavermodels/zrok3
```

## Usage

```console
$ zrok3 configuration
{
  "version": "v2.0.11 [d8e5316d]",
  "invitesOpen": true,
  "inviteTokenContact": "invite@zrok.io",
  ...
}

$ export ZROK2_API_TOKEN=<token>

$ zrok3 env enable --description ci-runner
{ "identity": "zid-...", "cfg": "{...}" }

$ zrok3 share create --env-zid zid-... \
    --share-mode public --backend-mode proxy --target http://localhost:8080
{
  "frontendProxyEndpoints": ["https://share.example.com"],
  "shareToken": "shr-..."
}

$ zrok3 share create --env-zid zid-... \
    --share-mode public --backend-mode proxy --target http://localhost:8080 \
    --basic-auth user:pass                      # authScheme: basic
$ zrok3 share create --env-zid zid-... \
    --share-mode public --backend-mode proxy --target http://localhost:8080 \
    --oauth-provider github --oauth-email-domain example.com   # authScheme: oauth
$ zrok3 share create --env-zid zid-... \
    --share-mode private --backend-mode tcpTunnel --target 127.0.0.1:5432 \
    --access-grant dev@example.com              # closed share with grants (default)
$ zrok3 share create --env-zid zid-... \
    --share-mode private --backend-mode socks --target "" --open   # open to any account
```

New shares are created **closed** (only `--access-grant` accounts can access
them) and with `authScheme: none`, matching the `zrok2` CLI defaults; pass
`--open` to open a share to any account.

`zrok3` manages the control plane only. It creates, updates and deletes
shares and accesses, but it does not transport traffic: the bytes flow over
the OpenZiti overlay, served by the environment binary or agent (`zrok3
agent share`/`agent access` drive an enrolled agent).

```console
$ zrok3 share list --env-zid zid-...
$ zrok3 share get shr-...
$ zrok3 metrics share shr-... --duration 24h
$ zrok3 agent status zid-...
$ zrok3 share delete --env-zid zid-... shr-...
$ zrok3 env disable zid-...
```

## Authentication

Authenticated calls send the account API token as the `x-token` header, taken
from `--token` or the `ZROK2_API_TOKEN` environment variable:

| Variable | Meaning | Default |
| --- | --- | --- |
| `ZROK2_API_ENDPOINT` | Controller endpoint (`ZROK_API_ENDPOINT` works but is deprecated) | `https://api-v2.zrok.io` |
| `ZROK2_API_TOKEN` | Account API token | — |

The `--api` flag overrides the endpoint for a single call, e.g.
`zrok3 --api http://localhost:18080 overview`.

## Building from source

```bash
cargo build --release
./target/release/zrok3 --help
```

## The SDK behind it

`zrok3` is a thin shell over the async
[`zrok-rs`](https://github.com/reavermodels/zrok-rust-sdk) SDK; if you want to
build zrok automation in Rust, use the SDK directly.

## License

Apache-2.0 — see [LICENSE](LICENSE).
