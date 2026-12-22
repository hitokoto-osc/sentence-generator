<h1 align="center">@hitokoto/bundle-parser</h1>

<p align="center">Low-memory streaming parser for Hitokoto sentence bundles.</p>

<div align="center">

[![npm](https://img.shields.io/npm/v/@hitokoto/bundle-parser)](https://www.npmjs.com/package/@hitokoto/bundle-parser)
[![CI](https://github.com/hitokoto-osc/sentence-generator/actions/workflows/ci.yml/badge.svg)](https://github.com/hitokoto-osc/sentence-generator/actions/workflows/ci.yml)
[![License](https://img.shields.io/badge/license-Apache--2.0-blue)](https://github.com/hitokoto-osc/sentence-generator/blob/master/LICENSE)

[npm](https://www.npmjs.com/package/@hitokoto/bundle-parser) ·
[Hitokoto Sentence Generator](https://github.com/hitokoto-osc/sentence-generator/blob/master/README.md)

</div>

---

Pure TypeScript/ESM streaming parser for Hitokoto sentence bundles. Node.js
24+, Bun 1.4.5, and modern browsers (via `"browser"` conditional export or
`@hitokoto/bundle-parser/browser`) are supported; no native binaries, WASM,
or runtime dependencies.

## Installation

```sh
npm install @hitokoto/bundle-parser
```

## Usage

### ESM

```ts
import { openBundle, ParseError } from "@hitokoto/bundle-parser";
import type { Sentence, VersionData } from "@hitokoto/bundle-parser/types";

const bundle = await openBundle({
  index:
    "https://cdn.jsdelivr.net/gh/hitokoto-osc/sentences-bundle@v1.0.1400/version.json",
  files:
    "https://cdn.jsdelivr.net/gh/hitokoto-osc/sentences-bundle@v{bundle_version}/",
});
// Or: await openBundle({ dir: "./snapshot" });
console.log(bundle.version);
console.log(await bundle.categories());
for await (const row of bundle.sentences("a")) {
  // Consume each sentence; do not collect unless you want the whole category.
  console.log(row.id);
}
for await (const rows of bundle.sentences("a", { batch: 64 })) {
  // At most 64 records per yielded batch; a final partial batch is possible.
}
```

### Browser & Custom Sources

Bundlers and ESM CDNs (such as Vite, Astro, `esm.run`, and `esm.sh`) resolve
`@hitokoto/bundle-parser` to the zero-Node browser entry automatically via the
`"browser"` export condition. You can also import
`@hitokoto/bundle-parser/browser` explicitly in browsers, Web Workers, or edge
runtimes:

```ts
import { openBundle } from "@hitokoto/bundle-parser/browser";

// Remote HTTP(S) bundle (requires CORS on the target host)
const remote = await openBundle({
  index: "https://sentences-bundle.hitokoto.cn/version.json",
  files:
    "https://cdn.jsdelivr.net/gh/hitokoto-osc/sentences-bundle@v{bundle_version}/",
});

// Or supply a custom streaming byte source (e.g. local File / ReadableStream)
const local = await openBundle({
  source: {
    open(location) {
      const path = location.kind === "index" ? "version.json" : location.path;
      const file = selectedFiles.get(path);
      if (!file) throw new Error(`Missing ${path}`);
      return file.stream();
    },
  },
});
```

### CommonJS

Node.js 24+ and Bun can load the same ESM implementation with `require`:

```js
const { openBundle } = require("@hitokoto/bundle-parser");

async function main() {
  const bundle = await openBundle({ dir: "./snapshot" });
  for await (const sentence of bundle.sentences("d")) {
    console.log(sentence.hitokoto);
  }
}

main().catch((error) => {
  console.error(error);
  process.exitCode = 1;
});
```

## Streaming and integrity

`openBundle` reads only the small index. `categories()` reads the category
metadata on demand. Each `sentences(key)` opens a new stream; no sentence
caching, automatic retries, or disk mutation. Process categories sequentially
to keep memory bounded. The stream reads the indexed path rather than guessing
from the category key. For fresh remote indexes, use a fixed-version files
template to prevent mixing independently cached releases.

Protocol versions 1.0.x are supported; newer protocol minors/majors and
prereleases are rejected. Limits default to 16 KiB read chunks, 64 KiB per
sentence and 1 MiB for each index, configurable via `chunkSize`,
`elementLimit`, and `indexLimit`. HTTP uses gzip, no automatic retry and a
configurable whole-request `timeoutMs` (default 30 seconds). URLs containing
userinfo and invalid relative record paths are rejected. Integers in small
indexes must be representable as safe JavaScript numbers.

**Integrity is checked at EOF.** If an index record contains SHA-256 (standard
base64) or size, the parser verifies the original decompressed file bytes.
A caller may also provide `expected: { sha256, size }` to `categories()`
or `sentences()`; if explicit values conflict with index metadata, parsing
rejects them. Previously yielded rows/batches are provisional until the
iterator ends successfully. A transactional consumer must only commit after
successful EOF (for example, populate an inactive slot and switch it after
the stream finishes). Breaking early does not verify the rest of the file.

Errors are `ParseError` with a stable `code` such as `IntegrityMismatch`,
`UnsupportedProtocol`, `HttpStatus`, `TypeMismatch` or `ElementTooLarge`.
Do not depend on error messages for control flow. Unknown fields in sentence
objects are preserved by TS and ignored by Rust; they are not declared in
the shared type. Duplicate JSON keys are unspecified.

Types are generated from the Rust bundle-schema crate and re-exported from
the main entry or `@hitokoto/bundle-parser/types`. JSON schemas are accessible
at `@hitokoto/bundle-parser/json-schema/sentence.schema.json` (and category,
categories, sentences, version schemas). Import JSON with the runtime's JSON
import attribute or resolve its path with `import.meta.resolve`.

Apache-2.0.
