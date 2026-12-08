use std::marker::PhantomData;

use base64::{Engine as _, engine::general_purpose::STANDARD};
use hitokoto_bundle_schema::v1::Sentence;
use serde::de::DeserializeOwned;
use sha2::{Digest, Sha256};

use crate::{
    Limits, ParseError,
    frame::{ArrayFramer, FrameError},
};

/// Expected integrity values apply to the decompressed, original file bytes.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Expected {
    pub sha256: Option<String>,
    pub size: Option<u64>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DecodedSummary {
    pub sha256: String,
    pub size: u64,
    pub count: u64,
}

impl Expected {
    pub(crate) fn verify(&self, location: &str, size: u64, digest: &str) -> Result<(), ParseError> {
        if let Some(expected) = self.size
            && expected != size
        {
            return Err(ParseError::SizeMismatch {
                location: location.into(),
                expected,
                actual: size,
            });
        }
        if let Some(expected) = &self.sha256
            && expected != digest
        {
            return Err(ParseError::IntegrityMismatch {
                location: location.into(),
                expected: expected.clone(),
                actual: digest.into(),
            });
        }
        Ok(())
    }
}

pub struct ElementDecoder<T> {
    framer: ArrayFramer,
    hash: Sha256,
    count: u64,
    expected: Expected,
    location: String,
    marker: PhantomData<T>,
}

fn frame_error(error: FrameError, location: &str, index: u64) -> ParseError {
    match error {
        FrameError::Grammar { offset, kind } => ParseError::Frame {
            location: location.into(),
            offset,
            kind,
        },
        FrameError::TooLarge { limit } => ParseError::ElementTooLarge {
            location: location.into(),
            index,
            limit,
        },
    }
}

impl<T: DeserializeOwned> ElementDecoder<T> {
    pub fn try_new(
        location: impl Into<String>,
        limits: Limits,
        expected: Expected,
    ) -> Result<Self, ParseError> {
        let limits = limits.validate()?;
        Ok(Self {
            framer: ArrayFramer::new(limits.max_element_bytes),
            hash: Sha256::new(),
            count: 0,
            expected,
            location: location.into(),
            marker: PhantomData,
        })
    }
    pub fn next_element(&mut self, input: &mut &[u8]) -> Result<Option<T>, ParseError> {
        let original = *input;
        let (consumed, result) = self
            .framer
            .next_element(original)
            .map_err(|error| frame_error(error, &self.location, self.count))?;
        self.hash.update(&original[..consumed]);
        *input = &original[consumed..];
        let decoded = result.map(serde_json::from_slice).transpose();
        let decoded = decoded.map_err(|source| ParseError::Element {
            location: self.location.clone(),
            index: self.count,
            offset: self.framer.element_offset(),
            source,
        })?;
        if decoded.is_some() {
            self.count += 1;
        }
        Ok(decoded)
    }
    pub fn finish(self) -> Result<DecodedSummary, ParseError> {
        let size = self.framer.offset();
        self.framer
            .finish()
            .map_err(|error| frame_error(error, &self.location, self.count))?;
        let sha256 = STANDARD.encode(self.hash.finalize());
        self.expected.verify(&self.location, size, &sha256)?;
        Ok(DecodedSummary {
            sha256,
            size,
            count: self.count,
        })
    }
}

/// Incremental decoder with optional category checking.
pub struct SentenceDecoder {
    inner: ElementDecoder<Sentence>,
    key: Option<String>,
}
impl SentenceDecoder {
    pub fn try_new(
        location: impl Into<String>,
        limits: Limits,
        expected: Expected,
        key: Option<String>,
    ) -> Result<Self, ParseError> {
        Ok(Self {
            inner: ElementDecoder::try_new(location, limits, expected)?,
            key,
        })
    }
    pub fn next_element(&mut self, input: &mut &[u8]) -> Result<Option<Sentence>, ParseError> {
        let sentence = self.inner.next_element(input)?;
        if let (Some(sentence), Some(key)) = (&sentence, &self.key)
            && sentence.r#type != *key
        {
            return Err(ParseError::TypeMismatch {
                location: self.inner.location.clone(),
                index: self.inner.count - 1,
                expected: key.clone(),
                found: sentence.r#type.clone(),
            });
        }
        Ok(sentence)
    }
    pub fn finish(self) -> Result<DecodedSummary, ParseError> {
        self.inner.finish()
    }
}
