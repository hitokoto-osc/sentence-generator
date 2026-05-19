use crate::error::{HitokotoError, Result};

pub fn validate_identifier(identifier: &str) -> Result<&str> {
    let mut chars = identifier.chars();
    let Some(first) = chars.next() else {
        return Err(HitokotoError::BadIdentifier(identifier.to_string()));
    };

    if identifier.len() > 64 || !(first.is_ascii_alphabetic() || first == '_') {
        return Err(HitokotoError::BadIdentifier(identifier.to_string()));
    }

    if chars.all(|ch| ch.is_ascii_alphanumeric() || ch == '_') {
        Ok(identifier)
    } else {
        Err(HitokotoError::BadIdentifier(identifier.to_string()))
    }
}

pub fn quote_mysql(identifier: &str) -> Result<String> {
    Ok(format!("`{}`", validate_identifier(identifier)?))
}

pub fn quote_postgres(identifier: &str) -> Result<String> {
    Ok(format!("\"{}\"", validate_identifier(identifier)?))
}
