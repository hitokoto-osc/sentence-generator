use std::collections::HashSet;

use crate::bundle::category::CategoryUnitCollection;
use crate::bundle::hash::{category_hash, sentence_hash};
use crate::bundle::sentence::BundleSentenceCollection;
use crate::error::Result;

pub fn compare_and_update_categories(
    local: &mut CategoryUnitCollection,
    remote: &CategoryUnitCollection,
) -> Result<bool> {
    if local.len() != remote.len() {
        *local = remote.clone();
        return Ok(true);
    }

    let local_hashes = local.iter().map(category_hash).collect::<HashSet<_>>();
    let matched = remote
        .iter()
        .filter(|category| local_hashes.contains(&category_hash(category)))
        .count();

    if matched != remote.len() {
        *local = remote.clone();
        Ok(true)
    } else {
        Ok(false)
    }
}

pub fn compare_and_update_category_sentences(
    local: &mut BundleSentenceCollection,
    remote: &BundleSentenceCollection,
) -> Result<bool> {
    if local.len() != remote.len() {
        *local = remote.clone();
        return Ok(true);
    }

    let mut local_hashes = HashSet::with_capacity(local.len());
    for sentence in local.iter() {
        local_hashes.insert(sentence_hash(sentence)?);
    }

    let mut matched = 0usize;
    for sentence in remote.iter() {
        if local_hashes.contains(&sentence_hash(sentence)?) {
            matched += 1;
        }
    }

    if matched != remote.len() {
        *local = remote.clone();
        Ok(true)
    } else {
        Ok(false)
    }
}
