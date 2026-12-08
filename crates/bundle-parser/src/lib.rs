#![cfg_attr(not(test), forbid(clippy::unwrap_used))]

//! Incremental bundle parsing with bounded retained input.
//! A decoded element is provisional until the stream finishes successfully;
//! an integrity mismatch is reported only after all bytes have been consumed.

pub mod decode;
pub mod error;
pub mod frame;
pub mod limits;
pub mod read;

pub use decode::{DecodedSummary, ElementDecoder, Expected, SentenceDecoder};
pub use error::{FrameErrorKind, ParseError};
pub use limits::Limits;
pub use read::SentenceIter;

#[cfg(feature = "async")]
pub mod bundle;
#[cfg(feature = "async")]
pub mod source;
#[cfg(feature = "async")]
pub use bundle::{Bundle, OpenOptions, SentenceStream};
