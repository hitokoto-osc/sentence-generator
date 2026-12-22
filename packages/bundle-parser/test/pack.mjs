import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { mkdtempSync, readFileSync, writeFileSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join, dirname } from "node:path";
import { fileURLToPath } from "node:url";
const pkg = fileURLToPath(new URL("../", import.meta.url));
const root = fileURLToPath(new URL("../../../", import.meta.url));
const binding = readFileSync(join(root, "bindings/typescript/bundle.ts"));
assert.deepEqual(readFileSync(join(pkg, "src/types.ts")), binding);
assert.deepEqual(readFileSync(join(pkg, "dist/types.d.ts")), binding);
for (const name of [
  "categories",
  "category",
  "sentence",
  "sentences",
  "version",
]) {
  const file = name + ".schema.json";
  assert.deepEqual(
    readFileSync(join(pkg, "dist/json-schema", file)),
    readFileSync(join(root, "bindings/json-schema", file)),
  );
}
const run = (args, cwd) =>
  process.platform === "win32"
    ? execFileSync(
        process.execPath,
        [
          join(dirname(process.execPath), "node_modules/npm/bin/npm-cli.js"),
          ...args,
        ],
        { cwd, encoding: "utf8" },
      )
    : execFileSync("npm", args, { cwd, encoding: "utf8" });
const [pack] = JSON.parse(
  run(["pack", "--dry-run", "--json", "--ignore-scripts"], pkg),
);
const files = pack.files.map((f) => f.path);
for (const file of [
  "package.json",
  "README.md",
  "LICENSE",
  "dist/index.js",
  "dist/index.d.ts",
  "dist/browser.js",
  "dist/browser.d.ts",
  "dist/core.js",
  "dist/core.d.ts",
  "dist/sha256.js",
  "dist/sha256.d.ts",
  "dist/types.js",
  "dist/types.d.ts",
  "dist/engine.js",
  "dist/error.js",
  ...["categories", "category", "sentence", "sentences", "version"].map(
    (x) => "dist/json-schema/" + x + ".schema.json",
  ),
])
  assert.ok(files.includes(file), file);
assert.ok(
  files.every(
    (f) =>
      f.startsWith("dist/") ||
      ["package.json", "README.md", "LICENSE"].includes(f),
  ),
  files.join(", "),
);
const temp = mkdtempSync(join(tmpdir(), "bundle-parser-pack-"));
try {
  const tarball = run(
    ["pack", "--ignore-scripts", "--pack-destination", temp],
    pkg,
  )
    .trim()
    .split(/\r?\n/)
    .at(-1);
  writeFileSync(
    join(temp, "package.json"),
    JSON.stringify({ private: true, type: "module" }),
  );
  run(
    [
      "install",
      "--offline",
      "--no-audit",
      "--no-fund",
      "--no-package-lock",
      "--ignore-scripts",
      join(temp, tarball),
    ],
    temp,
  );
  writeFileSync(
    join(temp, "consumer.mjs"),
    `import {openBundle, ParseError} from "@hitokoto/bundle-parser";
import {openBundle as openBrowserBundle, JsDecoder} from "@hitokoto/bundle-parser/browser";
import "@hitokoto/bundle-parser/types";
import schema from "@hitokoto/bundle-parser/json-schema/sentence.schema.json" with {type:"json"};
if(typeof openBundle!=="function" || typeof openBrowserBundle!=="function" || typeof JsDecoder!=="function" || typeof ParseError!=="function" || !schema.$schema) throw Error("invalid package exports");`,
  );
  execFileSync(process.execPath, [join(temp, "consumer.mjs")], {
    cwd: temp,
    stdio: "inherit",
  });
  writeFileSync(
    join(temp, "consumer.cjs"),
    `const {openBundle, ParseError}=require("@hitokoto/bundle-parser");
const browser=require("@hitokoto/bundle-parser/browser");
const types=require("@hitokoto/bundle-parser/types");
if(typeof openBundle!=="function" || typeof browser.openBundle!=="function" || typeof ParseError!=="function" || typeof types!=="object") throw Error("invalid CommonJS exports");`,
  );
  execFileSync(process.execPath, [join(temp, "consumer.cjs")], {
    cwd: temp,
    stdio: "inherit",
  });
  writeFileSync(
    join(temp, "consumer.ts"),
    `import {openBundle} from "@hitokoto/bundle-parser";
import {openBundle as openBrowserBundle, type CustomSource} from "@hitokoto/bundle-parser/browser";
import type {Sentence,VersionData} from "@hitokoto/bundle-parser/types";
async function check(custom: CustomSource){ const bundle=await openBundle({dir:"."}); const v:VersionData=bundle.version;
for await(const row of bundle.sentences("a")) { const s:Sentence=row; }
for await(const batch of bundle.sentences("a",{batch:10})) { const rows:Sentence[]=batch; }
const b2=await openBrowserBundle({source:custom}); const v2:VersionData=b2.version; void v; void v2; }`,
  );
  execFileSync(
    process.execPath,
    [
      join(root, "node_modules/typescript/bin/tsc"),
      "--strict",
      "--noEmit",
      "--target",
      "ES2024",
      "--module",
      "NodeNext",
      join(temp, "consumer.ts"),
    ],
    { cwd: temp, stdio: "inherit" },
  );
  console.log(
    JSON.stringify({
      package: pack.name,
      version: pack.version,
      files,
      unpackedSize: pack.unpackedSize,
      packedSize: pack.size,
    }),
  );
} finally {
  rmSync(temp, { recursive: true, force: true });
}
