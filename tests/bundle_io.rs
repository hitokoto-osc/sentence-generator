use vfs::{MemoryFS, VfsPath};

use hitokoto_sentence_generator::bundle::category::CategoryUnit;
use hitokoto_sentence_generator::bundle::io::{
    read_category_list, read_category_sentences, read_version_json, write_pretty_json,
    write_version_json,
};
use hitokoto_sentence_generator::bundle::sentence::BundleSentence;
use hitokoto_sentence_generator::bundle::version::VersionData;
use hitokoto_sentence_generator::db::models::{Category, Sentence};
use time::OffsetDateTime;

#[test]
fn round_trips_version_categories_and_sentences() {
    let workdir = VfsPath::new(MemoryFS::new());
    workdir.join("sentences").unwrap().create_dir_all().unwrap();

    let mut version = VersionData::default_initial();
    let categories = vec![CategoryUnit::from(category("a"))];
    let sentences = vec![BundleSentence::from(sentence("a", "hello 世界"))];
    version.update_categories_record(&categories);

    write_version_json(&workdir, &version).unwrap();
    write_pretty_json(&workdir.join("categories.json").unwrap(), &categories).unwrap();
    write_pretty_json(&workdir.join("sentences/a.json").unwrap(), &sentences).unwrap();

    assert_eq!(read_version_json(&workdir).unwrap(), version);
    assert_eq!(read_category_list(&workdir, &version).unwrap(), categories);
    assert_eq!(
        read_category_sentences(&workdir, &categories[0]).unwrap(),
        sentences
    );
}

fn category(key: &str) -> Category {
    Category {
        id: 1,
        name: "Anime".to_string(),
        desc: "anime category".to_string(),
        key: key.to_string(),
        created_at: OffsetDateTime::UNIX_EPOCH,
        updated_at: OffsetDateTime::UNIX_EPOCH,
    }
}

fn sentence(key: &str, hitokoto: &str) -> Sentence {
    Sentence {
        id: 1,
        uuid: "uuid".to_string(),
        hitokoto: hitokoto.to_string(),
        r#type: key.to_string(),
        from: "source".to_string(),
        from_who: Some("author".to_string()),
        creator: "creator".to_string(),
        creator_uid: 1,
        reviewer: 1,
        commit_from: "web".to_string(),
        created_at: "2020-01-01 00:00:00".to_string(),
    }
}
