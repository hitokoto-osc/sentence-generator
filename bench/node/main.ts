import { readFile } from "node:fs/promises";
import { join } from "node:path";
import { fileURLToPath } from "node:url";
import { createHash } from "node:crypto";
import { cpus } from "node:os";
import { performance } from "node:perf_hooks";
import type {
  Sentence,
  VersionData,
} from "../../bindings/typescript/bundle.ts";
import { openBundle } from "../../packages/bundle-parser/src/index.ts";
import { connectRedis } from "./redis.ts";
import type { Loaded } from "./load.ts";
const datasetRoot =
  process.env.BENCH_DATASETS ??
  fileURLToPath(new URL("./datasets/", import.meta.url));
const sample = () => {
  const { heapUsed, external, arrayBuffers } = process.memoryUsage();
  return { heapUsed, external, arrayBuffers };
};
async function* b0(source: { dir: string } | { index: string }) {
  const raw = async (path: string) =>
    "dir" in source
      ? readFile(join(source.dir, path))
      : Buffer.from(
          await (await fetch(new URL(path, source.index))).arrayBuffer(),
        );
  const version: VersionData = JSON.parse(
    (await raw("version.json")).toString(),
  );
  for (const rec of version.sentences) {
    const rows: Sentence[] = JSON.parse((await raw(rec.path)).toString());
    yield* rows;
  }
}
async function* iterate(
  variant: string,
  loaded: Loaded,
  set: string,
  transport: string,
) {
  const source =
    transport === "fs"
      ? { dir: join(datasetRoot, set) }
      : {
          index: `http://127.0.0.1:${process.env.BENCH_PORT ?? "18761"}/${transport}/${set}/version.json`,
        };
  if (variant === "B0") {
    yield* b0(source);
    return;
  }
  if (variant === "N-rs") {
    if (!("index" in source)) throw Error("N-rs requires HTTP");
    const version: VersionData = await (await fetch(source.index)).json();
    for (const rec of version.sentences) {
      const decoder = await loaded.rust!(source.index, rec.key);
      while (true) {
        const rows: Sentence[] = JSON.parse(await decoder.nextJson());
        if (!rows.length) break;
        yield* rows;
      }
    }
    return;
  }
  const bundle = await openBundle(source, { engine: loaded.engine });
  for (const rec of bundle.version.sentences) yield* bundle.sentences(rec.key);
}
export async function main(
  load: (variant: string) => Promise<Loaded>,
  fixed?: string,
) {
  const [
    mode = "decode",
    argVariant = "J",
    set = "D1",
    transport = "fs",
    iterationsArg = "10",
  ] = process.argv.slice(2);
  const variant = fixed ?? argVariant;
  const loaded = await load(variant);
  if (mode === "cold" || variant === "empty") return;
  if (mode === "conformance") {
    const root =
      process.env.BENCH_CONFORMANCE ??
      fileURLToPath(new URL("../../testdata/conformance/", import.meta.url));
    const vectors = JSON.parse(
      await readFile(join(root, "expected.json"), "utf8"),
    );
    for (const v of vectors) {
      const bytes = await readFile(join(root, v.name + ".json"));
      for (let split = 0; split <= bytes.length; split++) {
        const engine = loaded.engine!(v.limit ?? 65536, "a");
        let rows: Sentence[] = [];
        let error = "";
        try {
          rows = engine.push(bytes.subarray(0, split));
          rows.push(...engine.push(bytes.subarray(split)));
          engine.finish();
        } catch (e) {
          error = String(e);
        }
        if (
          v.error
            ? !error.includes(v.error)
            : error ||
              rows.length !== v.count ||
              (v.count &&
                (rows[0]!.uuid !== v.first_uuid ||
                  rows.at(-1)!.uuid !== v.last_uuid))
        )
          throw Error(
            `${variant}/${v.name}/${split}: ${error} (${rows.length})`,
          );
      }
    }
    console.log(JSON.stringify({ mode, variant, passed: true }));
    return;
  }
  const iterations =
    mode === "rss" || mode === "sync" || mode === "differential"
      ? 1
      : Number(iterationsArg);
  const timings = [];
  const first = [];
  let peak = sample();
  let count = 0;
  let hash = "";
  const redis = mode === "sync" ? await connectRedis() : undefined;
  for (let i = mode === "decode" ? -1 : 0; i < iterations; i++) {
    count = 0;
    const start = performance.now();
    let firstMs = 0;
    const digest = createHash("sha256");
    for await (const row of iterate(variant, loaded, set, transport)) {
      if (!count) firstMs = performance.now() - start;
      count++;
      if (mode === "differential") digest.update(JSON.stringify(row) + "\n");
      if (redis) await redis.write(row);
      if ((count & 127) === 1) {
        const now = sample();
        for (const k of Object.keys(peak) as (keyof typeof peak)[])
          peak[k] = Math.max(peak[k], now[k]);
      }
    }
    const elapsed = performance.now() - start;
    if (i >= 0) {
      timings.push(elapsed);
      first.push(firstMs);
    }
    hash = digest.digest("hex");
  }
  redis?.close();
  const median = (values: number[]) => {
    const a = values.slice().sort((x, y) => x - y);
    return (
      (a[Math.floor((a.length - 1) / 2)]! + a[Math.ceil((a.length - 1) / 2)]!) /
      2
    );
  };
  const p95 = (values: number[]) =>
    values.slice().sort((a, b) => a - b)[Math.ceil(values.length * 0.95) - 1];
  const expected = { D1: 11308, D2: 2027, D3: 226160 }[set];
  if (count !== expected) throw Error(`count ${count} != ${expected}`);
  console.log(
    JSON.stringify({
      mode,
      variant,
      set,
      transport,
      runtimeMatrix: process.env.BENCH_RUNTIME_MATRIX,
      runtime: process.versions.bun
        ? "bun " + process.versions.bun
        : "node " + process.versions.node,
      cpu: cpus()[0]?.model,
      arch: process.arch,
      commit: process.env.BENCH_COMMIT,
      count,
      medianMs: median(timings),
      p95Ms: p95(timings),
      firstMs: median(first),
      peak,
      hash,
      mbps: set === "D1" ? 4.391816 / (median(timings) / 1000) : undefined,
    }),
  );
}
