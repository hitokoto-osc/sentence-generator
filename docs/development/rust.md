# Rust style

Follow Google Rust Style except where the repository conventions below differ.
Use conventional Cargo layout, Tokio async, explicit dependency injection, and crate-granularity imports.
Use the checked-in rustfmt configuration with nightly formatting and the pinned stable compiler for builds.
Do not use glob imports except inline test modules; imports group std, external crates, and crate modules.
Use try_new for fallible constructors; getters have no get_ prefix.
Use typed SNAFU errors in libraries, not string catch-alls. Never log secrets.
Do not use unwrap in library code; use expect with an invariant explanation only where failure is impossible.
Every unsafe block must have a SAFETY comment; do not mutate process environment.
Use narrowly scoped #[expect(lint, reason = "...")] for deliberate lint deviations.
CI checks all targets and features without globally denying warnings; new warnings are review failures.
