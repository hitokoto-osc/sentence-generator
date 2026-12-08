use std::{
    collections::HashSet,
    pin::Pin,
    task::{Context, Poll},
};

use base64::{Engine as _, engine::general_purpose::STANDARD};
use bytes::{Buf as _, Bytes};
use futures_core::Stream;
use futures_util::StreamExt as _;
use hitokoto_bundle_schema::v1::{Categories, RecordPath, Sentence, VersionData};
use serde::de::DeserializeOwned;
use sha2::{Digest, Sha256};

use crate::{
    DecodedSummary, Expected, Limits, ParseError, SentenceDecoder,
    source::{Location, Source},
};

#[derive(Debug, Clone, Copy, Default)]
pub struct OpenOptions {
    pub limits: Limits,
}

pub struct Bundle<S> {
    source: S,
    version: VersionData,
    limits: Limits,
}
fn path(value: &str) -> Result<RecordPath<'_>, ParseError> {
    RecordPath::try_from(value).map_err(|_| ParseError::InvalidRecordPath { path: value.into() })
}
fn expected_from_record(
    location: &str,
    sha256: &Option<String>,
    size: Option<u64>,
    supplied: Expected,
) -> Result<Expected, ParseError> {
    if sha256
        .as_ref()
        .zip(supplied.sha256.as_ref())
        .is_some_and(|(a, b)| a != b)
        || size.zip(supplied.size).is_some_and(|(a, b)| a != b)
    {
        return Err(ParseError::ConflictingExpected {
            location: location.into(),
        });
    }
    Ok(Expected {
        sha256: sha256.clone().or(supplied.sha256),
        size: size.or(supplied.size),
    })
}

async fn read_small<T: DeserializeOwned, B: Stream<Item = Result<Bytes, ParseError>> + Unpin>(
    mut body: B,
    location: &str,
    limit: usize,
    expected: Expected,
) -> Result<T, ParseError> {
    let mut data = Vec::new();
    while let Some(chunk) = body.next().await {
        let chunk = chunk?;
        if data.len().saturating_add(chunk.len()) > limit {
            return Err(ParseError::IndexTooLarge {
                location: location.into(),
                limit,
            });
        }
        data.extend_from_slice(&chunk);
    }
    if expected.sha256.is_some() || expected.size.is_some() {
        let digest = STANDARD.encode(Sha256::digest(&data));
        expected.verify(location, data.len() as u64, &digest)?;
    }
    serde_json::from_slice(&data).map_err(|source| ParseError::Index {
        location: location.into(),
        source,
    })
}

impl<S: Source> Bundle<S> {
    pub async fn open(source: S, options: OpenOptions) -> Result<Self, ParseError> {
        let limits = options.limits.validate()?;
        // A smaller read block keeps the small index's transient peak low.
        let body = source
            .open(Location::Index, limits.chunk_size.min(4096))
            .await?;
        let version: VersionData = read_small(
            body,
            "version.json",
            limits.max_index_bytes,
            Expected::default(),
        )
        .await?;
        if !semver::Version::parse(&version.protocol_version)
            .is_ok_and(|v| v.major == 1 && v.minor == 0 && v.pre.is_empty())
        {
            return Err(ParseError::UnsupportedProtocol {
                version: version.protocol_version,
            });
        }
        if semver::Version::parse(&version.bundle_version).is_err() {
            return Err(ParseError::InvalidBundleVersion {
                version: version.bundle_version,
            });
        }
        path(&version.categories.path)?;
        let mut keys = HashSet::with_capacity(version.sentences.len());
        for record in &version.sentences {
            path(&record.path)?;
            if !keys.insert(record.key.as_str()) {
                return Err(ParseError::DuplicateCategory {
                    key: record.key.clone(),
                });
            }
        }
        Ok(Self {
            source,
            version,
            limits,
        })
    }
    pub fn version(&self) -> &VersionData {
        &self.version
    }
    pub async fn categories(&self) -> Result<Categories, ParseError> {
        self.categories_with_expected(Expected::default()).await
    }
    pub async fn categories_with_expected(
        &self,
        expected: Expected,
    ) -> Result<Categories, ParseError> {
        let record = &self.version.categories;
        let expected = expected_from_record(&record.path, &record.sha256, record.size, expected)?;
        let body = self
            .source
            .open(
                Location::Record {
                    path: path(&record.path)?,
                    bundle_version: &self.version.bundle_version,
                },
                self.limits.chunk_size.min(4096),
            )
            .await?;
        let categories: Categories =
            read_small(body, &record.path, self.limits.max_index_bytes, expected).await?;
        for category in &categories {
            path(&category.path)?;
        }
        Ok(categories)
    }
    pub async fn sentences(&self, key: &str) -> Result<SentenceStream<S::Body>, ParseError> {
        self.sentences_with_expected(key, Expected::default()).await
    }
    pub async fn sentences_with_expected(
        &self,
        key: &str,
        expected: Expected,
    ) -> Result<SentenceStream<S::Body>, ParseError> {
        let record = self
            .version
            .sentences
            .iter()
            .find(|r| r.key == key)
            .ok_or_else(|| ParseError::UnknownCategory { key: key.into() })?;
        let expected = expected_from_record(&record.path, &record.sha256, record.size, expected)?;
        let body = self
            .source
            .open(
                Location::Record {
                    path: path(&record.path)?,
                    bundle_version: &self.version.bundle_version,
                },
                self.limits.chunk_size,
            )
            .await?;
        let decoder =
            SentenceDecoder::try_new(record.path.clone(), self.limits, expected, Some(key.into()))?;
        Ok(SentenceStream {
            body,
            decoder: Some(decoder),
            chunk: Bytes::new(),
            summary: None,
        })
    }
}

/// Each yielded element is provisional until the stream reaches EOF without error.
pub struct SentenceStream<B> {
    body: B,
    decoder: Option<SentenceDecoder>,
    chunk: Bytes,
    summary: Option<DecodedSummary>,
}
impl<B> SentenceStream<B> {
    pub fn summary(&self) -> Option<&DecodedSummary> {
        self.summary.as_ref()
    }
}
impl<B: Stream<Item = Result<Bytes, ParseError>> + Unpin> Stream for SentenceStream<B> {
    type Item = Result<Sentence, ParseError>;
    fn poll_next(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Option<Self::Item>> {
        let this = &mut *self;
        loop {
            let Some(decoder) = this.decoder.as_mut() else {
                return Poll::Ready(None);
            };
            if !this.chunk.is_empty() {
                let mut remaining = this.chunk.as_ref();
                let result = decoder.next_element(&mut remaining);
                let consumed = this.chunk.len() - remaining.len();
                this.chunk.advance(consumed);
                match result {
                    Ok(Some(item)) => return Poll::Ready(Some(Ok(item))),
                    Ok(None) => {}
                    Err(error) => {
                        this.decoder = None;
                        return Poll::Ready(Some(Err(error)));
                    }
                }
            }
            match Pin::new(&mut this.body).poll_next(cx) {
                Poll::Pending => return Poll::Pending,
                Poll::Ready(Some(Ok(chunk))) => this.chunk = chunk,
                Poll::Ready(Some(Err(error))) => {
                    this.decoder = None;
                    return Poll::Ready(Some(Err(error)));
                }
                Poll::Ready(None) => {
                    match this
                        .decoder
                        .take()
                        .expect("decoder present until EOF")
                        .finish()
                    {
                        Ok(summary) => {
                            this.summary = Some(summary);
                            return Poll::Ready(None);
                        }
                        Err(error) => return Poll::Ready(Some(Err(error))),
                    }
                }
            }
        }
    }
}
