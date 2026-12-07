#![cfg(feature = "fs")]
use futures_util::StreamExt as _;
use hitokoto_bundle_parser::{Bundle, OpenOptions, ParseError, source::FsSource};
use std::fs;

#[tokio::test]
async fn local_bundle_is_lazy_and_repeatable() {
    let dir = tempfile::tempdir().unwrap();
    fs::write(
        dir.path().join("version.json"),
        include_bytes!("../../bundle-schema/tests/fixtures/version.json"),
    )
    .unwrap();
    let bundle = Bundle::open(FsSource::new(dir.path()), OpenOptions::default())
        .await
        .unwrap();
    assert_eq!(bundle.version().protocol_version, "1.0.0");
    assert!(matches!(
        bundle.categories().await,
        Err(ParseError::Io { .. })
    ));
    fs::write(
        dir.path().join("categories.json"),
        include_bytes!("../../bundle-schema/tests/fixtures/categories.json"),
    )
    .unwrap();
    assert_eq!(bundle.categories().await.unwrap().len(), 12);
    fs::create_dir(dir.path().join("sentences")).unwrap();
    fs::write(
        dir.path().join("sentences/d.json"),
        include_bytes!("fixtures/d.json"),
    )
    .unwrap();
    for _ in 0..2 {
        let stream = bundle.sentences("d").await.unwrap();
        let count = stream.map(|v| v.unwrap().length).count().await;
        assert_eq!(count, 2027);
    }
}
