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

#[tokio::test]
async fn index_integrity_is_automatic() {
    use base64::{Engine as _, engine::general_purpose::STANDARD};
    use sha2::{Digest, Sha256};
    let dir = tempfile::tempdir().unwrap();
    let mut version: hitokoto_bundle_schema::v1::VersionData = serde_json::from_slice(
        include_bytes!("../../bundle-schema/tests/fixtures/version.json"),
    )
    .unwrap();
    version.protocol_version = "1.0.1".into();
    let cats = include_bytes!("../../bundle-schema/tests/fixtures/categories.json");
    let data = include_bytes!("fixtures/d.json");
    version.categories.sha256 = Some(STANDARD.encode(Sha256::digest(cats)));
    version.categories.size = Some(cats.len() as u64);
    let record = version.sentences.iter_mut().find(|r| r.key == "d").unwrap();
    record.sha256 = Some(STANDARD.encode(Sha256::digest(data)));
    record.size = Some(data.len() as u64);
    fs::write(
        dir.path().join("version.json"),
        serde_json::to_vec(&version).unwrap(),
    )
    .unwrap();
    fs::write(dir.path().join("categories.json"), cats).unwrap();
    fs::create_dir(dir.path().join("sentences")).unwrap();
    fs::write(dir.path().join("sentences/d.json"), data).unwrap();
    let bundle = Bundle::open(FsSource::new(dir.path()), OpenOptions::default())
        .await
        .unwrap();
    assert_eq!(bundle.categories().await.unwrap().len(), 12);
    let mut stream = bundle.sentences("d").await.unwrap();
    while let Some(item) = stream.next().await {
        item.unwrap();
    }
    assert_eq!(stream.summary().unwrap().count, 2027);
    let mut tampered = data.to_vec();
    // Original file starts with JSON whitespace; preserve size and validity.
    let whitespace = tampered.iter_mut().find(|b| **b == b' ').unwrap();
    *whitespace = b'\t';
    fs::write(dir.path().join("sentences/d.json"), &tampered).unwrap();
    let mut stream = bundle.sentences("d").await.unwrap();
    let mut count = 0;
    while let Some(item) = stream.next().await {
        match item {
            Ok(_) => count += 1,
            Err(error) => {
                assert!(matches!(error, ParseError::IntegrityMismatch { .. }));
                assert_eq!(count, 2027);
                assert!(stream.next().await.is_none());
                return;
            }
        }
    }
    panic!("missing automatic integrity error");
}
