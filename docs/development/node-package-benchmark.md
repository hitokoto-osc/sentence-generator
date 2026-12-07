# Node parser engine benchmark (P5)

The prototypes are deliberately private and do not publish a package. The
TS engine and both Rust bridges use the same conformance vectors. The
standalone native manifests isolate prototype dependencies from the generator.

Run `python bench/node/build.py --http`, `node bench/node/fetch-dataset.ts`,
and `python bench/node/benchmark.py` on Linux (Node 24 and 26 paths in NODE24
and NODE26; Bun 1.4.5, GNU time, hyperfine and disposable Redis 7 on 16379).
`python bench/node/smoke.py` tests the compiled binaries outside the checkout.
The dataset uses fixed v1.0.1400 with every source file hash verified.
Unknown fields are preserved by TS and ignored by Rust. Duplicate JSON keys
are unspecified. Yielded rows are provisional until the file is exhausted.

## Results

Authoritative x64/arm64 results and the five-platform compile matrix are
pending the benchmark workflow. No production engine is selected until the
criteria in the approved P5 plan have been applied to these results.
