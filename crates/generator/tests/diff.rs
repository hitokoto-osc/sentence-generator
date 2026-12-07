#[path = "support/bundle.rs"]
mod fixtures;
use fixtures::{category, sentence};
use hitokoto_sentence_generator::bundle::diff::{
    compare_and_update_categories, compare_and_update_category_sentences,
};

#[test]
fn categories_ignore_order_and_timestamps() {
    let mut local = vec![category(1, "a", "Anime"), category(2, "b", "Comic")];
    let mut remote = vec![local[1].clone(), local[0].clone()];
    remote[0].updated_at = "2025-01-01T00:00:00Z".into();
    assert!(!compare_and_update_categories(&mut local, &remote));
    assert_eq!(local[0].key, "a");
    remote[1].name = "Novel".into();
    assert!(compare_and_update_categories(&mut local, &remote));
    assert_eq!(local, remote);
    assert!(compare_and_update_categories(&mut local, &vec![]));
}

#[test]
fn sentence_multiset_handles_order_changes_and_duplicates() {
    let a = sentence(1, "a", "hello");
    let b = sentence(2, "a", "world");
    let mut local = vec![a.clone(), b.clone()];
    assert!(!compare_and_update_category_sentences(
        &mut local,
        &vec![b, a.clone()]
    ));
    let remote = vec![a.clone(), a];
    assert!(compare_and_update_category_sentences(&mut local, &remote));
    assert_eq!(local, remote);
    assert!(compare_and_update_category_sentences(&mut local, &vec![]));
}
