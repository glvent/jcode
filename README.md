# Jcode headless

This fork of [Jcode](https://github.com/1jehuang/jcode) provides the multi-provider coding agent, daemon, tools, ACP adapter, and SDK bridge.

## Build and run

```sh
cargo build --locked --bin jcode
./target/debug/jcode
./target/debug/jcode login --help
./target/debug/jcode run "Summarize this repository"
```

Running `jcode` without a command prints help. Use `run --json` for a single structured response, `run --ndjson` for a stream of events, or `repl` for a line-oriented conversation. Continue a saved session with `jcode run --resume SESSION MESSAGE`.

## Daemon and SDKs

`jcode serve` runs the daemon in the foreground. Use `jcode server start` to start it in the background and `jcode server stop` to stop it. Set `--socket PATH` to select a private socket.

A single `run` executes its agent in process. Tools that need daemon coordination can use the selected socket. The ACP adapter and the SDK bridge use the daemon for sessions and turns.

See the [harness API](docs/HARNESS.md), [Rust SDK](crates/jcode-sdk), and [TypeScript SDK](sdk/typescript).

The [fork cleanup decisions](docs/fork-cleanup.md) document retired upstream services, preserved client contracts, and optional features under review.
