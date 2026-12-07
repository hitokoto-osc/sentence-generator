use std::{
    fs,
    io::{self, Read},
    path::PathBuf,
};

use hitokoto_bundle_parser::{Expected, Limits, SentenceIter};
use hitokoto_bundle_schema::v1::Sentences;

pub fn fixture() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/d.json")
}

pub fn baseline() -> usize {
    let path = fixture();
    let profiler = dhat::Profiler::builder().testing().build();
    let bytes = fs::read(path).unwrap();
    let sentences: Sentences = serde_json::from_slice(&bytes).unwrap();
    assert_eq!(sentences.len(), 2027);
    std::hint::black_box(sentences.iter().map(|s| s.length as u64).sum::<u64>());
    let peak = dhat::HeapStats::get().max_bytes;
    drop(sentences);
    drop(bytes);
    drop(profiler);
    peak
}

pub fn stream<R: Read>(reader: R, expected_count: usize) -> usize {
    let profiler = dhat::Profiler::builder().testing().build();
    let iterator = SentenceIter::try_new(
        reader,
        "fixture",
        Limits::default(),
        Expected::default(),
        None,
    )
    .unwrap();
    let mut count = 0;
    let mut length = 0u64;
    for item in iterator {
        count += 1;
        length += item.unwrap().length as u64;
    }
    assert_eq!(count, expected_count);
    std::hint::black_box(length);
    let peak = dhat::HeapStats::get().max_bytes;
    drop(profiler);
    peak
}

/// Produce an array from a single compact row without materializing it.
pub struct Repeated {
    row: &'static [u8],
    total: usize,
    index: usize,
    position: usize,
    state: u8,
}
impl Repeated {
    pub fn new(row: &'static [u8], total: usize) -> Self {
        Self {
            row,
            total,
            index: 0,
            position: 0,
            state: 0,
        }
    }
}
impl Read for Repeated {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        let mut written = 0;
        while written < buf.len() {
            match self.state {
                0 => {
                    buf[written] = b'[';
                    written += 1;
                    self.state = if self.total == 0 { 3 } else { 1 };
                }
                1 => {
                    let n = (buf.len() - written).min(self.row.len() - self.position);
                    buf[written..written + n]
                        .copy_from_slice(&self.row[self.position..self.position + n]);
                    written += n;
                    self.position += n;
                    if self.position == self.row.len() {
                        self.index += 1;
                        self.position = 0;
                        self.state = if self.index == self.total { 3 } else { 2 };
                    }
                }
                2 => {
                    buf[written] = b',';
                    written += 1;
                    self.state = 1;
                }
                3 => {
                    buf[written] = b']';
                    written += 1;
                    self.state = 4;
                }
                _ => break,
            }
        }
        Ok(written)
    }
}
