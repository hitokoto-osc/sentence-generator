use super::StoreError;

pub fn validate_identifier(identifier: &str) -> Result<&str, StoreError> {
    let mut chars = identifier.chars();
    if identifier.len() <= 64
        && chars
            .next()
            .is_some_and(|c| c.is_ascii_alphabetic() || c == '_')
        && chars.all(|c| c.is_ascii_alphanumeric() || c == '_')
    {
        Ok(identifier)
    } else {
        Err(StoreError::Identifier {
            identifier: identifier.into(),
        })
    }
}

#[derive(Debug, Clone)]
pub struct TableNames {
    categories: String,
    sentences: String,
}
impl TableNames {
    pub fn try_new(categories: &str, sentences: &str) -> Result<Self, StoreError> {
        Ok(Self {
            categories: validate_identifier(categories)?.into(),
            sentences: validate_identifier(sentences)?.into(),
        })
    }
    pub fn categories(&self) -> &str {
        &self.categories
    }
    pub fn sentences(&self) -> &str {
        &self.sentences
    }
}
