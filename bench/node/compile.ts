import { mkdir, writeFile } from "node:fs/promises";
import { spawnSync } from "node:child_process";
import { fileURLToPath } from "node:url";
import { join } from "node:path";
const root = fileURLToPath(new URL("./", import.meta.url));
const variants = process.argv.slice(2);
await mkdir(join(root, "compiled"), { recursive: true });
for (const v of variants) {
  const entry = join(root, "entry-" + v + ".ts");
  const code =
    v === "empty"
      ? ""
      : `import {main} from "./main.ts";
` +
        (v.startsWith("N-")
          ? `import addon from "./generated/parser.node"; import {napiLoaded} from "./load.ts"; await main(async()=>napiLoaded(addon,"${v}"),"${v}");`
          : v.startsWith("W-")
            ? `import wasmFile from "./generated/parser_bg.wasm" with {type:"file"}; import * as wasm from "./generated/parser.js"; import {wasmLoaded} from "./load.ts"; await main(async()=>wasmLoaded(wasm,new Uint8Array(await Bun.file(wasmFile).arrayBuffer()),"${v}"),"${v}");`
            : v === "J"
              ? `import {JsDecoder} from "../../packages/bundle-parser/src/engine.ts"; await main(async()=>({engine:(limit,key)=>new JsDecoder(limit,key)}),"J");`
              : `await main(async()=>({}),"B0");`);
  await writeFile(entry, code);
  const out = join(
    root,
    "compiled",
    v + (process.platform === "win32" ? ".exe" : ""),
  );
  const result = spawnSync(
    "bun",
    ["build", "--compile", entry, "--outfile", out],
    { stdio: "inherit" },
  );
  if (result.status !== 0) throw Error("compile failed: " + v);
}
