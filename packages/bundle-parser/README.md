# @hitokoto/bundle-parser

Pure TypeScript/ESM streaming parser for Hitokoto sentence bundles. Node.js
24+ and Bun 1.4.5 are supported; no native binaries, WASM or runtime dependencies.

CommonJS consumers on Node.js 24+ or Bun can load the same ESM implementation
with `const { openBundle } = require("@hitokoto/bundle-parser")`.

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
