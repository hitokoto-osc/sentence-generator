use hitokoto_bundle_schema::{
    json,
    v1::{Categories, Sentences, VersionData},
};
use serde::{Serialize, de::DeserializeOwned};

fn golden<T: DeserializeOwned + Serialize>(bytes: &[u8]) {
    let data: T = serde_json::from_slice(bytes).expect("valid fixture");
    assert_eq!(json::to_vec(&data).expect("serializable"), bytes);
}

#[test]
fn published_bundle_roundtrip() {
    golden::<Categories>(include_bytes!("fixtures/categories.json"));
    golden::<Sentences>(include_bytes!("fixtures/a.json"));
    golden::<VersionData>(include_bytes!("fixtures/version.json"));
}

#[test]
fn go_escapes() {
    assert_eq!(json::to_vec(&"<>&\u{2028}\u{2029}😀").unwrap(), br#""\u003c\u003e\u0026\u2028\u2029"#.iter().copied().chain("😀\"".bytes()).collect::<Vec<_>>());
}
