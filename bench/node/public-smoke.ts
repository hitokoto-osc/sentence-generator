import { openBundle } from "../../packages/bundle-parser/src/index.ts";
const base =
  "https://cdn.jsdelivr.net/gh/hitokoto-osc/sentences-bundle@v1.0.1400/";
const bundle = await openBundle({ index: base + "version.json", files: base });
let count = 0;
for await (const _row of bundle.sentences("d")) count++;
if (count !== 2027) throw Error("published d.json count");
console.log(
  JSON.stringify({
    mode: "public-smoke",
    count,
    version: bundle.version.bundle_version,
  }),
);
