use snafu::Snafu;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FrameErrorKind {
    ExpectedArray,
    ExpectedObject,
    ExpectedCommaOrEnd,
    TrailingComma,
    TrailingData,
    UnexpectedEof,
    ByteOrderMark,
}

#[derive(Debug, Snafu)]
#[non_exhaustive]
pub enum ParseError {
    #[snafu(display("I/O error at {location}: {source}"))]
    Io {
        location: String,
        source: std::io::Error,
    },
    #[snafu(display("invalid JSON frame at {location}, byte {offset}: {kind:?}"))]
    Frame {
        location: String,
        offset: u64,
        kind: FrameErrorKind,
    },
    #[snafu(display("invalid element {index} at {location}, byte {offset}: {source}"))]
    Element {
        location: String,
        index: u64,
        offset: u64,
        source: serde_json::Error,
    },
    #[snafu(display("element {index} at {location} exceeds {limit} bytes"))]
    ElementTooLarge {
        location: String,
        index: u64,
        limit: usize,
    },
    #[snafu(display("index at {location} exceeds {limit} bytes"))]
    IndexTooLarge { location: String, limit: usize },
    #[snafu(display("unsupported bundle protocol {version}"))]
    UnsupportedProtocol { version: String },
    #[snafu(display("invalid record path {path}"))]
    InvalidRecordPath { path: String },
    #[snafu(display("unknown category {key}"))]
    UnknownCategory { key: String },
    #[snafu(display("element {index} at {location} has type {found}, expected {expected}"))]
    TypeMismatch {
        location: String,
        index: u64,
        expected: String,
        found: String,
    },
    #[snafu(display("SHA256 mismatch at {location}: expected {expected}, actual {actual}"))]
    IntegrityMismatch {
        location: String,
        expected: String,
        actual: String,
    },
    #[snafu(display("caller integrity expectation conflicts with index at {location}"))]
    ConflictingExpected { location: String },
    #[snafu(display("size mismatch at {location}: expected {expected}, actual {actual}"))]
    SizeMismatch {
        location: String,
        expected: u64,
        actual: u64,
    },
    #[cfg(feature = "http")]
    #[snafu(display("HTTP error at {url}: {source}"))]
    Http { url: String, source: reqwest::Error },
    #[cfg(feature = "http")]
    #[snafu(display("HTTP status {status} at {url}"))]
    HttpStatus { url: String, status: u16 },
    #[cfg(feature = "http")]
    #[snafu(display("invalid HTTP URL or file-base template"))]
    InvalidUrl,
    #[snafu(display("invalid bundle version {version}"))]
    InvalidBundleVersion { version: String },
    #[snafu(display("duplicate category key {key}"))]
    DuplicateCategory { key: String },
    #[snafu(display("invalid index at {location}: {source}"))]
    Index {
        location: String,
        source: serde_json::Error,
    },
    #[snafu(display("limit {field} must be nonzero"))]
    InvalidLimit { field: &'static str },
}
