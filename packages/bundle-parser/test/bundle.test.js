import { test } from "node:test";
import assert from "node:assert/strict";
import { mkdtemp, mkdir, readFile, writeFile, rm } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { createHash } from "node:crypto";
import { createServer } from "node:http";
import { once } from "node:events";
import { gzipSync } from "node:zlib";
import { openBundle, ParseError } from "@hitokoto/bundle-parser";

const row = {
  id: 1,
  uuid: "fixture",
  hitokoto: "A 😀",
  type: "a",
  from: "source",
  from_who: null,
  creator: "creator",
  creator_uid: 0,
  reviewer: 0,
  commit_from: "web",
  created_at: "1468605909",
  length: 3,
};
const sentences = Buffer.from(
  JSON.stringify([
    row,
    { ...row, id: 2, uuid: "second" },
    { ...row, id: 3, uuid: "third" },
  ]),
);
const cats = Buffer.from(
  JSON.stringify([
    {
      id: 1,
      name: "Anime",
      desc: "",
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
function version(metadata = true) {
  return {
    protocol_version: metadata ? "1.0.1" : "1.0.0",
    bundle_version: "1.0.1400",
    updated_at: 1,
    categories: {
      path: "./categories.json",
      timestamp: 1,
      ...(metadata ? integrity(cats) : {}),
    },
    sentences: [
      {
        name: "Anime",
        key: "a",
        path: "./sentences/a.json",
        timestamp: 1,
        ...(metadata ? integrity(sentences) : {}),
      },
    ],
  };
}
const errorCode = (code) => (error) =>
  error instanceof ParseError && error.code === code;
async function collect(iterable) {
  const out = [];
  for await (const row of iterable) out.push(row);
  return out;
}
async function fixture(t, v = version()) {
  const dir = await mkdtemp(join(tmpdir(), "bundle-parser-"));
  t.after(() => rm(dir, { recursive: true, force: true }));
  await mkdir(join(dir, "sentences"));
  await writeFile(join(dir, "version.json"), JSON.stringify(v));
  return dir;
}
test("lazy local bundle; repeatable streams; typed expected, batches and early cancellation", async (t) => {
  const dir = await fixture(t);
  const bundle = await openBundle({ dir }, { chunkSize: 7 });
  assert.equal(bundle.version.bundle_version, "1.0.1400");
  await assert.rejects(bundle.categories(), errorCode("Io"));
  await assert.rejects(
    collect(bundle.sentences("missing")),
    errorCode("UnknownCategory"),
  );
  await writeFile(join(dir, "categories.json"), cats);
  await writeFile(join(dir, "sentences/a.json"), sentences);
  assert.deepEqual(await bundle.categories(), JSON.parse(cats));
  assert.deepEqual(await collect(bundle.sentences("a")), JSON.parse(sentences));
  assert.deepEqual(
    (await collect(bundle.sentences("a", { batch: 2 }))).map((r) => r.length),
    [2, 1],
  );
  assert.deepEqual(
    await collect(bundle.sentences("a", { expected: integrity(sentences) })),
    JSON.parse(sentences),
  );
  await assert.rejects(
    collect(bundle.sentences("a", { expected: { size: 1 } })),
    errorCode("ConflictingExpected"),
  );
  await assert.rejects(
    collect(bundle.sentences("a", { batch: 0 })),
    errorCode("InvalidLimit"),
  );
  for await (const _ of bundle.sentences("a")) break;
  await rm(join(dir, "sentences/a.json"));
});
test("wrong digest is the final error, including the partial batch", async (t) => {
  const v = version();
  v.sentences[0].sha256 = "wrong";
  const dir = await fixture(t, v);
  await writeFile(join(dir, "sentences/a.json"), sentences);
  const bundle = await openBundle({ dir });
  for (const batch of [undefined, 2]) {
    let count = 0;
    await assert.rejects(async () => {
      for await (const item of bundle.sentences("a", batch ? { batch } : {}))
        count += Array.isArray(item) ? item.length : 1;
    }, errorCode("IntegrityMismatch"));
    assert.equal(count, 3);
  }
});
test("caller-supplied integrity for old protocol and categories", async (t) => {
  const dir = await fixture(t, version(false));
  await writeFile(join(dir, "sentences/a.json"), sentences);
  await writeFile(join(dir, "categories.json"), cats);
  const bundle = await openBundle({ dir });
  await assert.rejects(
    collect(
      bundle.sentences("a", { expected: { size: sentences.length + 1 } }),
    ),
    errorCode("SizeMismatch"),
  );
  await assert.rejects(
    bundle.categories({ expected: { sha256: "wrong" } }),
    errorCode("IntegrityMismatch"),
  );
  assert.deepEqual(
    await bundle.categories({ expected: integrity(cats) }),
    JSON.parse(cats),
  );
});
test("reject invalid index fields, protocol, record paths and limits", async (t) => {
  const dir = await fixture(t);
  const cases = [
    ["UnsupportedProtocol", (v) => (v.protocol_version = "2.0.0")],
    ["UnsupportedProtocol", (v) => (v.protocol_version = "1.0.1-alpha")],
    ["InvalidBundleVersion", (v) => (v.bundle_version = "1.0.01")],
    ["InvalidRecordPath", (v) => (v.sentences[0].path = "../outside.json")],
    ["DuplicateCategory", (v) => v.sentences.push(v.sentences[0])],
    ["Index", (v) => delete v.sentences[0].timestamp],
    ["Index", (v) => (v.categories.size = -1)],
  ];
  for (const [code, change] of cases) {
    const v = version();
    change(v);
    await writeFile(join(dir, "version.json"), JSON.stringify(v));
    await assert.rejects(openBundle({ dir }), errorCode(code));
  }
  await writeFile(join(dir, "version.json"), JSON.stringify(version()));
  await assert.rejects(
    openBundle({ dir }, { indexLimit: 10 }),
    errorCode("IndexTooLarge"),
  );
  await assert.rejects(
    openBundle({ dir }, { chunkSize: 0 }),
    errorCode("InvalidLimit"),
  );
  await assert.rejects(
    openBundle({ index: "https://user:secret@example.invalid/version.json" }),
    errorCode("InvalidUrl"),
  );
});
test("HTTP fixed tag, literal paths, identity/gzip, and status/transport errors", async (t) => {
  const requests = [];
  let variant = "gzip";
  const v = version();
  v.sentences[0].path = "./sentences/a%?#.json";
  const server = createServer((req, res) => {
    requests.push([req.url, req.headers["accept-encoding"]]);
    if (req.url === "/latest/version.json") {
      res.end(JSON.stringify(v));
      return;
    }
    if (req.url === "/fixed/v1.0.1400/categories.json") {
      res.end(cats);
      return;
    }
    if (req.url !== "/fixed/v1.0.1400/sentences/a%25%3F%23.json") {
      res.writeHead(404).end();
      return;
    }
    if (variant === "404" || variant === "500") {
      res.writeHead(Number(variant)).end();
      return;
    }
    if (variant === "broken") {
      res.writeHead(200, {
        "Content-Length": sentences.length + 100,
        Connection: "close",
      });
      res.end(sentences);
      return;
    }
    if (variant === "badgzip") {
      res.writeHead(200, { "Content-Encoding": "gzip" });
      res.end(Buffer.from("broken"));
      return;
    }
    if (variant === "gzip") {
      res.writeHead(200, { "Content-Encoding": "gzip" });
      res.end(gzipSync(sentences));
      return;
    }
    res.end(sentences);
  });
  server.listen(0, "127.0.0.1");
  await once(server, "listening");
  t.after(async () => {
    server.closeAllConnections();
    await new Promise((resolve) => server.close(resolve));
  });
  const base = `http://127.0.0.1:${server.address().port}`;
  const bundle = await openBundle(
    {
      index: base + "/latest/version.json",
      files: base + "/fixed/v{bundle_version}/",
    },
    { chunkSize: 5 },
  );
  assert.equal(requests.length, 1);
  assert.deepEqual(await bundle.categories(), JSON.parse(cats));
  for (const encoding of ["gzip", "identity"]) {
    variant = encoding;
    assert.deepEqual(
      await collect(bundle.sentences("a")),
      JSON.parse(sentences),
    );
  }
  for (const failure of ["404", "500", "broken", "badgzip"]) {
    variant = failure;
    await assert.rejects(
      collect(bundle.sentences("a")),
      errorCode(["404", "500"].includes(failure) ? "HttpStatus" : "Http"),
    );
  }
  assert.ok(requests.every(([, encoding]) => encoding === "gzip"));
});
test("schema exports resolve from built package", async () => {
  const path = import.meta.resolve(
    "@hitokoto/bundle-parser/json-schema/sentence.schema.json",
  );
  const schema = JSON.parse(await readFile(new URL(path), "utf8"));
  assert.ok(schema.$schema);
});
