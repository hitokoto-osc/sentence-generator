use std::{fs, path::Path};

use hitokoto_bundle_parser::{Expected, Limits, ParseError, SentenceDecoder, SentenceIter};
use hitokoto_bundle_schema::v1::{Sentence, Sentences};
use serde::Deserialize;

#[derive(Deserialize)]
struct Vector {
    name: String,
    count: Option<usize>,
    first_uuid: Option<String>,
    last_uuid: Option<String>,
    error: Option<String>,
    limit: Option<usize>,
}

fn decode(
    chunks: impl IntoIterator<Item = Vec<u8>>,
    limits: Limits,
) -> Result<Vec<Sentence>, ParseError> {
    let mut decoder =
        SentenceDecoder::try_new("fixture", limits, Expected::default(), Some("a".into()))?;
    let mut sentences = Vec::new();
    for chunk in chunks {
        let mut remaining = chunk.as_slice();
        while !remaining.is_empty() {
            if let Some(sentence) = decoder.next_element(&mut remaining)? {
                sentences.push(sentence);
            }
        }
    }
    decoder.finish()?;
    Ok(sentences)
}
fn kind(error: ParseError) -> String {
    match error {
        ParseError::Frame { kind, .. } => format!("{kind:?}"),
        ParseError::Element { .. } => "Element".into(),
        ParseError::ElementTooLarge { .. } => "ElementTooLarge".into(),
        ParseError::TypeMismatch { .. } => "TypeMismatch".into(),
        other => panic!("unexpected error {other:?}"),
    }
}
#[test]
fn shared_vectors_at_every_split() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../testdata/conformance");
    let vectors: Vec<Vector> =
        serde_json::from_slice(&fs::read(root.join("expected.json")).unwrap()).unwrap();
    for vector in vectors {
        let bytes = fs::read(root.join(format!("{}.json", vector.name))).unwrap();
        let limits = Limits {
            max_element_bytes: vector.limit.unwrap_or(Limits::default().max_element_bytes),
            ..Limits::default()
        };
        for split in 0..=bytes.len() {
            let chunks = [bytes[..split].to_vec(), bytes[split..].to_vec()];
            let result = decode(chunks, limits);
            if let Some(expected) = &vector.error {
                assert_eq!(
                    kind(result.unwrap_err()),
                    *expected,
                    "{} at split {split}",
                    vector.name
                );
            } else {
                let result = result.unwrap();
                assert_eq!(result.len(), vector.count.unwrap());
                assert_eq!(
                    result.first().map(|v| v.uuid.as_str()),
                    vector.first_uuid.as_deref()
                );
                assert_eq!(
                    result.last().map(|v| v.uuid.as_str()),
                    vector.last_uuid.as_deref()
                );
            }
        }
    }
}

#[test]
fn published_fixture_random_chunk_sizes() {
    let bytes = include_bytes!("../../bundle-schema/tests/fixtures/a.json");
    let expected: Sentences = serde_json::from_slice(bytes).unwrap();
    for initial_seed in 1..=8 {
        let mut seed = initial_seed;
        let mut chunks = Vec::new();
        let mut offset = 0;
        while offset < bytes.len() {
            seed = (seed * 48271) % 2147483647_u64;
            let chunk = (seed as usize % 4096) + 1;
            let next = (offset + chunk).min(bytes.len());
            chunks.push(bytes[offset..next].to_vec());
            offset = next;
        }
        assert_eq!(decode(chunks, Limits::default()).unwrap(), expected);
    }
}

#[test]
fn integrity_error_is_last_item_and_fused() {
    let bytes = include_bytes!("fixtures/d.json");
    let mut iter = SentenceIter::try_new(
        bytes.as_slice(),
        "fixture",
        Limits::default(),
        Expected {
            sha256: Some("wrong".into()),
            size: Some(bytes.len() as u64),
        },
        Some("d".into()),
    )
    .unwrap();
    let mut count = 0;
    while let Some(Ok(_)) = iter.next() {
        count += 1;
    }
    assert_eq!(count, 2027);
    assert!(iter.next().is_none());
    let iter = SentenceIter::try_new(
        bytes.as_slice(),
        "fixture",
        Limits::default(),
        Expected {
            sha256: Some("wrong".into()),
            size: Some(bytes.len() as u64),
        },
        None,
    )
    .unwrap();
    assert!(matches!(
        iter.last(),
        Some(Err(ParseError::IntegrityMismatch { .. }))
    ));
}
