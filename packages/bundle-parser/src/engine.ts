import type { Sentence } from "../../../bindings/typescript/bundle.ts";

export interface ChunkDecoder {
  push(chunk: Uint8Array): Sentence[];
  finish(): void;
}

const decoder = new TextDecoder("utf-8", { fatal: true, ignoreBOM: true });
const whitespace = (b: number) => b === 32 || b === 9 || b === 10 || b === 13;
function fail(kind: string): never {
  throw new Error(kind);
}
function sentence(bytes: Uint8Array, key?: string): Sentence {
  let value: Record<string, unknown>;
  try {
    value = JSON.parse(decoder.decode(bytes));
  } catch {
    return fail("Element");
  }
  if (!value || typeof value !== "object" || Array.isArray(value))
    fail("Element");
  for (const name of [
    "uuid",
    "hitokoto",
    "type",
    "from",
    "creator",
    "commit_from",
    "created_at",
  ]) {
    const v = value[name];
    if (typeof v !== "string" || !v.isWellFormed()) fail("Element");
  }
  const author = value.from_who;
  if (author !== null && (typeof author !== "string" || !author.isWellFormed()))
    fail("Element");
  for (const name of ["id", "creator_uid", "reviewer", "length"]) {
    const v = value[name];
    if (
      typeof v !== "number" ||
      !Number.isInteger(v) ||
      v < 0 ||
      v > 0xffffffff
    )
      fail("Element");
  }
  if (key !== undefined && value.type !== key) fail("TypeMismatch");
  return value as unknown as Sentence;
}

export class JsDecoder implements ChunkDecoder {
  private state: "array" | "first" | "next" | "object" | "comma" | "done" =
    "array";
  private depth = 0;
  private string = false;
  private escape = false;
  private scratch?: Uint8Array;
  private saved = 0;
  private limit: number;
  private key?: string;
  constructor(limit = 65536, key?: string) {
    if (!Number.isSafeInteger(limit) || limit <= 0) fail("InvalidLimit");
    this.limit = limit;
    this.key = key;
  }
  push(chunk: Uint8Array): Sentence[] {
    const output: Sentence[] = [];
    let start = this.state === "object" ? 0 : -1;
    for (let i = 0; i < chunk.length; i++) {
      const b = chunk[i]!;
      if (this.state === "object") {
        if (this.string) {
          if (this.escape) this.escape = false;
          else if (b === 92) this.escape = true;
          else if (b === 34) this.string = false;
        } else {
          if (b === 34) this.string = true;
          else if (b === 123 || b === 91) this.depth++;
          else if (b === 125 || b === 93) this.depth--;
        }
        if (this.saved + i - start + 1 > this.limit) fail("ElementTooLarge");
        if (this.depth === 0) {
          const part = chunk.subarray(start, i + 1);
          let complete = part;
          if (this.saved) {
            this.scratch!.set(part, this.saved);
            complete = this.scratch!.subarray(0, this.saved + part.length);
          }
          output.push(sentence(complete, this.key));
          this.saved = 0;
          this.state = "comma";
          start = -1;
        }
        continue;
      }
      if (whitespace(b)) continue;
      switch (this.state) {
        case "array":
          if (b === 239) fail("ByteOrderMark");
          if (b !== 91) fail("ExpectedArray");
          this.state = "first";
          break;
        case "first":
        case "next":
          if (b === 93) {
            if (this.state === "next") fail("TrailingComma");
            this.state = "done";
            break;
          }
          if (b !== 123) fail("ExpectedObject");
          this.state = "object";
          this.depth = 1;
          this.string = false;
          this.escape = false;
          start = i;
          break;
        case "comma":
          if (b === 93) this.state = "done";
          else if (b === 44) this.state = "next";
          else fail("ExpectedCommaOrEnd");
          break;
        case "done":
          fail("TrailingData");
      }
    }
    if (this.state === "object") {
      const part = chunk.subarray(start);
      if (this.saved + part.length > this.limit) fail("ElementTooLarge");
      this.scratch ??= new Uint8Array(this.limit);
      this.scratch.set(part, this.saved);
      this.saved += part.length;
    }
    return output;
  }
  finish() {
    if (this.state !== "done") fail("UnexpectedEof");
  }
}
