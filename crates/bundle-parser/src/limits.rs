use crate::ParseError;

/// The maximum retained bytes of each kind, independently configurable.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Limits {
    pub chunk_size: usize,
    pub max_element_bytes: usize,
    pub max_index_bytes: usize,
}
impl Default for Limits {
    fn default() -> Self {
        Self {
            chunk_size: 16 * 1024,
            max_element_bytes: 64 * 1024,
            max_index_bytes: 1024 * 1024,
        }
    }
}
impl Limits {
    pub fn validate(self) -> Result<Self, ParseError> {
        for (field, value) in [
            ("chunk_size", self.chunk_size),
            ("max_element_bytes", self.max_element_bytes),
            ("max_index_bytes", self.max_index_bytes),
        ] {
            if value == 0 {
                return Err(ParseError::InvalidLimit { field });
            }
        }
        Ok(self)
    }
}
