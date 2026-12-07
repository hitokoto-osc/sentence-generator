use std::{collections::HashMap, hash::Hash};

use hitokoto_bundle_schema::v1::{Categories, Category, Sentences};

fn multiset<T: Eq + Hash>(values: impl IntoIterator<Item = T>) -> HashMap<T, usize> {
    let mut counts = HashMap::new();
    for value in values {
        *counts.entry(value).or_insert(0) += 1;
    }
    counts
}
fn category_fingerprint(c: &Category) -> (u32, &str, &str, &str, &str) {
    (c.id, &c.name, &c.desc, &c.key, &c.path)
}

pub fn compare_and_update_categories(local: &mut Categories, remote: &Categories) -> bool {
    if multiset(local.iter().map(category_fingerprint))
        == multiset(remote.iter().map(category_fingerprint))
    {
        return false;
    }
    local.clone_from(remote);
    true
}
pub fn compare_and_update_category_sentences(local: &mut Sentences, remote: &Sentences) -> bool {
    if multiset(local.iter()) == multiset(remote.iter()) {
        return false;
    }
    local.clone_from(remote);
    true
}
