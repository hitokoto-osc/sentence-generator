import { createHash } from "node:crypto";
import { openBundle } from "@hitokoto/bundle-parser";
const bundle = await openBundle({ dir: process.argv[2] });
const hash = createHash("sha256");
let count = 0;
for (const record of bundle.version.sentences) {
  for await (const sentence of bundle.sentences(record.key)) {
    hash.update(JSON.stringify(sentence) + "\n");
    count++;
  }
}
if (count !== 11308) throw Error("unexpected D1 count " + count);
console.log(hash.digest("hex"));
