# Testing

Put pure unit tests in the owning module; use integration tests for boundary contracts.
Use per-test temporary directories, in-memory databases or disposable service containers.
Do not read real configuration, connect to production, or synchronize through arbitrary sleeps.
Assert meaningful values and concrete errors. Reproduce bugs before fixing them.
Golden fixtures record byte-level Go compatibility, including escaping, field order and whitespace.
Verify bindings against fixtures and check generated files for drift.

## Commands

The default suite uses SQLite and temporary bare Git repositories and does
not access the network or production data. Run integration tests against
disposable MySQL 5.6, MySQL 8 and PostgreSQL instances only, using database name
hitokoto_test:

```sh
export HITOKOTO_TEST_MYSQL=mysql://root:fixture-only@127.0.0.1:3306/hitokoto_test
export HITOKOTO_TEST_POSTGRES=postgres://postgres@127.0.0.1:5432/hitokoto_test
cargo test -p hitokoto-sentence-generator --test mysql_timezone -- --ignored
cargo test -p hitokoto-sentence-generator --test store_sqlite -- --ignored
cargo test -p hitokoto-sentence-generator --test pipeline_e2e -- --ignored
```

The timezone probe changes the disposable MySQL global time zone to +08:00;
run it before the shared storage tests. Never run these tests against an
existing database. The CI workflow starts and tears down both service containers.

The external pipeline tests run the real generator binary in a temporary
directory, cloning a local bare Git repository, connecting to the disposable
database, and generating and comparing bundle bytes with no commit, tag, or
push. MySQL also exercises an identifier at the unsigned 32-bit limit.

On Linux, after the normal database tests, CI runs
`bash .github/scripts/test-mysql-tls.sh` with `MYSQL_CONTAINER` set to the
disposable MySQL 5.6 container ID and `HITOKOTO_TEST_MYSQL` set as above.
The script installs a temporary self-signed certificate and restarts that
container. MySQL 5.6.51 can negotiate TLS 1.2, so each test process uses a
copy of `data/openssl-legacy.cnf` restricted to TLS 1.0 or 1.1. The test
requires encryption and checks the server's session `Ssl_version`. Keep the
protocol restrictions out of the deployment template so newer TLS can win.

## Streaming parser conformance and heap checks

The byte fixtures in testdata/conformance are shared with Node engines.
Invalid JSON fixtures are intentional: do not format them. The parser
tests every split point on small fixtures and randomized chunk boundaries
on the published bundle. The dhat heap checks have independent test
executables; run them with --nocapture to report observed peaks.

Windows P2: M0 full-read d.json 1,581,086 B; M1 synchronous iterator
17,792 B (1.13% of M0); 40,000-row (16,040,001 B) M2 17,320 B, delta
472 B. The synchronous M1/M2 pair isolates parser memory from async
transport overhead; P3 measures the FsSource additionally.

Windows P3: M3 11,927 B; async fs M1 50,344 B. M4 HTTP identity
550,074 / 860,840 B (published / synthetic); gzip 330,472 / 165,984 B.
The original 512 KiB / 16 KiB delta targets exclude the adaptive HTTP/1
transport buffers in practice: hyper 1.13 caps its adaptive read strategy
at 417,792 B, and reqwest does not expose this setting. In-flight buffers
may overlap. The one-time revised identity M4 ceilings are 1280 KiB per response
and 832 KiB difference (two maximum transport buffers rounded up), allowing
bounded transport allocation without permitting whole-response buffering.
The gzip path has tighter independent ceilings of 640 KiB peak and
384 KiB difference, allowing adaptive buffering of compressed data.
Direct decoder comparison for the same d.json: gzip 93,862 B, Brotli
1,169,453 B (lgwin=22); HTTP requests therefore advertise only gzip.

After protocol 1.0.1 metadata fields were added, the Windows workspace-wide
M3 peak was 13,655 B, still below its 32 KiB budget. On Linux CI runs the
stream_dir example with GNU time -v as a non-threshold process RSS observation.
The escaped conformance vector intentionally contains CRLF and trailing JSON
whitespace; git diff --check reports them and they must not be normalized.

## P6 Node RSS gate

The original D1 <=50% of B0 and D3-D1 <=2 MiB criteria were revised with
maintainer approval: at D1's per-file size (largest ~822 KiB), Node's V8
nursery/JIT and Bun's allocator dominate incremental RSS. On WSL x64
Node 26.13.1, five fresh processes gave median baseline 52,308 KiB,
B0 D1 increment 15,456 KiB, J D1 10,452 KiB, J D3 13,688 KiB:
67.6% and +3,236 KiB, failing the original thresholds.

The approved gate now compares D3 J to D3 B0 (<=25%) and J D3-D1
(<=4 MiB). GNU time -v, five fresh children per case, median minus the
same runtime's package-import-only baseline; D1 ratio is reported but
not gated. No GC flags, forced GC, or retained consumer results.
D1 and D3 datasets are fetched from the fixed verified tag and expanded
deterministically during CI setup. Node24, Node26 and Bun all enforce the
same two assertions in test/memory.py.

WSL x64 exploratory remeasurement (KiB increments):

| Runtime      | B0 D1 |  J D1 |  B0 D3 |  J D3 | J/B0 D3 | J D3-D1 |
| ------------ | ----: | ----: | -----: | ----: | ------: | ------: |
| Node 24.22.3 | 13884 | 11220 | 124148 | 13284 |  10.70% |    2064 |
| Node 26.13.1 | 15988 | 10424 | 121200 | 13152 |  10.85% |    2728 |
| Bun 1.4.5    | 16204 | 27648 | 184140 | 30532 |  16.58% |    2884 |

All pass the revised criteria locally. CI uploads all samples and median
calculations as parser-rss-node24, parser-rss-node26 and parser-rss-bun.

GitHub Linux x64 [P6 CI run 47866885720](https://github.com/hitokoto-osc/sentence-generator/actions/runs/47866885720)
measured these five-process medians (KiB increments):

| Runtime      | B0 D1 |  J D1 |  B0 D3 |  J D3 | J/B0 D1 | J/B0 D3 | J D3-D1 |
| ------------ | ----: | ----: | -----: | ----: | ------: | ------: | ------: |
| Node 24.22.3 | 14012 | 11132 | 111868 | 13256 |  79.45% |  11.85% |    2124 |
| Node 26.13.1 | 16320 | 10436 | 108776 | 13216 |  63.95% |  12.15% |    2780 |
| Bun 1.4.5    | 16260 | 25120 | 169176 | 26920 | 154.49% |  15.91% |    1800 |

All three meet the revised D3 gates. The D1 ratio is intentionally reported
without gating; it illustrates the small-data runtime overhead. Artifacts
contain five individual measurements for each case.
