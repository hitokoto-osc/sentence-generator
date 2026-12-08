use std::{error::Error, fmt};

/// A validated relative bundle path, without the optional leading `./`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct RecordPath<'a>(&'a str);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct InvalidRecordPath;

impl fmt::Display for InvalidRecordPath {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("invalid relative bundle path")
    }
}
impl Error for InvalidRecordPath {}

impl<'a> TryFrom<&'a str> for RecordPath<'a> {
    type Error = InvalidRecordPath;
    fn try_from(path: &'a str) -> Result<Self, Self::Error> {
        let relative = path.strip_prefix("./").unwrap_or(path);
        if relative.is_empty()
            || relative.starts_with('/')
            || relative.contains('\\')
            || relative
                .split('/')
                .any(|p| p.is_empty() || p == ".." || p == "." || p.contains(':'))
        {
            return Err(InvalidRecordPath);
        }
        Ok(Self(relative))
    }
}
impl<'a> RecordPath<'a> {
    pub fn as_relative(&self) -> &'a str {
        self.0
    }
}

#[cfg(test)]
mod tests {
    use super::RecordPath;

    #[test]
    fn validates_relative_paths() {
        for path in ["./sentences/a.json", "sentences/a.json"] {
            assert_eq!(
                RecordPath::try_from(path).unwrap().as_relative(),
                "sentences/a.json"
            );
        }
        for path in ["", "./", "/abs", "./../x", "a//b", "a/./b", "a\\b", "C:x"] {
            assert!(RecordPath::try_from(path).is_err(), "{path:?}");
        }
    }
}
