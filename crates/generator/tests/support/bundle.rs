use hitokoto_bundle_schema::v1::{Category, Sentence};

pub fn category(id: u32, key: &str, name: &str) -> Category {
    Category {
        id,
        name: name.into(),
        desc: "description".into(),
        key: key.into(),
        created_at: "2020-05-15T10:52:50.929Z".into(),
        updated_at: "2020-05-15T10:52:50.929Z".into(),
        path: format!("./sentences/{key}.json"),
    }
}
pub fn sentence(id: u32, key: &str, text: &str) -> Sentence {
    Sentence {
        id,
        uuid: format!("uuid-{id}"),
        hitokoto: text.into(),
        r#type: key.into(),
        from: "source".into(),
        from_who: None,
        creator: "creator".into(),
        creator_uid: 0,
        reviewer: 0,
        commit_from: "web".into(),
        created_at: "1468605909".into(),
        length: text.chars().count().try_into().unwrap(),
    }
}
