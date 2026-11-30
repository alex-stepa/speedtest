# speedtest

Internet speed test for the terminal and the macOS menubar.

```console
$ speedtest
Testing against speed.cloudflare.com (~20 s)…
Ping:     112 ms
Download: 4.0 Mbps
Upload:   1.7 Mbps
```

Run `speedtest menubar` to get the menubar app instead. Click `⇅`, then **Run test**. The title shows `…` while it runs, then `↓<down> ↑<up>` in Mbps. The menu also shows ping.

It measures against [Cloudflare's speed test](https://speed.cloudflare.com) endpoints. You don't need an account or API key. Each direction runs for at most 10 seconds.

## Install

Requires macOS and [Rust](https://rustup.rs).

```sh
cargo install --git https://github.com/alex-stepa/speedtest
speedtest              # one test in the terminal
speedtest menubar &    # menubar app
```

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
