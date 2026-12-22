import { open } from "node:fs/promises";
import { createHash } from "node:crypto";
import { resolve, join } from "node:path";
import {
  createCustomReader,
  createHttpReader,
  fail,
  openBundleWithReader,
  type Bundle,
  type ByteReader,
  type CustomSource,
  type HttpSource,
  type Options,
  type Sha256Hasher,
} from "./core.js";

export { ParseError, type ParseErrorCode } from "./error.js";
export { JsDecoder, type ChunkDecoder } from "./engine.js";
export type {
  Categories,
  Category,
  Sentence,
  Sentences,
  VersionData,
  SentenceRecord,
  CategoriesRecord,
} from "./types.js";
export type {
  ByteStream,
  CustomSource,
  HttpSource,
  ReadLocation,
  Options,
  Expected,
  ReadOptions,
  SentenceOptions,
  Bundle,
} from "./core.js";

export type Source = { dir: string } | HttpSource | { source: CustomSource };

function createNodeHasher(): Sha256Hasher {
  const hash = createHash("sha256");
  return {
    update(chunk) {
      hash.update(chunk);
    },
    digestBase64() {
      return hash.digest("base64");
    },
  };
}

async function* readFileBytes(
  location: string,
  chunkSize: number,
): AsyncGenerator<Uint8Array> {
  let file;
  try {
    file = await open(location, "r");
  } catch {
    return fail("Io", location);
  }
  const buffer = Buffer.allocUnsafe(chunkSize);
  try {
    while (true) {
      let n: number;
      try {
        ({ bytesRead: n } = await file.read(buffer, 0, buffer.length, null));
      } catch {
        return fail("Io", location);
      }
      if (n === 0) break;
      yield buffer.subarray(0, n);
    }
  } finally {
    await file.close();
  }
}

function createDirReader(dir: string): ByteReader {
  const root = resolve(dir);
  const index = join(root, "version.json");
  const resolveRecord = (relativePath: string) =>
    join(root, ...relativePath.split("/"));
  return {
    readIndex(chunkSize) {
      return readFileBytes(index, chunkSize);
    },
    indexLabel() {
      return index;
    },
    bindVersion() {},
    readRecord(relativePath, chunkSize) {
      return readFileBytes(resolveRecord(relativePath), chunkSize);
    },
    recordLabel(relativePath) {
      return resolveRecord(relativePath);
    },
  };
}

export async function openBundle(
  source: Source,
  options: Options = {},
): Promise<Bundle> {
  const reader =
    "dir" in source
      ? createDirReader(source.dir)
      : "source" in source
        ? createCustomReader(source.source)
        : createHttpReader(source, true);
  return openBundleWithReader(reader, createNodeHasher, options);
}
