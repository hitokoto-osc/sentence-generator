export type ParseErrorCode =
  | "Io"
  | "Http"
  | "HttpStatus"
  | "Index"
  | "InvalidUrl"
  | "ExpectedArray"
  | "ExpectedObject"
  | "ExpectedCommaOrEnd"
  | "TrailingComma"
  | "TrailingData"
  | "UnexpectedEof"
  | "ByteOrderMark"
  | "Element"
  | "ElementTooLarge"
  | "IndexTooLarge"
  | "UnsupportedProtocol"
  | "InvalidBundleVersion"
  | "InvalidRecordPath"
  | "UnknownCategory"
  | "DuplicateCategory"
  | "InvalidLimit"
  | "TypeMismatch"
  | "IntegrityMismatch"
  | "SizeMismatch"
  | "ConflictingExpected";

/** A stable machine-readable code; messages do not contain URL credentials. */
export class ParseError extends Error {
  readonly code: ParseErrorCode;
  readonly location?: string;
  readonly expected?: number | string;
  readonly actual?: number | string;

  constructor(
    code: ParseErrorCode,
    detail?: {
      location?: string;
      expected?: number | string;
      actual?: number | string;
    },
  ) {
    super(detail?.location ? `${code} at ${detail.location}` : code);
    this.name = "ParseError";
    this.code = code;
    this.location = detail?.location;
    this.expected = detail?.expected;
    this.actual = detail?.actual;
  }
}
