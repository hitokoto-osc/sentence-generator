/// A sentence in protocol 1.0.0.
#[derive(Clone, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
pub struct Sentence {
    /// Sentence identifier.
    pub id: u32,
    /// Unique sentence identifier.
    pub uuid: String,
    /// Sentence text.
    pub hitokoto: String,
    /// Category key.
    pub r#type: String,
    /// Source work.
    pub from: String,
    /// Source author, or null.
    #[serde(deserialize_with = "serde::Deserialize::deserialize")]
    #[cfg_attr(feature = "specta", specta(type = Option<String>))]
    pub from_who: Option<String>,
    /// Submitter.
    pub creator: String,
    /// Submitter identifier.
    pub creator_uid: u32,
    /// Reviewer identifier.
    pub reviewer: u32,
    /// Submission channel.
    pub commit_from: String,
    /// Unix seconds as a decimal string.
    pub created_at: String,
    /// Unicode code point count.
    pub length: u32,
}

pub type Sentences = Vec<Sentence>;
