import { copyFile, cp, mkdir } from "node:fs/promises";
const root = new URL("../../../", import.meta.url);
const binding = new URL("bindings/typescript/bundle.ts", root);
const src = new URL("../src/types.ts", import.meta.url);
await copyFile(binding, src);
if (process.argv.includes("--dist")) {
  const dist = new URL("../dist/", import.meta.url);
  await mkdir(new URL("json-schema/", dist), { recursive: true });
  await copyFile(binding, new URL("types.d.ts", dist));
  await cp(
    new URL("bindings/json-schema/", root),
    new URL("json-schema/", dist),
    { recursive: true },
  );
  await copyFile(
    new URL("LICENSE", root),
    new URL("../LICENSE", import.meta.url),
  );
}
