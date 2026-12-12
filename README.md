<h1 align="center">Hitokoto Sentence Generator</h1>

<p align="center">Generate, publish, and stream Hitokoto sentence bundles.</p>

<p align="center">
  <a href="https://github.com/hitokoto-osc/sentence-generator/releases/latest">Binaries</a> ·
  <a href="https://hub.docker.com/r/hitokoto/generator">Docker</a> ·
  <a href="https://www.npmjs.com/package/@hitokoto/bundle-parser">npm</a> ·
  <a href="README_zh.md">简体中文</a>
</p>

<div align="center">

[![CI](https://github.com/hitokoto-osc/sentence-generator/actions/workflows/ci.yml/badge.svg)](https://github.com/hitokoto-osc/sentence-generator/actions/workflows/ci.yml)
[![npm](https://img.shields.io/npm/v/@hitokoto/bundle-parser)](https://www.npmjs.com/package/@hitokoto/bundle-parser)
[![License](https://img.shields.io/badge/license-Apache--2.0-blue)](LICENSE)

</div>

---

**Hitokoto Sentence Generator** reads sentences from MySQL or PostgreSQL,
builds JSON bundles, and publishes a new patch version through Git when the
data changes. The same workspace provides shared protocol types and
low-memory parsers for applications consuming Hitokoto bundles.

## Highlights

- **Go-compatible generator** — reuses existing configuration and data volumes; an unchanged database does not create a commit.
- **Bundle protocol 1.0.1** — adds SHA-256 digests and byte sizes to indexed files while preserving existing category and sentence JSON.
- **Streaming parsers** — load the index first, then stream sentences from a local directory or remote URL on demand; no need to keep an entire bundle in memory.
- **Shared schema** — Rust types with generated TypeScript types and JSON Schema.
- **Deployment options** — standalone binaries and multi-architecture Docker images.

## Workspace

| Component                                                   | Purpose                                                                                                 |
| ----------------------------------------------------------- | ------------------------------------------------------------------------------------------------------- |
| [hitokoto-sentence-generator](crates/generator)             | Generator CLI, database access, bundle generation and Git publication.                                  |
| [hitokoto-bundle-schema](crates/bundle-schema)              | Shared protocol types and generated [bindings](bindings).                                               |
| [hitokoto-bundle-parser](crates/bundle-parser)              | Rust streaming parser; currently a workspace crate, not published on crates.io.                         |
| [@hitokoto/bundle-parser](packages/bundle-parser/README.md) | TypeScript streaming parser, available on [npm](https://www.npmjs.com/package/@hitokoto/bundle-parser). |

## Quick start: Generator

Download a binary from [GitHub Releases](https://github.com/hitokoto-osc/sentence-generator/releases/latest)
or build it from source. A source build requires Rust 1.100.0; running the
generator requires Git >= 2.31 and system OpenSSH for SSH authentication.
GNU/Linux builds use system OpenSSL (`pkg-config` and `libssl-dev` on Ubuntu).
Linux musl and Docker builds compile OpenSSL statically with a C compiler,
Make and Perl. Windows uses Schannel and macOS uses Security.framework.

```sh
cargo build --locked --release -p hitokoto-sentence-generator --bin generator
cp data/config.example.toml config.toml
# Edit config.toml; never commit real credentials.
./target/release/generator --config config.toml start
```

### Docker

```sh
docker run --rm --name generator -v "$(pwd)/data:/app/data" hitokoto/generator:latest
```

Put the configuration, init.lock and sentences/ from an existing Go
deployment in ./data, or configure the process through environment variables.
To build and run a local image:

```sh
docker build -t hitokoto-generator-local .
docker run --rm --name generator -v "$(pwd)/data:/app/data" hitokoto-generator-local
```

The image starts with `./generator start`, uses /app as its working directory,
mounts /app/data, and defaults to Asia/Shanghai. It includes Git, OpenSSH,
CA certificates and tzdata. Releases provide Linux musl (x86_64 and aarch64),
Windows x86_64 and macOS (Intel and Apple Silicon) binaries, plus
linux/amd64 and linux/arm64 images at [hitokoto/generator](https://hub.docker.com/r/hitokoto/generator).

### Configuration

See [config.example.toml](data/config.example.toml) and [.env.example](data/.env.example).

- An explicit `--config` selects the file; otherwise, the generator looks for ./config.toml then ./data/config.toml.
- Process environment variables override the file and may be used without one. Use the `SENTENCE_GENERATOR_` prefix (for example, `SENTENCE_GENERATOR_DATABASE_HOST`). The .env.example is for deployment tools or shells; .env files are not automatically loaded.
- Keys are case-insensitive; `database.port` accepts integers or strings.
- Set `database.driver` to `mysql` or `postgres`; `record_profile = "legacy"` matches the existing tables.
- `database.ssl_mode` defaults to `preferred` (`disabled`, `preferred`, `required`, `verify_ca`, or `verify_identity`). With `preferred`, a server without TLS may accept an unencrypted connection.
- `core.interval` defaults to 1800 seconds, and `core.max_failures` to 5.
- For `git.driver = "ssh"`, prefer the system SSH agent. Alternatively, configure an OpenSSH private key and passphrase. The key is written only to a per-round temporary file and removed after the child process exits. On Windows, OpenSSH's file ACL behavior depends on the host; use the agent if it rejects the file.
- For `git.driver = "http"`, credentials are passed to the Git child process through its environment as a Basic authentication header. Use HTTPS and never put credentials in the remote URL.

### Legacy MySQL 5.6 on Linux

If the server only supports TLS 1.0 or 1.1, set `database.ssl_mode = "required"`
to require encryption, or use `verify_identity` to also verify the certificate
and hostname. Enable the [legacy OpenSSL configuration](data/openssl-legacy.cnf)
only for this generator process. Linux release archives include the file next
to the binary. The Docker image keeps it outside the data volume.

```sh
OPENSSL_CONF="$PWD/openssl-legacy.cnf" ./generator --config config.toml start
docker run --rm -v "$PWD/data:/app/data" -e OPENSSL_CONF=/app/openssl-legacy.cnf hitokoto/generator:latest
```

The generator uses native-tls for database connections. By default it leaves
OpenSSL's security level unchanged. The template sets `MinProtocol=TLSv1` and
`SECLEVEL=0`, weakening key and signature checks across the process. Never
install it system-wide. Remove the override after upgrading the server.
Git subprocesses always drop `OPENSSL_CONF`. Windows and macOS follow system
TLS policy and ignore this OpenSSL template.

### Commands

| Command                            | Purpose                                                                           |
| ---------------------------------- | --------------------------------------------------------------------------------- |
| `generator start`                  | Clone when data/init.lock is absent, then periodically sync, compare and publish. |
| `generator start --once`           | Run one round.                                                                    |
| `generator start --once --no-push` | Write bundle files without committing, tagging or pushing.                        |
| `generator clone`                  | Clone the configured branch.                                                      |
| `generator sync`                   | Fetch, hard-reset to the remote branch, and clean untracked files.                |
| `generator release`                | Commit existing bundle files, create an annotated tag, and push atomically.       |
| `generator version`                | Show version, build time, Git tag and compiler information.                       |

Global flags: `--config <PATH>` and `-D/--debug`. Exit codes: 0 success,
2 configuration/CLI, 3 database/conversion, 4 Git, 5 bundle/I/O.

**Use a dedicated checkout for the bundle repository:** synchronization
discards local changes. SIGINT and SIGTERM allow the current round to finish;
reaching the consecutive-failure limit exits so the deployment system can restart it.

## Quick start: Bundle parsers

Both parsers read stable protocol 1.0.x. They stream individual sentences,
read category metadata on demand, and verify available integrity metadata at
the end of each file. Treat yielded records as provisional until successful EOF.

### Rust

The default `fs` feature supports asynchronous local files; enable `http`
for asynchronous HTTP(S) sources. With default features disabled, the
sans-I/O decoding core and synchronous iterator are available.

Try the included local-directory example against a bundle snapshot:

```sh
cargo run --locked -p hitokoto-bundle-parser --example stream_dir -- ./snapshot d
```

See also [the HTTP example](crates/bundle-parser/examples/stream_url.rs).

### Node.js and Bun

The npm package is pure TypeScript with zero runtime dependencies; it supports
Node.js 24+ and Bun 1.4.5, including CommonJS consumers.

```sh
npm install @hitokoto/bundle-parser
```

```ts
import { openBundle } from "@hitokoto/bundle-parser";

const bundle = await openBundle({ dir: "./snapshot" });
for await (const sentence of bundle.sentences("d")) {
  console.log(sentence.hitokoto);
}
```

For remote bundles, fixed-version file URL templates, CommonJS and batch
examples, and integrity/error semantics, see the
[package README](packages/bundle-parser/README.md).

## Bundle protocol and Go compatibility

The generator emits protocol **1.0.1** on the next natural content release.
Every file record in version.json includes `sha256` (standard Base64 SHA-256) and
`size` (original JSON byte length), before HTTP content encoding. Existing
1.0.0 bundles remain readable. Adding integrity metadata alone does not
trigger a release.

- File names, field order, two-space indentation, Go HTML/Unicode escaping,
  RFC3339Nano category timestamps and the absence of a final newline are
  compatible with Go apart from the new version metadata.
- Category timestamp-only changes do not trigger a release. Sentences are
  compared as unordered multisets of complete records; length counts Unicode code points.
- Changed category timestamps and sentence files are refreshed correctly.
  Removed category files are retained; orphan sentence types still produce files.
- Each round fetches, prunes, resets and reloads from disk. Failed pushes can
  retry the same version on the next round; branch and tag are pushed atomically.
- File permissions, secret logging, initialization waits, failure handling
  and example environment-variable prefixes have been corrected.
- MySQL retains the server session's wall-clock time marked as UTC for Go
  compatibility; PostgreSQL category timestamps use TIMESTAMPTZ.
- Invalid database records fail the entire round with ID/field diagnostics,
  rather than publishing incomplete data. PostgreSQL support is new.

See the full [compatibility contract](docs/development/compat.md).
Before migrating a production deployment, shadow-test with a separate
read-only database and bundle repository; operators should validate the
results and decide when to switch over.

## Development

```sh
pnpm install --frozen-lockfile
cargo +nightly fmt --all --check
cargo clippy --workspace --all-targets --all-features
cargo test --workspace --all-features
pnpm lint:bindings
pnpm build:parser
pnpm lint:parser
pnpm test:parser
```

Follow the [development guides](docs/development/README.md). Protocol types
live in crates/bundle-schema; the generated TypeScript and JSON Schema under
bindings/ must not be edited by hand. The Go-compatibility golden fixtures
come from the public sentences-bundle v1.0.1392 tag.

## License

[Apache-2.0](LICENSE), the same license as the original Go implementation.
