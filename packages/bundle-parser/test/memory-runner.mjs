import { openBundle } from "@hitokoto/bundle-parser";
import { readFile } from "node:fs/promises";
import { join } from "node:path";
const [mode, dir] = process.argv.slice(2);
if (mode === "load") {
  if (typeof openBundle !== "function") throw Error("missing package");
} else {
  let count = 0;
  let length = 0;
  if (mode === "B0") {
    const version = JSON.parse(
      await readFile(join(dir, "version.json"), "utf8"),
    );
    for (const rec of version.sentences) {
      const rows = JSON.parse(await readFile(join(dir, rec.path), "utf8"));
      for (const row of rows) {
        count++;
        length += row.length;
      }
    }
  } else if (mode === "J") {
    const bundle = await openBundle({ dir });
    for (const rec of bundle.version.sentences) {
      for await (const row of bundle.sentences(rec.key)) {
        count++;
        length += row.length;
      }
    }
  } else throw Error("unknown test mode");
  console.log(JSON.stringify({ count, length }));
}
