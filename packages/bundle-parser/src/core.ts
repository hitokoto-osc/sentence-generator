import type {
  Categories,
  Sentence,
  VersionData,
  CategoriesRecord,
} from "./types.js";
import { JsDecoder } from "./engine.js";
import { ParseError, type ParseErrorCode } from "./error.js";

export type ByteStream = AsyncIterable<Uint8Array> | ReadableStream<Uint8Array>;

export type ReadLocation =
  | { readonly kind: "index" }
  | {
      readonly kind: "record";
      readonly path: string;
      readonly bundleVersion: string;
    };

export type CustomSource = {
  open(
    location: ReadLocation,
    options: { readonly chunkSize: number; readonly timeoutMs: number },
  ): ByteStream | Promise<ByteStream>;
};

export type HttpSource = { index: string | URL; files?: string };
export type BrowserSource = HttpSource | { source: CustomSource };

export type Options = {
  chunkSize?: number;
  elementLimit?: number;
  indexLimit?: number;
  timeoutMs?: number;
};
export type Expected = { sha256?: string; size?: number };
export type ReadOptions = { expected?: Expected };
export type SentenceOptions = ReadOptions & { batch?: number };

export interface Bundle {
  readonly version: VersionData;
  categories(options?: ReadOptions): Promise<Categories>;
  sentences(
    key: string,
    options?: ReadOptions & { batch?: undefined },
  ): AsyncIterable<Sentence>;
  sentences(
    key: string,
    options: SentenceOptions & { batch: number },
  ): AsyncIterable<Sentence[]>;
  sentences(
    key: string,
    options: SentenceOptions,
  ): AsyncIterable<Sentence | Sentence[]>;
}

export interface Sha256Hasher {
  update(chunk: Uint8Array): void;
  digestBase64(): string;
}

export interface ByteReader {
  readIndex(chunkSize: number, timeoutMs: number): AsyncIterable<Uint8Array>;
  indexLabel(): string;
  bindVersion(version: VersionData): void;
  readRecord(
    relativePath: string,
    chunkSize: number,
    timeoutMs: number,
  ): AsyncIterable<Uint8Array>;
  recordLabel(relativePath: string): string;
}

export const fail = (code: ParseErrorCode, location?: string): never => {
  throw new ParseError(code, { location });
};

export function recordPath(path: string): string {
  const relative = path.startsWith("./") ? path.slice(2) : path;
  if (
    relative
      .split("/")
      .some((p) => !p || p === "." || p === ".." || /[:\\\x00]/.test(p))
  )
    fail("InvalidRecordPath");
  return relative;
}

export function httpUrl(text: string | URL): URL {
  let url: URL;
  try {
    url = new URL(text);
  } catch {
    return fail("InvalidUrl");
  }
  if (
    !["https:", "http:"].includes(url.protocol) ||
    url.username ||
    url.password
  )
    fail("InvalidUrl");
  return url;
}

export function urlLabel(location: URL): string {
  const safe = new URL(location);
  safe.search = "";
  safe.hash = "";
  return safe.href;
}

export function positive(n: number): void {
  if (!Number.isSafeInteger(n) || n <= 0) fail("InvalidLimit");
}

function concatBytes(parts: Uint8Array[], totalSize: number): Uint8Array {
  const out = new Uint8Array(totalSize);
  let offset = 0;
  for (const part of parts) {
    out.set(part, offset);
    offset += part.length;
  }
  return out;
}

async function* sliceStream(
  stream: ByteStream,
  chunkSize: number,
  location: string,
): AsyncGenerator<Uint8Array> {
  if (typeof (stream as ReadableStream<Uint8Array>).getReader === "function") {
    const reader = (stream as ReadableStream<Uint8Array>).getReader();
    try {
      while (true) {
        let result: ReadableStreamReadResult<Uint8Array>;
        try {
          result = await reader.read();
        } catch (err) {
          if (err instanceof ParseError) throw err;
          return fail("Io", location);
        }
        if (result.done) break;
        const value = result.value;
        for (let i = 0; i < value.length; i += chunkSize)
          yield value.subarray(i, i + chunkSize);
      }
    } finally {
      try {
        await reader.cancel();
      } catch {
        /* preserve primary error */
      }
      reader.releaseLock();
    }
    return;
  }

  const iterator = (stream as AsyncIterable<Uint8Array>)[
    Symbol.asyncIterator
  ]();
  try {
    while (true) {
      let step: IteratorResult<Uint8Array>;
      try {
        step = await iterator.next();
      } catch (err) {
        if (err instanceof ParseError) throw err;
        return fail("Io", location);
      }
      if (step.done) break;
      const value = step.value;
      for (let i = 0; i < value.length; i += chunkSize)
        yield value.subarray(i, i + chunkSize);
    }
  } finally {
    try {
      await iterator.return?.();
    } catch {
      /* preserve primary error */
    }
  }
}

async function* fetchBytes(
  location: URL,
  chunkSize: number,
  timeoutMs: number,
  sendAcceptEncoding: boolean,
): AsyncGenerator<Uint8Array> {
  const where = urlLabel(location);
  let response: Response;
  try {
    response = await fetch(location, {
      ...(sendAcceptEncoding ? { headers: { "Accept-Encoding": "gzip" } } : {}),
      signal: AbortSignal.timeout(timeoutMs),
    });
  } catch {
    return fail("Http", where);
  }
  if (response.status !== 200 || !response.body) {
    await response.body?.cancel();
    throw new ParseError("HttpStatus", {
      location: where,
      actual: response.status,
    });
  }
  const reader = response.body.getReader();
  try {
    while (true) {
      let result: ReadableStreamReadResult<Uint8Array>;
      try {
        result = await reader.read();
      } catch {
        return fail("Http", where);
      }
      if (result.done) break;
      const value = result.value;
      for (let i = 0; i < value.length; i += chunkSize)
        yield value.subarray(i, i + chunkSize);
    }
  } finally {
    try {
      await reader.cancel();
    } catch {
      /* preserve primary error */
    }
    reader.releaseLock();
  }
}

export function createHttpReader(
  source: HttpSource,
  sendAcceptEncoding: boolean,
): ByteReader {
  const index = httpUrl(source.index);
  const filesTemplate = source.files;
  let base: URL | undefined;
  const resolveRecord = (relativePath: string): URL => {
    const parts = relativePath.split("/");
    const url = new URL(base!);
    url.pathname += parts.map(encodeURIComponent).join("/");
    return url;
  };
  return {
    readIndex(chunkSize, timeoutMs) {
      return fetchBytes(index, chunkSize, timeoutMs, sendAcceptEncoding);
    },
    indexLabel() {
      return urlLabel(index);
    },
    bindVersion(version) {
      base = filesTemplate
        ? httpUrl(
            filesTemplate.replaceAll(
              "{bundle_version}",
              version.bundle_version,
            ),
          )
        : new URL("./", index);
      if (!base.pathname.endsWith("/")) base.pathname += "/";
    },
    readRecord(relativePath, chunkSize, timeoutMs) {
      return fetchBytes(
        resolveRecord(relativePath),
        chunkSize,
        timeoutMs,
        sendAcceptEncoding,
      );
    },
    recordLabel(relativePath) {
      return urlLabel(resolveRecord(relativePath));
    },
  };
}

export function createCustomReader(source: CustomSource): ByteReader {
  let bundleVersion = "";
  async function* openAndRead(
    location: ReadLocation,
    where: string,
    chunkSize: number,
    timeoutMs: number,
  ): AsyncGenerator<Uint8Array> {
    let stream: ByteStream;
    try {
      stream = await source.open(location, { chunkSize, timeoutMs });
    } catch (err) {
      if (err instanceof ParseError) throw err;
      return fail("Io", where);
    }
    yield* sliceStream(stream, chunkSize, where);
  }
  return {
    readIndex(chunkSize, timeoutMs) {
      return openAndRead(
        { kind: "index" },
        "version.json",
        chunkSize,
        timeoutMs,
      );
    },
    indexLabel() {
      return "version.json";
    },
    bindVersion(version) {
      bundleVersion = version.bundle_version;
    },
    readRecord(relativePath, chunkSize, timeoutMs) {
      return openAndRead(
        { kind: "record", path: relativePath, bundleVersion },
        relativePath,
        chunkSize,
        timeoutMs,
      );
    },
    recordLabel(relativePath) {
      return relativePath;
    },
  };
}

const asObject = (v: unknown): Record<string, unknown> => {
  if (!v || typeof v !== "object" || Array.isArray(v)) return fail("Index");
  return v as Record<string, unknown>;
};
const str = (v: unknown): string => {
  if (typeof v !== "string" || !v.isWellFormed()) return fail("Index");
  return v;
};
const integer = (v: unknown): number => {
  if (typeof v !== "number" || !Number.isSafeInteger(v)) return fail("Index");
  return v;
};
const unsigned = (v: unknown, max = Number.MAX_SAFE_INTEGER): number => {
  const n = integer(v);
  if (n < 0 || n > max) return fail("Index");
  return n;
};
const array = (v: unknown): unknown[] => {
  if (!Array.isArray(v)) return fail("Index");
  return v;
};

function record(v: unknown): CategoriesRecord {
  const r = asObject(v);
  const path = str(r.path),
    timestamp = integer(r.timestamp);
  recordPath(path);
  if (r.sha256 != null) str(r.sha256);
  if (r.size != null) unsigned(r.size);
  return { ...r, path, timestamp } as CategoriesRecord;
}

// SemVer syntax, including nonzero-prefix rules for numeric prerelease identifiers.
const semver =
  /^(0|[1-9]\d*)\.(0|[1-9]\d*)\.(0|[1-9]\d*)(?:-((?:0|[1-9]\d*|[0-9]*[A-Za-z-][0-9A-Za-z-]*)(?:\.(?:0|[1-9]\d*|[0-9]*[A-Za-z-][0-9A-Za-z-]*))*))?(?:\+[0-9A-Za-z-]+(?:\.[0-9A-Za-z-]+)*)?$/;

function versionData(v: unknown): VersionData {
  const obj = asObject(v);
  const protocol = str(obj.protocol_version),
    version = str(obj.bundle_version);
  const p = semver.exec(protocol);
  if (!p || p[1] !== "1" || p[2] !== "0" || p[4]) fail("UnsupportedProtocol");
  if (!semver.test(version)) fail("InvalidBundleVersion");
  const categories = record(obj.categories);
  const keys = new Set<string>();
  const sentences = array(obj.sentences).map((v) => {
    const r = asObject(v),
      key = str(r.key);
    if (keys.has(key)) fail("DuplicateCategory");
    keys.add(key);
    return { ...record(v), name: str(r.name), key };
  });
  return {
    ...obj,
    protocol_version: protocol,
    bundle_version: version,
    updated_at: integer(obj.updated_at),
    categories,
    sentences,
  };
}

function categoriesData(v: unknown): Categories {
  return array(v).map((v) => {
    const r = asObject(v),
      path = str(r.path);
    recordPath(path);
    return {
      ...r,
      id: unsigned(r.id, 0xffffffff),
      name: str(r.name),
      desc: str(r.desc),
      key: str(r.key),
      created_at: str(r.created_at),
      updated_at: str(r.updated_at),
      path,
    };
  });
}

function combine(record: CategoriesRecord, supplied?: Expected): Expected {
  if (supplied?.size !== undefined) unsigned(supplied.size);
  if (supplied?.sha256 !== undefined) str(supplied.sha256);
  if (
    (record.size != null &&
      supplied?.size !== undefined &&
      record.size !== supplied.size) ||
    (record.sha256 != null &&
      supplied?.sha256 !== undefined &&
      record.sha256 !== supplied.sha256)
  )
    fail("ConflictingExpected", record.path);
  return {
    size: record.size ?? supplied?.size,
    sha256: record.sha256 ?? supplied?.sha256,
  };
}

function integrity(
  expected: Expected,
  location: string,
  createHasher: () => Sha256Hasher,
) {
  const hash = expected.sha256 === undefined ? undefined : createHasher();
  let size = 0;
  return {
    push(chunk: Uint8Array) {
      hash?.update(chunk);
      size += chunk.length;
    },
    finish() {
      if (expected.size !== undefined && size !== expected.size)
        throw new ParseError("SizeMismatch", {
          location,
          expected: expected.size,
          actual: size,
        });
      if (hash) {
        const actual = hash.digestBase64();
        if (actual !== expected.sha256)
          throw new ParseError("IntegrityMismatch", {
            location,
            expected: expected.sha256,
            actual,
          });
      }
    },
  };
}

export async function openBundleWithReader(
  reader: ByteReader,
  createHasher: () => Sha256Hasher,
  options: Options = {},
): Promise<Bundle> {
  const chunkSize = options.chunkSize ?? 16384,
    elementLimit = options.elementLimit ?? 65536,
    indexLimit = options.indexLimit ?? 1048576,
    timeoutMs = options.timeoutMs ?? 30000;
  for (const n of [chunkSize, elementLimit, indexLimit, timeoutMs]) positive(n);
  // AbortSignal.timeout accepts a 32-bit interval.
  if (timeoutMs > 0x7fffffff) fail("InvalidLimit");

  const small = async (
    stream: AsyncIterable<Uint8Array>,
    where: string,
    expected: Expected = {},
  ): Promise<unknown> => {
    const check = integrity(expected, where, createHasher);
    let size = 0;
    const parts: Uint8Array[] = [];
    for await (const chunk of stream) {
      size += chunk.length;
      if (size > indexLimit) fail("IndexTooLarge", where);
      parts.push(Uint8Array.from(chunk));
      check.push(chunk);
    }
    check.finish();
    try {
      return JSON.parse(
        new TextDecoder("utf-8", { fatal: true, ignoreBOM: true }).decode(
          concatBytes(parts, size),
        ),
      );
    } catch {
      return fail("Index", where);
    }
  };

  const version = versionData(
    await small(
      reader.readIndex(Math.min(chunkSize, 4096), timeoutMs),
      reader.indexLabel(),
    ),
  );
  const records = new Map(version.sentences.map((r) => [r.key, { ...r }]));
  const categoryRecord = { ...version.categories };
  // Snapshot the validated template and index; caller mutations cannot redirect a later read.
  reader.bindVersion(version);

  async function* sentencesImpl(
    key: string,
    options: SentenceOptions = {},
  ): AsyncGenerator<Sentence | Sentence[]> {
    const rec = records.get(key);
    if (!rec) return fail("UnknownCategory");
    const batchSize = options.batch;
    if (batchSize !== undefined) positive(batchSize);
    const relative = recordPath(rec.path);
    const decoder = new JsDecoder(elementLimit, key),
      check = integrity(combine(rec, options.expected), rec.path, createHasher);
    let batch: Sentence[] = [];
    for await (const chunk of reader.readRecord(
      relative,
      chunkSize,
      timeoutMs,
    )) {
      check.push(chunk);
      for (const item of decoder.push(chunk)) {
        if (batchSize === undefined) {
          yield item;
          continue;
        }
        batch.push(item);
        if (batch.length === batchSize) {
          yield batch;
          batch = [];
        }
      }
    }
    decoder.finish();
    if (batch.length) yield batch;
    check.finish();
  }

  function sentences(
    key: string,
    options?: ReadOptions & { batch?: undefined },
  ): AsyncIterable<Sentence>;
  function sentences(
    key: string,
    options: SentenceOptions & { batch: number },
  ): AsyncIterable<Sentence[]>;
  function sentences(
    key: string,
    options: SentenceOptions,
  ): AsyncIterable<Sentence | Sentence[]>;
  function sentences(
    key: string,
    options?: SentenceOptions,
  ): AsyncIterable<Sentence | Sentence[]> {
    return sentencesImpl(key, options);
  }

  return {
    version,
    async categories(options) {
      const relative = recordPath(categoryRecord.path);
      return categoriesData(
        await small(
          reader.readRecord(relative, Math.min(chunkSize, 4096), timeoutMs),
          reader.recordLabel(relative),
          combine(categoryRecord, options?.expected),
        ),
      );
    },
    sentences,
  };
}
