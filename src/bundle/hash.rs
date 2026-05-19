use md5::{Digest, Md5};

use crate::bundle::category::CategoryUnit;
use crate::bundle::sentence::BundleSentence;
use crate::error::Result;

pub fn category_hash(category: &CategoryUnit) -> String {
    let source = format!(
        "{}.{}.{}.{}.{}",
        category.category.id,
        category.category.name,
        category.path,
        category.category.key,
        category.category.desc
    );
    hex::encode(Md5::digest(source.as_bytes()))
}

pub fn sentence_hash(sentence: &BundleSentence) -> Result<String> {
    let bytes = serde_json::to_vec(sentence)?;
    Ok(hex::encode(Md5::digest(bytes)))
}
