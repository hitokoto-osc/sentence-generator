use hitokoto_bundle_schema::v1::{
    Categories, CategoriesRecord, Category, Sentence, SentenceRecord, Sentences, VersionData,
};
use schemars::{JsonSchema, generate::SchemaSettings};
use serde_json::Value;

fn schema<T: JsonSchema>() -> Value {
    serde_json::to_value(
        SchemaSettings::draft2020_12()
            .for_serialize()
            .into_generator()
            .into_root_schema_for::<T>(),
    )
    .unwrap()
}

fn verify<T: JsonSchema>(fixture: &[u8]) {
    let schema = schema::<T>();
    let data: Value = serde_json::from_slice(fixture).unwrap();
    let validator = jsonschema::validator_for(&schema).unwrap();
    assert!(validator.is_valid(&data), "{:?}", validator.validate(&data));
}

#[test]
fn fixture_validation() {
    verify::<Categories>(include_bytes!("fixtures/categories.json"));
    verify::<Sentences>(include_bytes!("fixtures/a.json"));
    verify::<VersionData>(include_bytes!("fixtures/version.json"));
}

fn required_all<T: JsonSchema>() {
    let schema = schema::<T>();
    let keys = schema["properties"]
        .as_object()
        .unwrap()
        .keys()
        .cloned()
        .collect::<std::collections::BTreeSet<_>>();
    let required = schema["required"]
        .as_array()
        .unwrap()
        .iter()
        .map(|v| v.as_str().unwrap().to_owned())
        .collect::<std::collections::BTreeSet<_>>();
    assert_eq!(keys, required);
}

#[test]
fn all_keys_required() {
    required_all::<Category>();
    required_all::<Sentence>();
    required_all::<CategoriesRecord>();
    required_all::<SentenceRecord>();
    required_all::<VersionData>();
    assert_eq!(
        schema::<Category>()["properties"]["created_at"]["format"],
        "date-time"
    );
    assert_eq!(
        schema::<Sentence>()["properties"]["from_who"]["type"],
        serde_json::json!(["string", "null"])
    );
}
