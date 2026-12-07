use std::{fs, path::Path};

use hitokoto_bundle_schema::v1::{Categories, Category, Sentence, Sentences, VersionData};
use schemars::{JsonSchema, generate::SchemaSettings};
use specta::Types;
use specta_typescript::Typescript;

#[path = "support/ts_format.rs"]
mod ts_format;

fn export_schema<T: JsonSchema>(root: &Path, name: &str) {
    let schema = SchemaSettings::draft2020_12()
        .for_serialize()
        .into_generator()
        .into_root_schema_for::<T>();
    let mut value = serde_json::to_value(schema).expect("valid schema");
    value["$comment"] = serde_json::json!("Generated from Rust types. Do not edit.");
    let bytes = serde_json::to_string_pretty(&value).expect("serializable schema") + "\n";
    fs::write(root.join(format!("{name}.schema.json")), bytes).expect("write schema");
}

#[test]
fn export_bindings() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../bindings");
    fs::create_dir_all(root.join("typescript")).expect("create TS directory");
    fs::create_dir_all(root.join("json-schema")).expect("create schema directory");
    let types = Types::default()
        .register::<Category>()
        .register::<Sentence>()
        .register::<VersionData>();
    Typescript::default()
        .with_raw("export type Categories = Category[];\nexport type Sentences = Sentence[];\n")
        .export_to(
            root.join("typescript/bundle.ts"),
            &types,
            ts_format::TsFormat::default(),
        )
        .expect("export TypeScript");
    let root = root.join("json-schema");
    export_schema::<Category>(&root, "category");
    export_schema::<Categories>(&root, "categories");
    export_schema::<Sentence>(&root, "sentence");
    export_schema::<Sentences>(&root, "sentences");
    export_schema::<VersionData>(&root, "version");
}
