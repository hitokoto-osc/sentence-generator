const assert = require("node:assert/strict");
const { openBundle, ParseError } = require("@hitokoto/bundle-parser");
const types = require("@hitokoto/bundle-parser/types");

// Loading both ESM entry points synchronously also proves they have no top-level await.
assert.equal(typeof openBundle, "function");
assert.equal(typeof ParseError, "function");
assert.equal(typeof types, "object");

async function main() {
  const bundle = await openBundle({ dir: process.argv[2] });
  assert.equal((await bundle.categories()).length, 12);
  let count = 0;
  for await (const row of bundle.sentences("d")) count++;
  assert.equal(count, 2027);
  await assert.rejects(
    async () => {
      for await (const _ of bundle.sentences("missing")) {
      }
    },
    (error) => error instanceof ParseError && error.code === "UnknownCategory",
  );
  console.log("CommonJS require smoke: " + count + " rows");
}

main().catch((error) => {
  console.error(error);
  process.exitCode = 1;
});
