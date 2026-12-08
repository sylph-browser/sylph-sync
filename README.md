<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/sylph-browser/sylph/main/assets/brand/lockup-white.svg">
    <img alt="sylph" src="https://raw.githubusercontent.com/sylph-browser/sylph/main/assets/brand/lockup.svg" height="88">
  </picture>
</p>

<h3 align="center">sylph-sync</h3>

<p align="center">
  <a href="https://github.com/sylph-browser/sylph-sync/actions/workflows/ci.yml"><img alt="CI" src="https://github.com/sylph-browser/sylph-sync/actions/workflows/ci.yml/badge.svg"></a>
  <a href="LICENSE"><img alt="Licence: MPL-2.0" src="https://img.shields.io/badge/licence-MPL--2.0-blue"></a>
</p>

sylph-sync is the sync server for the [sylph](https://github.com/sylph-browser/sylph) browser. It is a small HTTP service written in Rust with [axum](https://github.com/tokio-rs/axum) and tokio.

## What it does today

The server answers one route:

| Method | Path | Response |
| --- | --- | --- |
| `GET` | `/health` | `200 OK` with the body `ok` |

It listens on `127.0.0.1:8080` by default. Set `SYLPH_SYNC_ADDR` to use a different address. The server stops cleanly on Ctrl+C.

The [project board](https://github.com/orgs/sylph-browser/projects/1) tracks what is being worked on.

## Building and running

You need the stable Rust toolchain ([rustup](https://rustup.rs)). CI tests on Linux and Windows.

```sh
git clone https://github.com/sylph-browser/sylph-sync
cd sylph-sync
cargo run
```

Check that it is up:

```sh
curl http://127.0.0.1:8080/health
```

To listen on another address, for example on all interfaces:

```sh
SYLPH_SYNC_ADDR=0.0.0.0:9000 cargo run --release
```

On PowerShell, set the variable first with `$env:SYLPH_SYNC_ADDR = "0.0.0.0:9000"`.

## Contributing

Read the [contributing guide](https://github.com/sylph-browser/.github/blob/main/CONTRIBUTING.md) first. Report security problems privately as described in the [security policy](https://github.com/sylph-browser/.github/blob/main/SECURITY.md).

## Licence

sylph-sync is licensed under the [Mozilla Public License 2.0](LICENSE).
