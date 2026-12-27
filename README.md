# viptv shared core

Actions delivery: main pushes and manual builds of the app repository produce
sideloading artifacts (Android universal APK; desktop Windows/Linux installers).
This repository runs only the `core checks` workflow, on pull requests and main
pushes: no artifacts, releases or deploys.

Crux Rust application behavior and API normalization for the KMP app and the backend. The product contract is [SHARED_CORE.md](https://github.com/viptv-org/design/blob/c58c9b91827a39442462797602bded35a83a9f64/SHARED_CORE.md); this repository owns the implementation.

`crates/viptv-core` owns startup/session/profile state and normalization of backend identity, catalog, media, source and playback payloads. The Crux model requests HTTP, storage and rendering effects. The library compiles to native code. Rust DTOs generate Kotlin/TypeScript interfaces and kotlinx.serialization JSON codecs in `generated/kotlin-wire`; `generated/typescript/wire.ts` describes the actual JSON bridge protocol. Native Kotlin calls use the generated UniFFI bridge.

The KMP app loads the native Rust core through the generated UniFFI bindings on Android and desktop, and owns its HTTP transports, credential storage, codecs and rendering. The web build runs against the backend and loads no core. Platform storage must use the appropriate credential store.

`crates/viptv-core::vizio` ports the MIT-licensed `get-air/vizio` SmartCast protocol into Rust. `SmartCastBridge` is a serialized native workflow for Android: platform code executes one exact-TV-origin HTTPS request at a time and returns status/body, while Rust owns pairing-token adoption, input freshness, setting validation/retry and command payloads. The app's Android build supplies a dedicated scoped-TLS OkHttp client and an Android Keystore token store. SmartCast is not a playback backend, and the desktop and web builds expose no SmartCast engine.

## Playback error normalization

`normalize("apiError", ...)` maps stable backend `error_code` values to canonical,
user-safe messages. `normalize("playbackV2", ...)` uses the same mapping for failed
and expired leases, so HTTP refusal and asynchronous preparation failure retain
one explanation across native consumers. Gateway access/scope, capacity,
cleanup, startup timeout, processing, protocol and connectivity failures stay
separate from provider limits, source access/configuration and unsupported delivery.
A bare HTTP 429 is rate limiting, not evidence of a provider connection limit.

Known codes take precedence over upstream text. Terminal leases never expose raw
error text or delivery credentials; unknown codes use a safe fallback. HTTP errors
retain the existing bounded/redacted text fallback for compatibility. The output
contracts remain `message`/`code` for API errors and `error`/`errorCode` for leases.
These messages do not select another source or prescribe automatic retry. Native
player/decoder facts still belong to platform adapters; core does not infer their
cause from backend status codes.

Native adapters can report only a closed observed fact through
`normalize("nativeTorrent", {"operation":"failure","reason":"native_payload_limit"})`.
The result uses the same canonical `code`/`message` shape as `apiError`; shared
Rust owns exact copy for deadlines, aggregate cache budget, storage/cache,
metadata/file mismatch, grant expiry, connectivity and codec support. Unknown
exceptions map to the explicit `native_playback_failed` fact in the adapter.
Unknown reason codes, duplicate/extra fields, diagnostics and inputs over 512
UTF-8 bytes are rejected. No raw exception, URL, hash or path is accepted.
Metadata timeout requires that engine observation; total acquisition timeout
does not assert absent peers. Existing recovery decisions remain separate.

`tests/playback-error-vectors.json` supplies the canonical cases to the native
`playback_errors` integration tests. Consumer adoption requires the same
immutable core revision and rebuilt native artifacts.

## Playback protocol foundation

The closed `playbackProtocolV2` raw-text normalizer and bodyless protocol/request-ID
cancellation operations are documented in [docs/playback-protocol.md](docs/playback-protocol.md).
The private native grant bridge and shared admission/recovery decisions are
documented there. Capability activation and platform/backend effects remain
separate qualification work.

## Subtitle synchronization

The bounded activity estimator and `SubtitleSyncBridge` are documented in
[docs/subtitle-sync.md](docs/subtitle-sync.md). Timestamped speech, observed
silence and gaps produce session/epoch-fenced offset and drift candidates.
The optional native [PCM/VAD frontend](docs/subtitle-pcm.md) supplies observed
activity through a bounded worker API. Confidence remains heuristic; automatic playback application requires the
held-out accuracy and platform gates documented there.

## Build and adoption

BE-002 retires the application-facing anonymous addon/provider bridge. Core
native exports no longer plan anonymous discovery or construct provider
media URLs. The standalone `crates/viptv-provider` parser/planner remains for
backend reuse; normalization, authenticated session/v2 wire and SmartCast remain.
Consumers must adopt the regenerated native bindings.

Use a current Rust toolchain. Run `cargo run -p viptv-typegen` for the protocol types and `cargo run -p viptv-typegen --bin engine` for the engine contracts and `bash scripts/build-native-bindings.sh` for native Kotlin bindings. Cargo.lock pins the dependency graph. The `os-secrets` feature of `viptv-core` links the operating system secret store (`keyring`, and D-Bus on Linux) behind `system_secret_store`; without it the function returns a store whose every call fails, so the server build links no D-Bus. Desktop builds of the native library enable it; Android does not. The `core checks` workflow runs on every pull request and main push with Rust 1.98: `cargo test --workspace --all-features`, all three generators, and a failure if `generated/` differs from the committed output. Commit the regenerated output with the source change; the repository publishes no artifacts.

Consumers adopt an immutable core commit together with its generated bindings and runtime; Migration state records how each vendors it. Update Rust data handling here and regenerate once; consumers then adopt and rebuild. Installed apps still require an app update.

## WASI experiment

`crates/viptv-core/examples/wasi.rs` exposes the real Crux core through a persistent
JSON-lines process. One request produces one flushed response; the instance and
pending effects remain alive between lines. Run it with
`cargo run --release -p viptv-core --example wasi`.

Requests are JSON objects with `op`: `normalize` takes `kind`, `input`, and optional
`origin`; `vizio_platform_support` takes `platform`; `update` takes an `event` object
or enum string; `resolve` takes an effect `id` and `result`; `view` returns the view
model. `process_event` and `handle_response` alias `update` and `resolve`. `reset`
starts a fresh instance and returns its view. Responses are `{ "ok": true,
"result": ... }` or `{ "ok": false, "error": "..." }`. Effects retain the existing
generated JSON contract; the platform performs storage/HTTP and resolves their IDs.
Each input line is capped at 12 MiB (including JSON byte-array overhead); oversized
input returns an error and closes the process. Invalid JSON returns an error and
allows the next request.

`python3 scripts/test-wasi.py <bridge command> [arguments ...]` checks the shared
startup vectors, normalization, malformed inputs and warm latency against this
example or a WASI runtime running a built module. For a repeatable breakdown of
Rust work, run `cargo run --release -p viptv-core --example normalization_profile`.

## Migration state

The KMP app adopts the native library on Android and desktop. It uses shared response normalization, local engine and presentation/policy outputs; the Crux session model governs restoration. Canonical artwork roles, continuation, source selection and request/response handling live in Rust. UI navigation, input/focus, device storage/network execution and player lifecycle stay in the app. Refer to consumer validation records for exact coverage rather than treating a binding build as adoption.

The app vendors this repository as the `native/core` git submodule and builds the native library with `tools/build_engine.py` for the shipped Android ABIs and desktop. The backend vendors hash-checked snapshots of `crates/viptv-engine` (`server/shared/engine`), `crates/viptv-core` (`server/shared/core`) and `crates/viptv-provider` (`server/provider`), each recording its source revision and file hashes. Edit the owning Rust source here, regenerate, commit, and sync the same immutable revision into each consumer; do not edit vendored copies.

Tests use injected native command ports. Native Rust behavior tests are distinct from physical TV and device testing. See VALIDATION.md for the measured checkpoint.

## Shared card contract

`normalize("cardPresentation", { item, context: "queue" | "catalog" })` accepts optional `failedImages: string[]` transport observations and returns generated `CardPresentation`: image and its role, title, subtitle, optional normalized progress, and activation intent/label. After a final image fetch/decode failure, renderers report the original selected URL in `failedImages` and request this projection again; Rust skips that candidate while preserving the existing role order and all actions/progress. Failure observations are local to the current card, not persisted provider metadata. Renderers must not choose alternate image fields or reconstruct these labels. Queue metadata is enriched through `enrichHome`, which matches the exact episode before adopting its still/title and preserves source, progress and previous-episode identity. Missing episode artwork can use a known landscape or an explicit empty state; a series portrait is never relabeled as an episode still. Platform adapters execute bounded metadata requests; Rust owns their merge.

## License

Copyright (C) 2026 viptv contributors.

This program is free software; you can redistribute it and/or modify it under the terms of the GNU General Public License as published by the Free Software Foundation; version 2 of the License. See [LICENSE](LICENSE). Portions of the playback adapters come from `viptv-org/video` and `viptv-org/tauri-video-plugin`, which remain under their existing MIT OR Apache-2.0 terms.
