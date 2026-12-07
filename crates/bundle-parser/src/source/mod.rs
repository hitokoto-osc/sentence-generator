use bytes::Bytes;
use futures_core::Stream;
use hitokoto_bundle_schema::v1::RecordPath;

use crate::ParseError;

#[cfg(feature = "fs")]
mod fs;
#[cfg(feature = "fs")]
pub use fs::{FsBody, FsSource};
#[cfg(feature = "http")]
mod http;
#[cfg(feature = "http")]
pub use http::{HttpBody, HttpOptions, HttpSource};

/// A source receives the fixed version from the opened index.
#[derive(Debug, Clone, Copy)]
pub enum Location<'a> {
    Index,
    Record {
        path: RecordPath<'a>,
        bundle_version: &'a str,
    },
}

/// Statically dispatched source, with no hidden caches or retries.
#[expect(
    async_fn_in_trait,
    reason = "statically dispatched I/O; Send is not required for local callers"
)]
pub trait Source {
    type Body: Stream<Item = Result<Bytes, ParseError>> + Unpin;
    async fn open(
        &self,
        location: Location<'_>,
        chunk_size: usize,
    ) -> Result<Self::Body, ParseError>;
}
