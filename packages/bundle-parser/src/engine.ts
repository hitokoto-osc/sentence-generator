import type { Sentence } from "./types.js";
import { ParseError, type ParseErrorCode } from "./error.js";

export interface ChunkDecoder {
  push(chunk: Uint8Array): Sentence[];
  finish(): void;
}

const decoder = new TextDecoder("utf-8", { fatal: true, ignoreBOM: true });
const whitespace = (b: number) => b === 32 || b === 9 || b === 10 || b === 13;
function fail(kind: ParseErrorCode): never {
  throw new ParseError(kind);
}
const wellFormed = (v: unknown): v is string =>
  typeof v === "string" && v.isWellFormed();
const u32 = (v: unknown) =>
  typeof v === "number" && Number.isInteger(v) && v >= 0 && v <= 0xffffffff;
function sentence(bytes: Uint8Array, key?: string): Sentence {
  let value: Record<string, unknown>;
  try {
    value = JSON.parse(decoder.decode(bytes));
  } catch {
    return fail("Element");
  }
  if (!value || typeof value !== "object" || Array.isArray(value))
    fail("Element");
  if (
    !wellFormed(value.uuid) ||
    !wellFormed(value.hitokoto) ||
    !wellFormed(value.type) ||
    !wellFormed(value.from) ||
    !wellFormed(value.creator) ||
    !wellFormed(value.commit_from) ||
    !wellFormed(value.created_at) ||
    (value.from_who !== null && !wellFormed(value.from_who)) ||
    !u32(value.id) ||
    !u32(value.creator_uid) ||
    !u32(value.reviewer) ||
    !u32(value.length)
  )
    fail("Element");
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
            this.reserve(this.saved + part.length);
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
      this.reserve(this.saved + part.length);
      this.scratch!.set(part, this.saved);
      this.saved += part.length;
    }
    return output;
  }
  private reserve(size: number) {
    if ((this.scratch?.length ?? 0) >= size) return;
    const next = new Uint8Array(
      Math.min(
        this.limit,
        Math.max(size, 256, (this.scratch?.length ?? 0) * 2),
      ),
    );
    if (this.scratch) next.set(this.scratch.subarray(0, this.saved));
    this.scratch = next;
  }
  finish() {
    if (this.state !== "done") fail("UnexpectedEof");
  }
}
