import { test } from "node:test";
import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { JsDecoder } from "../dist/engine.js";
import { ParseError } from "@hitokoto/bundle-parser";
const fixtures = new URL("../../../testdata/conformance/", import.meta.url);
const vectors = JSON.parse(
  await readFile(new URL("expected.json", fixtures), "utf8"),
);
for (const v of vectors)
  test("vector " + v.name, async () => {
    const bytes = await readFile(new URL(v.name + ".json", fixtures));
    for (let split = 0; split <= bytes.length; split++) {
      const decoder = new JsDecoder(v.limit ?? 65536, "a");
      const rows = [];
      try {
        rows.push(...decoder.push(bytes.subarray(0, split)));
        rows.push(...decoder.push(bytes.subarray(split)));
        decoder.finish();
        assert.equal(v.error, undefined, `split ${split}: expected error`);
        assert.equal(rows.length, v.count);
        if (v.count) {
          assert.equal(rows[0].uuid, v.first_uuid);
          assert.equal(rows.at(-1).uuid, v.last_uuid);
        }
      } catch (error) {
        assert.ok(error instanceof ParseError, `split ${split}: ${error}`);
        assert.equal(error.code, v.error, `split ${split}`);
      }
    }
  });
test("seeded random splits match published d.json", async () => {
  const bytes = await readFile(
    new URL(
      "../../../crates/bundle-parser/tests/fixtures/d.json",
      import.meta.url,
    ),
  );
  const expected = JSON.parse(bytes.toString());
  for (let seed = 1; seed <= 4; seed++) {
    let state = seed,
      offset = 0;
    const actual = [],
      decoder = new JsDecoder(65536, "d");
    while (offset < bytes.length) {
      state ^= state << 13;
      state ^= state >>> 17;
      state ^= state << 5;
      const n = 1 + ((state >>> 0) % 4096);
      actual.push(...decoder.push(bytes.subarray(offset, offset + n)));
      offset += n;
    }
    decoder.finish();
    assert.deepEqual(actual, expected);
  }
});
