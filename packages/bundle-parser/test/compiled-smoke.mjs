import { openBundle, ParseError } from "@hitokoto/bundle-parser";
const bundle = await openBundle({ dir: process.argv[2] });
const categories = await bundle.categories();
if (categories.length !== 12) throw Error("unexpected categories");
let count = 0;
for await (const row of bundle.sentences("d")) count++;
if (count !== 2027) throw Error("unexpected rows " + count);
try {
  for await (const _ of bundle.sentences("missing")) {
  }
  throw Error("missing category accepted");
} catch (e) {
  if (!(e instanceof ParseError) || e.code !== "UnknownCategory") throw e;
}
console.log("compiled smoke: " + count + " rows");
