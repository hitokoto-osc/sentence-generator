import { readFileSync } from "node:fs";
const manifest = JSON.parse(
  readFileSync(new URL("../package.json", import.meta.url), "utf8"),
);
const expected = "bundle-parser-js-v" + manifest.version;
if (process.argv[2] !== expected) throw Error("Expected tag " + expected);
console.log("Validated " + expected);
