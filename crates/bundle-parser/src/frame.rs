use crate::FrameErrorKind;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum State {
    Start,
    First,
    Element,
    CommaOrEnd,
    AfterComma,
    End,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FrameError {
    Grammar { offset: u64, kind: FrameErrorKind },
    TooLarge { limit: usize },
}

/// Sans-I/O array framer. It borrows complete elements from a chunk and
/// copies only cross-chunk elements into a reusable scratch buffer.
pub struct ArrayFramer {
    state: State,
    depth: usize,
    in_string: bool,
    escaped: bool,
    offset: u64,
    element_offset: u64,
    element_bytes: usize,
    limit: usize,
    scratch: Vec<u8>,
}
fn whitespace(b: u8) -> bool {
    matches!(b, b' ' | b'\t' | b'\r' | b'\n')
}

impl ArrayFramer {
    pub fn new(max_element_bytes: usize) -> Self {
        Self {
            state: State::Start,
            depth: 0,
            in_string: false,
            escaped: false,
            offset: 0,
            element_offset: 0,
            element_bytes: 0,
            limit: max_element_bytes,
            scratch: Vec::new(),
        }
    }
    pub fn element_offset(&self) -> u64 {
        self.element_offset
    }
    pub fn offset(&self) -> u64 {
        self.offset
    }

    /// Consume some or all of `input`, returning at most one complete object.
    pub fn next_element<'a>(
        &'a mut self,
        input: &'a [u8],
    ) -> Result<(usize, Option<&'a [u8]>), FrameError> {
        let original = input;
        let mut start = if self.state == State::Element {
            Some(0)
        } else {
            None
        };
        for (i, &b) in original.iter().enumerate() {
            let off = self.offset;
            self.offset += 1;
            let grammar = |kind| FrameError::Grammar { offset: off, kind };
            match self.state {
                State::Start => {
                    if whitespace(b) {
                        continue;
                    }
                    if b == 0xef {
                        return Err(grammar(FrameErrorKind::ByteOrderMark));
                    }
                    if b != b'[' {
                        return Err(grammar(FrameErrorKind::ExpectedArray));
                    }
                    self.state = State::First;
                }
                State::First | State::AfterComma => {
                    if whitespace(b) {
                        continue;
                    }
                    if b == b']' {
                        if self.state == State::AfterComma {
                            return Err(grammar(FrameErrorKind::TrailingComma));
                        }
                        self.state = State::End;
                        continue;
                    }
                    if b != b'{' {
                        return Err(grammar(FrameErrorKind::ExpectedObject));
                    }
                    self.state = State::Element;
                    self.depth = 1;
                    self.in_string = false;
                    self.escaped = false;
                    self.element_offset = off;
                    self.element_bytes = 1;
                    self.scratch.clear();
                    start = Some(i);
                    if self.element_bytes > self.limit {
                        return Err(FrameError::TooLarge { limit: self.limit });
                    }
                }
                State::Element => {
                    self.element_bytes += 1;
                    if self.element_bytes > self.limit {
                        return Err(FrameError::TooLarge { limit: self.limit });
                    }
                    if self.in_string {
                        if self.escaped {
                            self.escaped = false;
                        } else if b == b'\\' {
                            self.escaped = true;
                        } else if b == b'"' {
                            self.in_string = false;
                        }
                    } else {
                        match b {
                            b'"' => self.in_string = true,
                            b'{' | b'[' => self.depth += 1,
                            b'}' | b']' => {
                                self.depth -= 1;
                                if self.depth == 0 {
                                    self.state = State::CommaOrEnd;
                                    let part =
                                        &original[start.expect("an open element has a start")..=i];
                                    if self.scratch.is_empty() {
                                        return Ok((i + 1, Some(part)));
                                    }
                                    self.scratch.extend_from_slice(part);
                                    return Ok((i + 1, Some(&self.scratch)));
                                }
                            }
                            _ => {}
                        }
                    }
                }
                State::CommaOrEnd => {
                    if whitespace(b) {
                        continue;
                    }
                    match b {
                        b',' => self.state = State::AfterComma,
                        b']' => self.state = State::End,
                        _ => return Err(grammar(FrameErrorKind::ExpectedCommaOrEnd)),
                    }
                }
                State::End => {
                    if !whitespace(b) {
                        return Err(grammar(FrameErrorKind::TrailingData));
                    }
                }
            }
        }
        if self.state == State::Element {
            self.scratch
                .extend_from_slice(&original[start.expect("an open element has a start")..]);
        }
        Ok((original.len(), None))
    }

    pub fn finish(self) -> Result<(), FrameError> {
        if self.state == State::End {
            Ok(())
        } else {
            Err(FrameError::Grammar {
                offset: self.offset,
                kind: FrameErrorKind::UnexpectedEof,
            })
        }
    }
}
