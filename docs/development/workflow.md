# Workflow

Build and test with the pinned stable toolchain; format using nightly:

```sh
cargo +nightly fmt --all --check
cargo clippy --workspace --all-targets --all-features
cargo test --workspace --all-features
```

Stage explicit paths only; each Conventional Commit has one purpose and builds.
Run hooks through pnpm. CI tests Windows, Linux and macOS; only publish when authorized.
