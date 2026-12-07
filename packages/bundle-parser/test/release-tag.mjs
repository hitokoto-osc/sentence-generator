import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { spawnSync } from "node:child_process";
import { fileURLToPath } from "node:url";
const root = new URL("../../../", import.meta.url);
const manifest = JSON.parse(
  readFileSync(new URL("../package.json", import.meta.url), "utf8"),
);
const tag = "bundle-parser-js-v" + manifest.version;
const patterns = [
  ["release.yml", /^\s*- ["']?(v\*)["']?\s*$/m],
  [
    "release-bundle-parser-js.yml",
    /^\s*- ["']?(bundle-parser-js-v\*)["']?\s*$/m,
  ],
];
for (const [workflow, pattern] of patterns)
  assert.match(
    readFileSync(new URL(".github/workflows/" + workflow, root), "utf8"),
    pattern,
  );
assert.equal(tag.startsWith("v"), false);
assert.ok(tag.startsWith("bundle-parser-js-v"));
const script = new URL("../scripts/check-release.mjs", import.meta.url);
for (const [actual, ok] of [
  [tag, true],
  ["v" + manifest.version, false],
  ["bundle-parser-js-v999.0.0", false],
]) {
  const result = spawnSync(process.execPath, [fileURLToPath(script), actual], {
    stdio: "pipe",
  });
  assert.equal(result.status === 0, ok, actual);
}
console.log(
  "Generator v* and parser bundle-parser-js-v* tag simulation passed",
);
