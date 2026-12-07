use std::io::{ErrorKind, Read};

use hitokoto_bundle_schema::v1::Sentence;

use crate::{Expected, Limits, ParseError, SentenceDecoder};

/// A synchronous streaming iterator. Exhaust the iterator to validate trailing
/// data and integrity; elements yielded before completion are provisional.
pub struct SentenceIter<R> {
    reader: R,
    decoder: Option<SentenceDecoder>,
    buffer: Vec<u8>,
    start: usize,
    end: usize,
    location: String,
}
impl<R: Read> SentenceIter<R> {
    pub fn try_new(
        reader: R,
        location: impl Into<String>,
        limits: Limits,
        expected: Expected,
        key: Option<String>,
    ) -> Result<Self, ParseError> {
        let location = location.into();
        let decoder = SentenceDecoder::try_new(location.clone(), limits, expected, key)?;
        Ok(Self {
            reader,
            decoder: Some(decoder),
            buffer: vec![0; limits.chunk_size],
            start: 0,
            end: 0,
            location,
        })
    }
}
impl<R: Read> Iterator for SentenceIter<R> {
    type Item = Result<Sentence, ParseError>;
    fn next(&mut self) -> Option<Self::Item> {
        let decoder = self.decoder.as_mut()?;
        loop {
            if self.start < self.end {
                let mut input = &self.buffer[self.start..self.end];
                let result = decoder.next_element(&mut input);
                self.start = self.end - input.len();
                match result {
                    Ok(Some(item)) => return Some(Ok(item)),
                    Ok(None) => {}
                    Err(error) => {
                        self.decoder = None;
                        return Some(Err(error));
                    }
                }
            }
            if self.start == self.end {
                match self.reader.read(&mut self.buffer) {
                    Ok(0) => {
                        return self
                            .decoder
                            .take()
                            .expect("decoder exists before EOF")
                            .finish()
                            .err()
                            .map(Err);
                    }
                    Ok(n) => {
                        self.start = 0;
                        self.end = n;
                    }
                    Err(error) if error.kind() == ErrorKind::Interrupted => {}
                    Err(source) => {
                        self.decoder = None;
                        return Some(Err(ParseError::Io {
                            location: self.location.clone(),
                            source,
                        }));
                    }
                }
            }
        }
    }
}
impl<R: Read> std::iter::FusedIterator for SentenceIter<R> {}
