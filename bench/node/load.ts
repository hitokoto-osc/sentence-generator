import { createRequire } from "node:module";
import { readFileSync } from "node:fs";
import { JsDecoder } from "../../packages/bundle-parser/src/engine.ts";
import type { Engine } from "../../packages/bundle-parser/src/index.ts";
export type Loaded = {
  engine?: Engine;
  rust?: (
    url: string,
  ) => Promise<{
    keys(): string[];
    sentences(key: string): Promise<{ nextJson(): Promise<string> }>;
  }>;
};
export function napiLoaded(addon: any, variant: string): Loaded {
  if (variant === "N-rs") return { rust: addon.openHttp };
  return {
    engine: (limit, key) => {
      const d = new addon.Decoder(limit, key);
      return {
        push: (chunk) =>
          variant === "N-obj"
            ? d.pushObj(
                Buffer.from(chunk.buffer, chunk.byteOffset, chunk.byteLength),
              )
            : JSON.parse(
                d.pushJson(
                  Buffer.from(chunk.buffer, chunk.byteOffset, chunk.byteLength),
                ),
              ),
        finish: () => d.finish(),
      };
    },
  };
}
export function wasmLoaded(
  module: any,
  bytes: Uint8Array,
  variant: string,
): Loaded {
  module.initSync({ module: bytes });
  return {
    engine: (limit, key) => {
      const d = new module.Decoder(limit, key);
      return {
        push: (chunk) =>
          variant === "W-obj"
            ? d.push_obj(chunk)
            : JSON.parse(d.push_json(chunk)),
        finish: () => {
          try {
            d.finish();
          } finally {
            d.free();
          }
        },
      };
    },
  };
}
export async function load(variant: string): Promise<Loaded> {
  if (variant === "J")
    return { engine: (limit, key) => new JsDecoder(limit, key) };
  if (variant === "B0" || variant === "empty") return {};
  if (variant.startsWith("N-"))
    return napiLoaded(
      createRequire(import.meta.url)(
        variant === "N-rs"
          ? "./generated/parser-http.node"
          : "./generated/parser.node",
      ),
      variant,
    );
  const module = await import("./generated/parser.js");
  return wasmLoaded(
    module,
    readFileSync(new URL("./generated/parser_bg.wasm", import.meta.url)),
    variant,
  );
}
