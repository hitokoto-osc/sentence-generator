import {
  createCustomReader,
  createHttpReader,
  openBundleWithReader,
  type BrowserSource,
  type Bundle,
  type Options,
} from "./core.js";
import { Sha256 } from "./sha256.js";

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
  BrowserSource,
  BrowserSource as Source,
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

export async function openBundle(
  source: BrowserSource,
  options: Options = {},
): Promise<Bundle> {
  const reader =
    "source" in source
      ? createCustomReader(source.source)
      : createHttpReader(source, false);
  return openBundleWithReader(reader, () => new Sha256(), options);
}
