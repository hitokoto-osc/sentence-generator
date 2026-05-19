use hitokoto_sentence_generator::bundle::category::CategoryUnit;
use hitokoto_sentence_generator::bundle::diff::{
    compare_and_update_categories, compare_and_update_category_sentences,
};
use hitokoto_sentence_generator::bundle::sentence::BundleSentence;
use hitokoto_sentence_generator::db::models::{Category, Sentence};
use time::OffsetDateTime;

#[test]
fn categories_equal_equal_reports_no_change() {
    let remote = vec![CategoryUnit::from(category(1, "a", "Anime"))];
    let mut local = remote.clone();

    assert!(!compare_and_update_categories(&mut local, &remote).unwrap());
    assert_eq!(local, remote);
}

#[test]
fn categories_equal_different_updates_local() {
    let remote = vec![CategoryUnit::from(category(1, "a", "Anime"))];
    let mut local = vec![CategoryUnit::from(category(1, "a", "Novel"))];

    assert!(compare_and_update_categories(&mut local, &remote).unwrap());
    assert_eq!(local, remote);
}

#[test]
fn categories_add_remove_updates_local() {
    let remote = vec![
        CategoryUnit::from(category(1, "a", "Anime")),
        CategoryUnit::from(category(2, "b", "Comic")),
    ];
    let mut local = vec![CategoryUnit::from(category(1, "a", "Anime"))];

    assert!(compare_and_update_categories(&mut local, &remote).unwrap());
    assert_eq!(local, remote);
}

#[test]
fn categories_empty_reports_no_change() {
    let remote: Vec<CategoryUnit> = Vec::new();
    let mut local: Vec<CategoryUnit> = Vec::new();

    assert!(!compare_and_update_categories(&mut local, &remote).unwrap());
}

#[test]
fn sentences_equal_equal_reports_no_change() {
    let remote = vec![BundleSentence::from(sentence(1, "a", "hello"))];
    let mut local = remote.clone();

    assert!(!compare_and_update_category_sentences(&mut local, &remote).unwrap());
    assert_eq!(local, remote);
}

#[test]
fn sentences_equal_different_updates_local() {
    let remote = vec![BundleSentence::from(sentence(1, "a", "hello"))];
    let mut local = vec![BundleSentence::from(sentence(1, "a", "changed"))];

    assert!(compare_and_update_category_sentences(&mut local, &remote).unwrap());
    assert_eq!(local, remote);
}

#[test]
fn sentences_add_remove_updates_local() {
    let remote = vec![
        BundleSentence::from(sentence(1, "a", "hello")),
        BundleSentence::from(sentence(2, "a", "world")),
    ];
    let mut local = vec![BundleSentence::from(sentence(1, "a", "hello"))];

    assert!(compare_and_update_category_sentences(&mut local, &remote).unwrap());
    assert_eq!(local, remote);
}

#[test]
fn sentences_empty_reports_no_change() {
    let remote: Vec<BundleSentence> = Vec::new();
    let mut local: Vec<BundleSentence> = Vec::new();

    assert!(!compare_and_update_category_sentences(&mut local, &remote).unwrap());
}

fn category(id: i64, key: &str, name: &str) -> Category {
    Category {
        id,
        name: name.to_string(),
        desc: format!("{name} category"),
        key: key.to_string(),
        created_at: OffsetDateTime::UNIX_EPOCH,
        updated_at: OffsetDateTime::UNIX_EPOCH,
    }
}

fn sentence(id: i64, key: &str, hitokoto: &str) -> Sentence {
    Sentence {
        id,
        uuid: format!("uuid-{id}"),
        hitokoto: hitokoto.to_string(),
        r#type: key.to_string(),
        from: "source".to_string(),
        from_who: None,
        creator: "creator".to_string(),
        creator_uid: 1,
        reviewer: 1,
        commit_from: "web".to_string(),
        created_at: "2020-01-01 00:00:00".to_string(),
    }
}
