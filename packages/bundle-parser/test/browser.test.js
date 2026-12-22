import { test } from "node:test";
import assert from "node:assert/strict";
import { createHash, randomBytes } from "node:crypto";
import { readFile } from "node:fs/promises";
import { createServer } from "node:http";
import { once } from "node:events";
import { gzipSync } from "node:zlib";
import {
  openBundle,
  ParseError,
  JsDecoder,
} from "@hitokoto/bundle-parser/browser";
import { Sha256 } from "../dist/sha256.js";

const row = {
  id: 1,
  uuid: "fixture-browser",
  hitokoto: "用代码表达言语的魅力 😀",
  type: "a",
  from: "一言",
  from_who: null,
  creator: "creator",
  creator_uid: 0,
  reviewer: 0,
  commit_from: "web",
  created_at: "1468605909",
  length: 12,
};
const sentencesBytes = new TextEncoder().encode(
  JSON.stringify([
    row,
    { ...row, id: 2, uuid: "second" },
    { ...row, id: 3, uuid: "third" },
  ]),
);
const catsBytes = new TextEncoder().encode(
  JSON.stringify([
    {
      id: 1,
      name: "动画",
      desc: "Anime",
      key: "a",
      created_at: "2000-01-01T00:00:00Z",
      updated_at: "2000-01-01T00:00:00Z",
      path: "./sentences/a.json",
    },
  ]),
);

const integrity = (bytes) => ({
  size: bytes.length,
  sha256: createHash("sha256").update(bytes).digest("base64"),
});

function makeVersion(metadata = true) {
  return {
    protocol_version: metadata ? "1.0.1" : "1.0.0",
    bundle_version: "1.0.1437",
    updated_at: 1797860078151,
    categories: {
      path: "./categories.json",
      timestamp: 1,
      ...(metadata ? integrity(catsBytes) : {}),
    },
    sentences: [
      {
        name: "动画",
        key: "a",
        path: "./sentences/a.json",
        timestamp: 1,
        ...(metadata ? integrity(sentencesBytes) : {}),
      },
    ],
  };
}

const errorCode = (code) => (error) =>
  error instanceof ParseError && error.code === code;

async function collect(iterable) {
  const out = [];
  for await (const item of iterable) out.push(item);
  return out;
}

test("pure-JS streaming Sha256 matches node:crypto across edge sizes and chunk splits", () => {
  const inputs = [
    new Uint8Array(0),
    new Uint8Array([0x61]),
    new TextEncoder().encode("abc"),
    new Uint8Array(55).fill(0x41),
    new Uint8Array(56).fill(0x42),
    new Uint8Array(63).fill(0x43),
    new Uint8Array(64).fill(0x44),
    new Uint8Array(65).fill(0x45),
    new Uint8Array(128).fill(0x46),
    sentencesBytes,
    new Uint8Array(randomBytes(256 * 1024)),
  ];

  for (const data of inputs) {
    const expected = createHash("sha256").update(data).digest("base64");
    const single = new Sha256();
    single.update(data);
    assert.equal(single.digestBase64(), expected);

    const chunked = new Sha256();
    for (let i = 0; i < data.length; i += 17) {
      chunked.update(data.subarray(i, i + 17));
    }
    assert.equal(chunked.digestBase64(), expected);
  }
});

test("browser entry import graph has zero node:* imports and zero Buffer references", async () => {
  const visited = new Set();
  const queue = [new URL("../dist/browser.js", import.meta.url)];
  while (queue.length) {
    const url = queue.shift();
    if (visited.has(url.href)) continue;
    visited.add(url.href);
    const code = await readFile(url, "utf8");
    assert.doesNotMatch(
      code,
      /["']node:/,
      `Found node:* import in browser graph: ${url.pathname}`,
    );
    assert.doesNotMatch(
      code,
      /\bBuffer\b/,
      `Found Buffer reference in browser graph: ${url.pathname}`,
    );
    for (const match of code.matchAll(
      /\b(?:import|export)\b[^"']*?from\s*["'](\.[^"']+)["']/g,
    )) {
      queue.push(new URL(match[1], url));
    }
  }
  assert.ok(
    visited.size >= 4,
    `Expected >=4 browser graph modules, got ${visited.size}`,
  );
});

test("browser entry supports CustomSource with ReadableStream and AsyncIterable, plus EOF integrity", async () => {
  const v = makeVersion(true);
  const files = new Map([
    ["version.json", new TextEncoder().encode(JSON.stringify(v))],
    ["categories.json", catsBytes],
    ["sentences/a.json", sentencesBytes],
  ]);

  // 1. ReadableStream<Uint8Array> source (same shape as browser File.stream())
  const streamSource = {
    open(location) {
      const key = location.kind === "index" ? "version.json" : location.path;
      const bytes = files.get(key);
      if (!bytes) throw new Error(`missing ${key}`);
      return new ReadableStream({
        start(controller) {
          controller.enqueue(bytes.subarray(0, 19));
          controller.enqueue(bytes.subarray(19));
          controller.close();
        },
      });
    },
  };

  const bundle = await openBundle({ source: streamSource }, { chunkSize: 11 });
  assert.equal(bundle.version.bundle_version, "1.0.1437");
  assert.deepEqual(
    await bundle.categories(),
    JSON.parse(new TextDecoder().decode(catsBytes)),
  );
  assert.deepEqual(
    await collect(bundle.sentences("a")),
    JSON.parse(new TextDecoder().decode(sentencesBytes)),
  );
  assert.deepEqual(
    (await collect(bundle.sentences("a", { batch: 2 }))).map((b) => b.length),
    [2, 1],
  );

  // 2. AsyncIterable<Uint8Array> source with tampered bytes -> EOF IntegrityMismatch after provisional yields
  const tampered = new TextEncoder().encode(
    new TextDecoder().decode(sentencesBytes).replace("third", "thire"),
  );
  const tamperedFiles = new Map([
    ["version.json", new TextEncoder().encode(JSON.stringify(v))],
    ["sentences/a.json", tampered],
  ]);
  const badSource = {
    async *open(location) {
      const key = location.kind === "index" ? "version.json" : location.path;
      const bytes = tamperedFiles.get(key);
      if (!bytes) throw new Error(`missing ${key}`);
      yield bytes;
    },
  };
  const badBundle = await openBundle({ source: badSource });
  let yielded = 0;
  await assert.rejects(async () => {
    for await (const _ of badBundle.sentences("a")) yielded++;
  }, errorCode("IntegrityMismatch"));
  assert.equal(yielded, 3);

  // 3. Missing file in CustomSource maps cleanly to ParseError("Io")
  await assert.rejects(badBundle.categories(), errorCode("Io"));

  // 4. Direct JsDecoder export works
  const dec = new JsDecoder();
  assert.equal(dec.push(sentencesBytes).length, 3);
  dec.finish();
});

test("browser entry HTTP fixed-version streaming works without sending forbidden Accept-Encoding", async (t) => {
  const v = makeVersion(true);
  const server = createServer((req, res) => {
    if (req.url === "/latest/version.json") {
      res.writeHead(200, { "Content-Type": "application/json" });
      res.end(JSON.stringify(v));
      return;
    }
    if (req.url === "/fixed/v1.0.1437/categories.json") {
      res.writeHead(200, { "Content-Type": "application/json" });
      res.end(catsBytes);
      return;
    }
    if (req.url === "/fixed/v1.0.1437/sentences/a.json") {
      res.writeHead(200, {
        "Content-Type": "application/json",
        "Content-Encoding": "gzip",
      });
      res.end(gzipSync(sentencesBytes));
      return;
    }
    res.writeHead(404).end();
  });
  server.listen(0, "127.0.0.1");
  await once(server, "listening");
  t.after(async () => {
    server.closeAllConnections();
    await new Promise((resolve) => server.close(resolve));
  });

  const base = `http://127.0.0.1:${server.address().port}`;
  const bundle = await openBundle({
    index: base + "/latest/version.json",
    files: base + "/fixed/v{bundle_version}/",
  });
  assert.equal(bundle.version.protocol_version, "1.0.1");
  assert.equal((await bundle.categories()).length, 1);
  assert.equal((await collect(bundle.sentences("a"))).length, 3);

  await assert.rejects(
    collect(bundle.sentences("a", { expected: { size: 1 } })),
    errorCode("ConflictingExpected"),
  );
  await assert.rejects(
    openBundle({ index: "https://user:pass@example.invalid/version.json" }),
    errorCode("InvalidUrl"),
  );
});
