#[path = "support/ts_format.rs"]
mod ts_format;
use hitokoto_bundle_schema::v1::{Sentence, VersionData};
use schemars::generate::SchemaSettings;
use specta::Types;
use specta_typescript::Typescript;

#[test]
fn export_spike() {
    let types = Types::default()
        .register::<Sentence>()
        .register::<VersionData>();
    let ts = Typescript::default()
        .export(&types, ts_format::TsFormat::default())
        .unwrap();
    println!("{ts}");
    assert!(ts.contains("from_who: string | null"));
    assert!(ts.contains("updated_at: number,"));
    assert!(ts.contains("Source author, or null."));
    let schema = SchemaSettings::draft2020_12()
        .for_serialize()
        .into_generator()
        .into_root_schema_for::<Sentence>();
    let schema = serde_json::to_value(schema).unwrap();
    assert!(
        schema["required"]
            .as_array()
            .unwrap()
            .iter()
            .any(|x| x == "from_who")
    );
    assert_eq!(
        schema["properties"]["from_who"]["type"],
        serde_json::json!(["string", "null"])
    );
    println!(
        "specta schema: {}",
        specta_jsonschema::JsonSchema::default()
            .export_type::<Sentence>(specta_serde::Format)
            .unwrap()
    );
}
