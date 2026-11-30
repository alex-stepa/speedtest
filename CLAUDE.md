# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## About

Speed test CLI and macOS menubar app. Everything lives in `src/main.rs`. Running `speedtest` with no args prints one test result (`cli()`). Running `speedtest menubar` starts the app (`menubar()`): a `tao` event loop on the main thread (Accessory policy, no Dock icon), `tray-icon` menubar item and menu, and `run_test()` on a worker thread using blocking `ureq` against `speed.cloudflare.com`. Results return to the loop via `EventLoopProxy`. The tray must be built after `StartCause::Init`.

- Live network test: `cargo test -- --ignored`
- Cloudflare `__down` returns 403 at 100 MB, so keep `DOWN_BYTES` ≤ 50 MB.

## Commands

- Build: `cargo build`
- Build release: `cargo build --release`
- Run: `cargo run`
- Test: `cargo test`
- Single test: `cargo test <test_name>`
- Lint: `cargo clippy`
- Format: `cargo fmt`
- Check (fast type-check, no codegen): `cargo check`
