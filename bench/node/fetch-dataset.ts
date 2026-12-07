import { mkdir, writeFile } from "node:fs/promises";
import { createHash } from "node:crypto";
import { join } from "node:path";
const base =
  "https://cdn.jsdelivr.net/gh/hitokoto-osc/sentences-bundle@v1.0.1400/";
const metaResponse = await fetch(
  "https://data.jsdelivr.com/v1/packages/gh/hitokoto-osc/sentences-bundle@v1.0.1400?structure=flat",
);
if (!metaResponse.ok) throw Error("dataset manifest: " + metaResponse.status);
const manifest = await metaResponse.json();
const dir = new URL("./datasets/", import.meta.url);
async function verified(path: string) {
  const record = manifest.files.find(
    (x: { name: string }) => x.name === "/" + path,
  );
  if (!record) throw Error("missing manifest record " + path);
  const response = await fetch(base + path);
  if (!response.ok) throw Error("dataset download " + path);
  const bytes = Buffer.from(await response.arrayBuffer());
  if (
    bytes.length !== record.size ||
    createHash("sha256").update(bytes).digest("base64") !== record.hash
  )
    throw Error("dataset hash " + path);
  return bytes;
}
const versionBytes = await verified("version.json");
const version = JSON.parse(versionBytes.toString());
const cats = await verified("categories.json");
for (const set of ["D1", "D2", "D3"]) {
  await mkdir(new URL(set + "/sentences/", dir), { recursive: true });
  const index = structuredClone(version);
  if (set === "D2")
    index.sentences = index.sentences.filter(
      (r: { key: string }) => r.key === "d",
    );
  await writeFile(
    new URL(set + "/version.json", dir),
    set === "D1" ? versionBytes : JSON.stringify(index),
  );
  await writeFile(new URL(set + "/categories.json", dir), cats);
}
let size = 0,
  count = 0;
for (const record of version.sentences) {
  const path = record.path.replace(/^\.\//, "");
  const bytes = await verified(path);
  const rows = JSON.parse(bytes.toString());
  size += bytes.length;
  count += rows.length;
  await writeFile(new URL("D1/" + path, dir), bytes);
  if (record.key === "d") await writeFile(new URL("D2/" + path, dir), bytes);
  const expanded = [];
  for (let i = 0; i < 20; i++)
    for (const row of rows)
      expanded.push({
        ...row,
        id: row.id + i * 1000000,
        uuid: row.uuid + "-" + i,
      });
  await writeFile(
    new URL("D3/" + path, dir),
    JSON.stringify(expanded, null, 2),
  );
}
if (size !== 4391816 || count !== 11308)
  throw Error(`unexpected D1: ${size} bytes, ${count} rows`);
console.log(JSON.stringify({ size, count }));
