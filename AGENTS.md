# core

Shared Rust engine, vendored into `backend` and a submodule of `app`. PRs go into `main`.

- Rust 1.98. `cargo test --workspace --all-features` is what CI runs.
- CI fails when `generated/` differs from a fresh run of all three generators, so commit their output with the source change:
  - `cargo run -p viptv-typegen` for the protocol types;
  - `cargo run -p viptv-typegen --bin engine` for the engine's wire types;
  - `bash scripts/build-native-bindings.sh` for the Kotlin bindings, after any change to a `#[uniffi::export]` function, its arguments or its errors.
- Match the surrounding formatting by hand: the tree isn't `cargo fmt` clean.
