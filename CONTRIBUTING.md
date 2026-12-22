# Contributing

## Requirements

- [Rust](https://www.rust-lang.org/tools/install) 1.70 or later (includes `cargo`)

## Building from source

```sh
git clone https://github.com/RoundingWell/app-cli.git
cd app-cli
cargo build --release
```

The compiled binary is placed at `target/release/rw`.

## Installing

### Install into `~/.cargo/bin` (recommended)

```sh
cargo install --path .
```

This places `rw` on your `$PATH` automatically (assuming `~/.cargo/bin` is in your `PATH`).

### Manual install

Copy the binary to any directory on your `$PATH`:

```sh
# macOS / Linux
cp target/release/rw /usr/local/bin/rw
```

Verify the installation:

```sh
rw --version
```

## Development

Format code:

```sh
cargo fmt
```

Check for lint warnings (matches CI):

```sh
cargo clippy --all-targets --all-features -- -D warnings
```

Run the test suite:

```sh
cargo test
```

Build a release binary (matches CI):

```sh
cargo build --release
```

## Project layout

`rw` is split into a library crate (`src/lib.rs`) holding all logic and a thin
binary (`src/main.rs`) that wires it up. This split lets integration tests
under `tests/` exercise the binary without re-implementing the dispatch shell.

```
src/
├── lib.rs             pub module declarations (the crate's public surface)
├── main.rs            binary entry point — argument parse + dispatch
├── cli.rs             clap argument structs + Stage + slug validation
├── config.rs          Config / Profile / AppContext + on-disk persistence
├── api.rs             stage → API URL resolution
├── auth_cache.rs      AuthCache (ClientCredentials | Bearer | Basic) + 0600 on-disk store
├── http.rs            ApiClient: auth-attached reqwest wrapper + shared client()
├── jsonapi.rs         generic Document / Resource / Single / List envelopes
├── prompt.rs          interactive yes_no / text / stage / organization prompts
├── output.rs          Output{json} + CommandOutput trait
├── migration.rs       one-shot config migrations on startup
├── version_check.rs   GitHub release check + self_update
└── commands/          one module per top-level subcommand

tests/
└── cli.rs             end-to-end integration tests (assert_cmd + tempfile)
```

`http.rs` and `jsonapi.rs` are the canonical way to reach the API. New
commands should compose them rather than reaching for `reqwest::Client`
directly:

```rust
let api = ApiClient::new(ctx).await?;
let teams: List<TeamAttributes> = api.get("teams").await?;
```

When a raw client is unavoidable (e.g. `rw api`, WorkOS token calls), build it
with `http::client()` instead of `reqwest::Client::new()`. It sets the
`rw/<version>` `User-Agent`; some environments (QA) return the web app's HTML
instead of the API for requests without one.

`prompt::*_with` variants take generic `Read`/`Write` and are used directly
in unit tests; the bare `prompt::yes_no` / `prompt::text` / etc. wrappers
default to stdin and stderr.
