use serde::{Deserialize, Serialize};

use crate::db::models::Sentence;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BundleSentence {
    #[serde(flatten)]
    pub sentence: Sentence,
    pub length: usize,
}

impl From<Sentence> for BundleSentence {
    fn from(sentence: Sentence) -> Self {
        let length = sentence.hitokoto.chars().count();
        Self { sentence, length }
    }
}

pub type BundleSentenceCollection = Vec<BundleSentence>;
