# speedtest

Internet speed test in the macOS menubar.

Click `⇅`, then **Run test**. The title shows `…` while it runs, then `↓<down> ↑<up>` in Mbps. The menu also shows ping.

It measures against [Cloudflare's speed test](https://speed.cloudflare.com) endpoints. You don't need an account or API key. Each direction runs for at most 10 seconds.

## Install

Requires macOS and [Rust](https://rustup.rs).

```sh
cargo install --git https://github.com/alex-stepa/speedtest
speedtest &
```

To start it at login, open **System Settings → General → Login Items**, click **+**, and add `~/.cargo/bin/speedtest`.

## Limits

It uses one connection per direction with no warm-up. That reads low on links above roughly 1 Gbps.

## Development

```sh
cargo run
cargo test                 # unit tests
cargo test -- --ignored    # live test against Cloudflare
```

## License

MIT
