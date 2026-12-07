import { createReadStream } from "node:fs";
import { createHash } from "node:crypto";
import { resolve, join } from "node:path";
import type {
  Categories,
  Sentence,
  VersionData,
  SentenceRecord,
  CategoriesRecord,
} from "../../../bindings/typescript/bundle.ts";
import { JsDecoder, type ChunkDecoder } from "./engine.ts";

export type Engine = (limit: number, key?: string) => ChunkDecoder;
export type Source = { dir: string } | { index: string | URL; files?: string };
export type Options = {
  engine?: Engine;
  chunkSize?: number;
  elementLimit?: number;
  indexLimit?: number;
};

function recordPath(path: string) {
  const relative = path.startsWith("./") ? path.slice(2) : path;
  if (
    relative
      .split("/")
      .some((p) => !p || p === "." || p === ".." || /[:\\\x00]/.test(p))
  )
    throw Error("InvalidRecordPath");
  return relative;
}
function httpUrl(text: string | URL) {
  const url = new URL(text);
  if (
    !["https:", "http:"].includes(url.protocol) ||
    url.username ||
    url.password
  )
    throw Error("InvalidUrl");
  return url;
}
async function* read(location: string | URL, chunkSize: number) {
  if (typeof location === "string") {
    yield* createReadStream(location, { highWaterMark: chunkSize });
  } else {
    const response = await fetch(location, {
      headers: { "Accept-Encoding": "gzip" },
    });
    if (response.status !== 200 || !response.body) throw Error("HttpStatus");
    const reader = response.body.getReader();
    try {
      while (true) {
        const { done, value } = await reader.read();
        if (done) break;
        for (let i = 0; i < value.length; i += chunkSize)
          yield value.subarray(i, i + chunkSize);
      }
    } finally {
      await reader.cancel();
      reader.releaseLock();
    }
  }
}
function integrity(record?: CategoriesRecord | SentenceRecord) {
  const hash = createHash("sha256");
  let size = 0;
  return {
    push(chunk: Uint8Array) {
      hash.update(chunk);
      size += chunk.length;
    },
    finish() {
      if (record?.size != null && record.size !== size)
        throw Error("SizeMismatch");
      if (record?.sha256 != null && record.sha256 !== hash.digest("base64"))
        throw Error("IntegrityMismatch");
    },
  };
}
export async function openBundle(source: Source, options: Options = {}) {
  const chunkSize = options.chunkSize ?? 16384;
  const elementLimit = options.elementLimit ?? 65536;
  const indexLimit = options.indexLimit ?? 1048576;
  const engine = options.engine ?? ((limit, key) => new JsDecoder(limit, key));
  if (
    [chunkSize, elementLimit, indexLimit].some(
      (n) => !Number.isSafeInteger(n) || n <= 0,
    )
  )
    throw Error("InvalidLimit");
  const small = async <T>(
    location: string | URL,
    record?: CategoriesRecord,
  ): Promise<T> => {
    let size = 0;
    const chunks: Uint8Array[] = [];
    const check = integrity(record);
    for await (const chunk of read(location, chunkSize)) {
      size += chunk.length;
      if (size > indexLimit) throw Error("IndexTooLarge");
      chunks.push(chunk);
      check.push(chunk);
    }
    check.finish();
    return JSON.parse(
      new TextDecoder("utf-8", { fatal: true }).decode(Buffer.concat(chunks)),
    );
  };
  const version = await small<VersionData>(
    "dir" in source
      ? join(resolve(source.dir), "version.json")
      : httpUrl(source.index),
  );
  if (
    !/^1\.0\.(0|[1-9]\d*)(?:\+[0-9A-Za-z.-]+)?$/.test(version.protocol_version)
  )
    throw Error("UnsupportedProtocol");
  if (!/^\d+\.\d+\.\d+(?:[-+][0-9A-Za-z.+-]+)?$/.test(version.bundle_version))
    throw Error("InvalidBundleVersion");
  recordPath(version.categories.path);
  const records = new Map<string, SentenceRecord>();
  for (const record of version.sentences) {
    recordPath(record.path);
    if (records.has(record.key)) throw Error("DuplicateCategory");
    records.set(record.key, record);
  }
  const location = (path: string): string | URL => {
    const parts = recordPath(path).split("/");
    if ("dir" in source) return join(resolve(source.dir), ...parts);
    const base = source.files
      ? httpUrl(
          source.files.replaceAll("{bundle_version}", version.bundle_version),
        )
      : new URL("./", httpUrl(source.index));
    if (!base.pathname.endsWith("/")) base.pathname += "/";
    base.pathname += parts.map(encodeURIComponent).join("/");
    return base;
  };
  return {
    version,
    async categories() {
      const categories = await small<Categories>(
        location(version.categories.path),
        version.categories,
      );
      for (const c of categories) recordPath(c.path);
      return categories;
    },
    async *sentences(key: string): AsyncGenerator<Sentence> {
      const record = records.get(key);
      if (!record) throw Error("UnknownCategory");
      const impl = engine(elementLimit, key),
        check = integrity(record);
      for await (const chunk of read(location(record.path), chunkSize)) {
        check.push(chunk);
        for (const item of impl.push(chunk)) yield item;
      }
      impl.finish();
      check.finish();
    },
  };
}
