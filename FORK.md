# NSH for GPUI apps in the browser

An unofficial fork of [longbridge/nsh](https://github.com/longbridge/nsh). It lets the GPUI backend
(`nsh-platform-gpui`) run on `wasm32-unknown-unknown`, so that a GPUI app built for the web can embed NSH bundles.
It is kept until upstream supports this. Native builds are meant to behave as upstream's do.

## Branches

`wasm-v<version>` is upstream's `v<version>` tag with the patch on top. For a new version, make a new branch and
rebase the patch, so that the branches apps already use do not change:

    git switch -c wasm-v0.12.0 wasm-v0.11.0
    git rebase --onto v0.12.0 v0.11.0

See the patch with `git diff v0.11.0 wasm-v0.11.0`.

## Use

Patch all three crates, or Cargo builds two copies of some of them:

    [patch.crates-io]
    nsh-base = { git = "https://github.com/mark-ahn/nsh", branch = "wasm-v0.11.0" }
    nsh-core = { git = "https://github.com/mark-ahn/nsh", branch = "wasm-v0.11.0" }
    nsh-platform-gpui = { git = "https://github.com/mark-ahn/nsh", branch = "wasm-v0.11.0" }

For wasm, turn the default features off (`nsh-platform-gpui` with `js` and `svg`, for example). QuickJS is C, so the
build needs a clang with the wasm target: set `CC_wasm32_unknown_unknown` and `AR_wasm32_unknown_unknown` to LLVM's
`clang` and `llvm-ar`.

## What differs

- Engine: a browser has no thread for it, so `LocalEngine` runs on GPUI's main thread, driven by timers
  (`crates/gpui/nsh-platform-gpui/src/local.rs`). The senders of its queue wake it
  (`crates/nsh-engine/src/queue.rs`), so apps use it as on native.
- Images: read with GPUI's HTTP client (the browser's `fetch`) and decoded on the main thread
  (`crates/nsh-core/src/image/loader.rs`).
- Clocks: `nsh_core::time::Instant` in place of `std::time::Instant` (the same type on native).
- What needs an operating system (windows, system settings) does nothing on wasm. Pickers answer as if cancelled.
- `Date`'s local time is UTC on wasm: QuickJS's C shim (`quickjs-jit-sys`) knows no time zone.

Not available on wasm yet: `net`, `websocket`, `shader`, `webview`, `crypto`, `zlib`, `updater`, and the features of
`nsh-base` other than `plot`.
