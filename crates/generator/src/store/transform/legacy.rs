use hitokoto_bundle_schema::v1::{Category, Sentence};
use time::{OffsetDateTime, format_description::well_known::Rfc3339};

use crate::store::{
    RecordTransformer, TransformError,
    record::legacy::{category::CategoryRecord, sentence::SentenceRecord},
};

#[derive(Debug, Clone, Copy, Default)]
pub struct LegacyTransformer;

fn date(value: OffsetDateTime) -> Result<String, time::error::Format> {
    value.format(&Rfc3339)
}

impl RecordTransformer for LegacyTransformer {
    type CategoryRecord = CategoryRecord;
    type SentenceRecord = SentenceRecord;
    fn category(&self, r: CategoryRecord) -> Result<Category, TransformError> {
        let error = |field| TransformError {
            table: "categories",
            id: r.id,
            field,
        };
        // Reject path separators and traversal: the key is also a file name.
        if r.key.is_empty()
            || !r
                .key
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')
        {
            return Err(error("key"));
        }
        let path = format!("./sentences/{}.json", r.key);
        Ok(Category {
            id: r.id.try_into().map_err(|_| error("id"))?,
            name: r.name,
            desc: r.desc.ok_or_else(|| error("desc"))?,
            key: r.key,
            created_at: date(r.created_at).map_err(|_| error("created_at"))?,
            updated_at: date(r.updated_at).map_err(|_| error("updated_at"))?,
            path,
        })
    }

    fn sentence(&self, r: SentenceRecord) -> Result<Sentence, TransformError> {
        let error = |field| TransformError {
            table: "sentences",
            id: r.id,
            field,
        };
        if r.r#type.is_empty()
            || !r
                .r#type
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')
        {
            return Err(error("type"));
        }
        let length = r
            .hitokoto
            .chars()
            .count()
            .try_into()
            .map_err(|_| error("length"))?;
        // The legacy column is a string containing seconds; retain its exact representation.
        r.created_at
            .parse::<i64>()
            .map_err(|_| error("created_at"))?;
        Ok(Sentence {
            id: r.id.try_into().map_err(|_| error("id"))?,
            uuid: r.uuid.ok_or_else(|| error("uuid"))?,
            hitokoto: r.hitokoto,
            r#type: r.r#type,
            from: r.from,
            from_who: r.from_who,
            creator: r.creator.ok_or_else(|| error("creator"))?,
            creator_uid: r
                .creator_uid
                .ok_or_else(|| error("creator_uid"))?
                .try_into()
                .map_err(|_| error("creator_uid"))?,
            reviewer: r.reviewer.try_into().map_err(|_| error("reviewer"))?,
            commit_from: r.commit_from,
            created_at: r.created_at,
            length,
        })
    }
}
