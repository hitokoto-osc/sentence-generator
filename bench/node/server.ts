import { createServer } from "node:http";
import { readFile } from "node:fs/promises";
import { gzipSync } from "node:zlib";
import { join } from "node:path";
const root = new URL("./datasets/", import.meta.url);
const files = new Map<string, { raw: Buffer; gz: Buffer }>();
for (const set of ["D1", "D2", "D3"]) {
  const base = new URL(set + "/", root);
  const version = await readFile(new URL("version.json", base));
  for (const path of [
    "version.json",
    "categories.json",
    ...JSON.parse(version.toString()).sentences.map((r: { path: string }) =>
      r.path.slice(2),
    ),
  ]) {
    const raw = await readFile(new URL(path, base));
    files.set(set + "/" + path, { raw, gz: gzipSync(raw) });
  }
}
createServer((req, res) => {
  const [, encoding, ...path] = req.url!.split("/");
  const file = files.get(path.join("/"));
  if (!file || !["identity", "gzip"].includes(encoding!)) {
    res.writeHead(404).end();
    return;
  }
  const gzip = encoding === "gzip";
  const bytes = gzip ? file.gz : file.raw;
  res.writeHead(200, {
    "Content-Type": "application/json",
    "Content-Length": bytes.length,
    ...(gzip ? { "Content-Encoding": "gzip" } : {}),
  });
  res.end(bytes);
}).listen(Number(process.env.BENCH_PORT ?? "18761"), "127.0.0.1", () =>
  console.log("ready"),
);
