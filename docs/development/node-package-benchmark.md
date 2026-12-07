# Node parser engine benchmark (P5)

## Decision: pure TypeScript

The approved §5.4 rule starts with TS (J). The default production HTTP path is
gzip (D9); evaluate the RSS threshold on that path on both authoritative
architectures (decision confirmed by the topic owner). N-API and WASM pass the
portability gate and start within 20 ms of J, but do not meet the default-path
RSS or decode/E2E performance gate. Both architectures selected the JSON-return
bridges (N-json and W-json) over object-return bridges.

N-json **does** save more than 1 MiB on both machines for local files and
identity HTTP. This must not be overlooked: hitokoto-api's worker also rebuilds
from local snapshots. It costs RSS on gzip, and the time saved on local files or
identity is under 2%, not 50%. If local snapshots become the primary criterion,
N-API deserves reconsideration. The additional N-rs control consumes less RSS
on HTTP but is Linux/Node26 only, not a qualifying five-platform candidate;
its Rust HTTP payload is considerably larger than the transport-free addon.

| Node 26 D1, N-json minus J |   x64 | arm64 |
| -------------------------- | ----: | ----: |
| Local RSS (KiB)            | -2700 | -2112 |
| HTTP identity RSS (KiB)    | -3112 | -3900 |
| HTTP gzip RSS (KiB)        | +1732 | +3708 |
| Gzip median decode (ms)    |  +3.8 |  +0.6 |
| Redis full-sync savings    | 0.24% | 0.72% |

The maintainer confirmed pure TS for P6. The original native prototypes and
manual benchmark implementation are preserved in the historical commit identified below;
P6 removes them from the final tree and keeps the measured results here.

## Reproducible method and provenance

[Benchmark workflow run 47859560308](https://github.com/hitokoto-osc/sentence-generator/actions/runs/47859560308),
commit `9c795363bee5948e4ea5cc4281bbd425bd0217a8`. Raw JSON Lines artifacts:
`bench-ubuntu-latest`, `bench-ubuntu-24.04-arm`, and
`smoke-ubuntu-latest`, `smoke-ubuntu-24.04-arm`, `smoke-macos-15-intel`,
`smoke-macos-15`, `smoke-windows-latest`. The temporary push trigger
was scoped to the implementation branch and removed after this run;
the workflow is manual only in the final PR.

- D1: all 12 v1.0.1400 sentence files, 4,391,816 bytes / 11,308 rows.
  D2: d.json, 822,017 bytes / 2,027 rows. D3: 20 deterministic copies
  with unique id/uuid per copy, 89,103,123 bytes / 226,160 rows.
- Source files are downloaded from the fixed tag and verified against the
  jsDelivr data API. The local HTTP server serves precomputed identity/gzip;
  server allocations and public-network timing are excluded from client RSS.
  Both hosts also passed a fixed-tag public d.json smoke (2,027 rows).
- Cold: hyperfine, 3 warmups, 30 processes; median minus empty process.
  Decode: one warmup and ten measured iterations; median/p95 and first-row
  latency. RSS: GNU time -v fresh process minus same runtime's empty process.
  D3 is reserved for RSS, not warm timing; memoryUsage peaks are recorded
  in JSONL as reference only (Bun and V8 semantics differ).
- B0 loads each entire category as JSON.parse; J, N and W yield incrementally.
  N-rs reads through reqwest and one Rust bundle/client, returning 64-row
  batches. For the Redis information item, each row awaits two pipelined
  commands (SET and ZADD) against isolated Redis 7, with namespaced keys.
- The prototypes are private and not npm packages yet. Installation payload
  below means uncompressed source/native/wasm artifacts, excluding packaging
  metadata and shared adapter code; no package is published.

To reproduce the historical native matrix, use commit `9c795363` and run
`python bench/node/build.py --http`, `node bench/node/fetch-dataset.ts`,
and `python bench/node/benchmark.py` on Linux (Node 24 and 26 paths in
NODE24/NODE26, Bun 1.4.5, GNU time, hyperfine, disposable Redis 7 on 16379).
`python bench/node/smoke.py` tests the compiled binaries outside the checkout.
The final manual workflow measures B0 and the productized TS package only.
Unknown fields are preserved by TS and ignored by Rust; duplicate JSON keys
are unspecified. Rows are provisional until the file is exhausted.

## Conformance and compiled portability

All Node 24, Node 26 and Bun 1.4.5 candidate variants pass every split of
the shared vectors on x64 and arm64. All D1 differential sequences match
B0, including property order. SHA-256 of concatenated JSON.stringify rows
with newline delimiters:
`312a0659863926323b447a1af71dfafb8dd098f5bcf61fb8757c4c2f5527c449`.

| Target           | J    | N-obj | N-json | W-obj | W-json |
| ---------------- | ---- | ----- | ------ | ----- | ------ |
| macos-15         | pass | pass  | pass   | pass  | pass   |
| macos-15-intel   | pass | pass  | pass   | pass  | pass   |
| ubuntu-24.04-arm | pass | pass  | pass   | pass  | pass   |
| ubuntu-latest    | pass | pass  | pass   | pass  | pass   |
| windows-latest   | pass | pass  | pass   | pass  | pass   |

Bun's static direct import of a .node file works in the compiled binaries,
as does `with { type: "file" }` and wasm-bindgen web/initSync. No adjacent
node_modules, .node or .wasm file was present in the fresh execution directory.
This verifies the explicit prototype adapter, **not** the generic generated
napi-rs platform-package loader (still a P6 question if N-API is selected).

## Payload sizes and cold startup

Bytes are from the actual artifacts; compiled increments are relative to the
empty binary. WASM initial linear memory is 1,114,112 B on both hosts. The
Rust HTTP addon is a control, not part of the normal N-API package.

| Payload (B)                   |       x64 |     arm64 |
| ----------------------------- | --------: | --------: |
| TS source                     |     9,385 |     9,385 |
| N-API addon                   |   947,320 |   959,056 |
| Rust HTTP addon               | 7,953,344 | 7,002,360 |
| WASM core                     |   188,548 |   188,670 |
| WASM JS glue                  |    10,829 |    10,829 |
| Bun compiled B0 increment     |    12,288 |         0 |
| Bun compiled J increment      |    12,288 |         0 |
| Bun compiled N-json increment |   962,560 |   917,504 |
| Bun compiled W-json increment |   212,992 |   196,608 |

## Preliminary object vs JSON selection (Node 26, local D1)

| Variant | x64 median / p95 ms | arm64 median / p95 ms |
| ------- | ------------------: | --------------------: |
| J       |         68.5 / 75.6 |           42.9 / 47.0 |
| N-obj   |       121.2 / 126.4 |           70.2 / 72.6 |
| N-json  |         71.6 / 81.6 |           42.1 / 46.6 |
| W-obj   |       109.3 / 117.6 |           61.0 / 64.5 |
| W-json  |        96.4 / 117.8 |           54.2 / 56.2 |

## Full matrix: D1 decode / first row / throughput; D1–D3 RSS

RSS entries are KiB increments vs the runtime's empty process, not absolute RSS. Cold entries are median ms increments. Each row's decode and latency metrics are D1. Full sample peaks and raw cold runs are in the JSONL.

### x64 (ubuntu-latest)

Runtimes: bun 1.4.5, node 24.22.3, node 26.13.1. CPU: Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz.

| Runtime  | Transport | Engine | First ms | Decode med / p95 ms |  MB/s |   RSS D1 / D2 / D3 KiB | Cold ms |
| -------- | --------- | ------ | -------: | ------------------: | ----: | ---------------------: | ------: |
| node24   | fs        | B0     |      2.2 |         24.6 / 30.5 | 178.9 | 45720 / 40604 / 257552 |    79.1 |
| node24   | fs        | J      |      0.6 |         66.3 / 70.4 |  66.3 |  44796 / 42776 / 46440 |    79.4 |
| node24   | fs        | N-json |      0.7 |         74.5 / 82.0 |  58.9 |  43008 / 41728 / 48540 |    94.9 |
| node24   | fs        | W-json |      0.8 |        99.4 / 105.5 |  44.2 |  46528 / 44572 / 50432 |    79.3 |
| node24   | identity  | B0     |      3.7 |         37.2 / 44.7 | 118.1 | 77508 / 70136 / 314056 |    79.1 |
| node24   | identity  | J      |      1.4 |         69.9 / 73.7 |  62.8 |  71132 / 71500 / 75036 |    79.4 |
| node24   | identity  | N-json |      1.3 |         75.6 / 80.3 |  58.1 |  72708 / 70940 / 77000 |    94.9 |
| node24   | identity  | W-json |      1.4 |       100.2 / 107.7 |  43.8 |  73084 / 72688 / 78372 |    79.3 |
| node24   | gzip      | B0     |      5.7 |         52.9 / 59.5 |  83.0 | 76464 / 70044 / 349748 |    79.1 |
| node24   | gzip      | J      |      1.7 |         80.0 / 86.8 |  54.9 |  71272 / 70852 / 80304 |    79.4 |
| node24   | gzip      | N-json |      1.6 |         86.9 / 96.3 |  50.5 |  70136 / 70588 / 81440 |    94.9 |
| node24   | gzip      | W-json |      1.9 |       113.7 / 130.7 |  38.6 |  72396 / 72524 / 80836 |    79.3 |
| node26   | fs        | B0     |      1.8 |         21.0 / 30.7 | 209.0 | 52272 / 42684 / 211304 |    76.5 |
| node26   | fs        | J      |      0.7 |         69.3 / 75.6 |  63.4 |  46204 / 45272 / 47676 |    74.7 |
| node26   | fs        | N-json |      0.6 |         68.5 / 79.6 |  64.1 |  43504 / 42396 / 49656 |    75.4 |
| node26   | fs        | W-json |      0.8 |        94.9 / 102.8 |  46.3 |  46600 / 44984 / 51836 |    76.2 |
| node26   | identity  | B0     |      3.0 |         31.1 / 36.8 | 141.1 | 73532 / 61860 / 289112 |    76.5 |
| node26   | identity  | J      |      1.4 |         75.0 / 84.2 |  58.6 |  66848 / 62132 / 69816 |    74.7 |
| node26   | identity  | N-json |      1.4 |         74.3 / 81.1 |  59.1 |  63736 / 57980 / 70764 |    75.4 |
| node26   | identity  | W-json |      1.4 |       100.1 / 105.0 |  43.9 |  68148 / 62440 / 73852 |    76.2 |
| node26   | identity  | N-rs   |      3.3 |         71.5 / 73.8 |  61.4 |  49744 / 46088 / 59364 |    75.7 |
| node26   | gzip      | B0     |      5.1 |         49.3 / 56.7 |  89.1 | 70180 / 62408 / 283736 |    76.5 |
| node26   | gzip      | J      |      1.6 |         81.5 / 89.6 |  53.9 |  61620 / 62204 / 75260 |    74.7 |
| node26   | gzip      | N-json |      1.7 |         85.3 / 92.1 |  51.5 |  63352 / 58520 / 71328 |    75.4 |
| node26   | gzip      | W-json |      1.8 |       106.8 / 121.8 |  41.1 |  66364 / 62204 / 74420 |    76.2 |
| node26   | gzip      | N-rs   |      3.3 |         83.0 / 84.5 |  52.9 |  48284 / 46128 / 58156 |    75.7 |
| bun      | fs        | B0     |      2.1 |         18.2 / 22.4 | 240.8 | 67580 / 46784 / 251308 |    20.7 |
| bun      | fs        | J      |      0.6 |         53.7 / 60.6 |  81.8 |  65580 / 55784 / 69404 |    20.5 |
| bun      | fs        | N-json |      0.7 |         67.4 / 78.2 |  65.2 |  66152 / 53564 / 69740 |    21.0 |
| bun      | fs        | W-json |      0.8 |       114.7 / 146.4 |  38.3 |  78212 / 71004 / 76872 |    24.4 |
| bun      | identity  | B0     |      2.4 |         21.3 / 26.2 | 206.1 | 67292 / 48004 / 248300 |    20.7 |
| bun      | identity  | J      |      0.8 |         49.8 / 57.9 |  88.1 |  71936 / 57112 / 82528 |    20.5 |
| bun      | identity  | N-json |      0.8 |         64.3 / 72.3 |  68.3 |  72200 / 54352 / 86648 |    21.0 |
| bun      | identity  | W-json |      1.1 |       110.6 / 117.8 |  39.7 |  81644 / 71824 / 85980 |    24.4 |
| bun      | gzip      | B0     |      3.3 |         26.5 / 34.4 | 165.7 | 67820 / 49860 / 239496 |    20.7 |
| bun      | gzip      | J      |      1.2 |         53.0 / 57.7 |  82.9 |  71256 / 57336 / 81504 |    20.5 |
| bun      | gzip      | N-json |      1.3 |         67.2 / 72.9 |  65.4 |  69360 / 54872 / 87548 |    21.0 |
| bun      | gzip      | W-json |      1.6 |       114.3 / 117.8 |  38.4 |  85464 / 73148 / 87712 |    24.4 |
| compiled | fs        | B0     |      2.5 |         19.2 / 41.4 | 229.1 | 43124 / 24820 / 245356 |    19.2 |
| compiled | fs        | J      |      0.6 |         56.0 / 67.2 |  78.5 |  44696 / 34144 / 45804 |    15.7 |
| compiled | fs        | N-json |      0.6 |         67.6 / 73.2 |  65.0 |  44216 / 33620 / 48672 |    16.7 |
| compiled | fs        | W-json |      0.8 |       114.0 / 126.2 |  38.5 |  56000 / 49636 / 53732 |    18.7 |
| compiled | identity  | B0     |      2.8 |         25.9 / 32.2 | 169.9 | 46476 / 24600 / 248972 |    19.2 |
| compiled | identity  | J      |      0.8 |         50.5 / 53.9 |  87.0 |  50008 / 35384 / 60260 |    15.7 |
| compiled | identity  | N-json |      0.8 |         65.3 / 72.4 |  67.3 |  49300 / 32732 / 67224 |    16.7 |
| compiled | identity  | W-json |      1.0 |       111.9 / 116.5 |  39.3 |  60368 / 49048 / 63624 |    18.7 |
| compiled | gzip      | B0     |      3.9 |         30.1 / 43.2 | 145.9 | 44732 / 27268 / 240684 |    19.2 |
| compiled | gzip      | J      |      1.2 |         53.6 / 58.3 |  82.0 |  46576 / 34712 / 60700 |    15.7 |
| compiled | gzip      | N-json |      1.3 |         69.0 / 75.1 |  63.7 |  47384 / 34460 / 63236 |    16.7 |
| compiled | gzip      | W-json |      1.5 |       114.3 / 121.4 |  38.4 |  60412 / 49864 / 64324 |    18.7 |

Empty process RSS / cold median: node24 42852 KiB / 21.31 ms, node26 43144 KiB / 21.21 ms, bun 5644 KiB / 1.58 ms, compiled 25688 KiB / 4.20 ms.

### arm64 (ubuntu-24.04-arm)

Runtimes: bun 1.4.5, node 24.22.3, node 26.13.1. CPU: unknown.

| Runtime  | Transport | Engine | First ms | Decode med / p95 ms |  MB/s |   RSS D1 / D2 / D3 KiB | Cold ms |
| -------- | --------- | ------ | -------: | ------------------: | ----: | ---------------------: | ------: |
| node24   | fs        | B0     |      1.5 |         16.5 / 19.1 | 266.8 | 50400 / 45804 / 213824 |    54.2 |
| node24   | fs        | J      |      0.3 |         40.7 / 43.0 | 107.9 |  45888 / 45704 / 47576 |    54.4 |
| node24   | fs        | N-json |      0.4 |         43.7 / 47.1 | 100.5 |  44412 / 43516 / 47072 |    55.5 |
| node24   | fs        | W-json |      0.4 |         58.9 / 60.4 |  74.6 |  47936 / 47344 / 47928 |    55.3 |
| node24   | identity  | B0     |      2.0 |         21.3 / 25.5 | 206.6 | 82684 / 80888 / 328852 |    54.2 |
| node24   | identity  | J      |      0.7 |         44.4 / 46.2 |  99.0 |  82492 / 81968 / 82236 |    54.4 |
| node24   | identity  | N-json |      0.7 |         44.7 / 47.2 |  98.3 |  82048 / 81724 / 81532 |    55.5 |
| node24   | identity  | W-json |      0.7 |         60.7 / 62.5 |  72.4 |  79936 / 81852 / 82620 |    55.3 |
| node24   | gzip      | B0     |      3.6 |         33.1 / 38.6 | 132.5 | 82644 / 83936 / 356908 |    54.2 |
| node24   | gzip      | J      |      0.9 |         47.8 / 50.9 |  91.8 |  79936 / 81856 / 82364 |    54.4 |
| node24   | gzip      | N-json |      0.8 |         49.3 / 52.5 |  89.0 |  79436 / 81024 / 81856 |    55.5 |
| node24   | gzip      | W-json |      0.9 |         65.4 / 67.0 |  67.2 |  80960 / 79544 / 83004 |    55.3 |
| node26   | fs        | B0     |      1.2 |         13.8 / 17.3 | 318.1 | 56264 / 47296 / 224892 |    51.8 |
| node26   | fs        | J      |      0.3 |         42.7 / 45.5 | 102.8 |  47548 / 47416 / 49472 |    51.2 |
| node26   | fs        | N-json |      0.3 |         42.4 / 46.0 | 103.6 |  45436 / 46084 / 50000 |    51.3 |
| node26   | fs        | W-json |      0.4 |         53.8 / 56.0 |  81.6 |  48648 / 49284 / 52416 |    51.8 |
| node26   | identity  | B0     |      1.6 |         19.0 / 22.9 | 230.6 | 76964 / 63212 / 279800 |    51.8 |
| node26   | identity  | J      |      0.7 |         44.4 / 46.8 |  99.0 |  69208 / 64368 / 66632 |    51.2 |
| node26   | identity  | N-json |      0.7 |         44.2 / 46.1 |  99.3 |  65308 / 62000 / 65140 |    51.3 |
| node26   | identity  | W-json |      0.7 |         57.0 / 59.1 |  77.1 |  68832 / 65392 / 65908 |    51.8 |
| node26   | identity  | N-rs   |      2.0 |         44.0 / 47.3 |  99.9 |  52172 / 47424 / 58432 |    51.6 |
| node26   | gzip      | B0     |      3.0 |         28.4 / 34.3 | 154.9 | 66812 / 66556 / 293004 |    51.8 |
| node26   | gzip      | J      |      0.8 |         47.7 / 51.9 |  92.1 |  61808 / 65196 / 69288 |    51.2 |
| node26   | gzip      | N-json |      0.8 |         48.3 / 51.7 |  91.0 |  65516 / 61556 / 66140 |    51.3 |
| node26   | gzip      | W-json |      0.9 |         60.2 / 64.5 |  72.9 |  66312 / 65840 / 69120 |    51.8 |
| node26   | gzip      | N-rs   |      2.2 |         51.8 / 54.9 |  84.9 |  49608 / 47304 / 60588 |    51.6 |
| bun      | fs        | B0     |      1.3 |         13.0 / 16.2 | 336.8 | 64484 / 43160 / 246824 |    11.1 |
| bun      | fs        | J      |      0.3 |         32.6 / 36.3 | 134.8 |  66276 / 52692 / 69980 |    11.1 |
| bun      | fs        | N-json |      0.3 |         39.3 / 41.7 | 111.7 |  64716 / 50716 / 70052 |    11.6 |
| bun      | fs        | W-json |      0.4 |         61.1 / 63.8 |  71.8 |  78604 / 68492 / 80544 |    13.6 |
| bun      | identity  | B0     |      1.4 |         14.0 / 16.9 | 313.6 | 66956 / 44788 / 292808 |    11.1 |
| bun      | identity  | J      |      0.4 |         32.3 / 33.1 | 135.8 |  71436 / 54700 / 82400 |    11.1 |
| bun      | identity  | N-json |      0.4 |         38.0 / 39.3 | 115.6 |  67812 / 52244 / 85776 |    11.6 |
| bun      | identity  | W-json |      0.5 |         60.5 / 61.9 |  72.6 |  87800 / 70136 / 93772 |    13.6 |
| bun      | gzip      | B0     |      2.2 |         18.8 / 20.1 | 233.6 | 68068 / 46856 / 297612 |    11.1 |
| bun      | gzip      | J      |      0.7 |         35.9 / 36.7 | 122.2 |  69900 / 54240 / 86240 |    11.1 |
| bun      | gzip      | N-json |      0.7 |         40.5 / 41.5 | 108.5 |  68760 / 53284 / 89960 |    11.6 |
| bun      | gzip      | W-json |      0.9 |         63.1 / 64.2 |  69.6 |  86540 / 71308 / 89736 |    13.6 |
| compiled | fs        | B0     |      1.3 |         12.8 / 20.3 | 344.0 | 42964 / 22728 / 215372 |     9.1 |
| compiled | fs        | J      |      0.3 |         32.3 / 34.1 | 135.9 |  46412 / 34820 / 48476 |     8.8 |
| compiled | fs        | N-json |      0.3 |         39.2 / 41.1 | 112.1 |  45252 / 31792 / 50188 |     9.2 |
| compiled | fs        | W-json |      0.4 |         62.0 / 64.1 |  70.8 |  62936 / 50916 / 63056 |    10.7 |
| compiled | identity  | B0     |      1.6 |         15.1 / 17.0 | 291.0 | 48136 / 25604 / 242828 |     9.1 |
| compiled | identity  | J      |      0.4 |         31.3 / 33.0 | 140.5 |  50640 / 34548 / 62900 |     8.8 |
| compiled | identity  | N-json |      0.3 |         37.9 / 39.1 | 116.0 |  50512 / 32740 / 63496 |     9.2 |
| compiled | identity  | W-json |      0.5 |         60.5 / 61.7 |  72.6 |  67028 / 48804 / 73224 |    10.7 |
| compiled | gzip      | B0     |      2.3 |         18.7 / 21.8 | 235.1 | 48188 / 26472 / 279720 |     9.1 |
| compiled | gzip      | J      |      0.7 |         34.2 / 34.9 | 128.5 |  50256 / 33468 / 69288 |     8.8 |
| compiled | gzip      | N-json |      0.7 |         41.2 / 42.4 | 106.6 |  48176 / 32980 / 69240 |     9.2 |
| compiled | gzip      | W-json |      0.9 |         63.0 / 65.4 |  69.7 |  66164 / 51792 / 70392 |    10.7 |

Empty process RSS / cold median: node24 41932 KiB / 13.06 ms, node26 41368 KiB / 12.73 ms, bun 4364 KiB / 0.74 ms, compiled 21768 KiB / 1.99 ms.

## Redis end-to-end (D1 gzip, Node 26)

| Engine | x64 ms | arm64 ms |
| ------ | -----: | -------: |
| B0     | 1888.8 |   1061.1 |
| J      | 1941.8 |   1077.0 |
| N-json | 1937.1 |   1069.2 |

The two awaited Redis commands per row dominate total time. On gzip, J's
decode-only median is 81.5/47.7 ms, approximately 4.2%/4.4% of its total
sync time. Reducing decode time alone cannot save 10% of the total here.
Peak RSS growth D1→D3 on J is much smaller than B0 for every runtime;
the remaining process/GC/transport variance is visible in the full matrix.

The parser's isolated Rust heap checks separately show 17,792 B synchronous
M1 and 17,320 B M2 (16,040,001 B synthetic), vs 1,581,086 B full read.
See testing.md for async fs and gzip/identity transport budgets, and for
the Brotli comparison.

## P6 package RSS regression gate (separate from historical P5 matrix)

The product package is precompiled ESM, so the P6 baseline is a child
which imports the package but does not decode. The original D1 <=50% and
D3-D1 <=2 MiB gates were not achievable reliably by process RSS even without
retaining rows: WSL Node26 increments 15,456 KiB (B0 D1), 10,452 KiB (J D1)
and 13,688 KiB (J D3) on first five-process measurement. The maintainer
approved D3 J/B0 <=25% and J D3-D1 <=4 MiB instead, specifically to distinguish
whole-file materialization from constant runtime noise. See testing.md
for five-sample local measurements and CI gate. P5's empty-process baseline
and timing records above remain unchanged; do not compare their absolute
increments directly to P6's package-import baseline.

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

The published-package candidate (still unpublished) also passed npm pack
dry-run and offline consumer installation/declaration checks. Local pack:
16 files, 12,755 B tarball, 46,471 B unpacked. Unlike the P5 prototype sizes,
this includes generated TS declarations, five JSON schemas, README and license.
