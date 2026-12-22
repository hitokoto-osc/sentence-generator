# hitokoto-bundle-schema

Read and write Hitokoto v1 sentence bundles with Serde. The `v1` module
defines `VersionData` for `version.json`, `Categories` for `categories.json`
and `Sentences` for each category file.

```toml
[dependencies]
hitokoto-bundle-schema = "1.0.0"
serde_json = "1"
```

```rust
use hitokoto_bundle_schema::v1::{RecordPath, VersionData};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let bytes = std::fs::read("version.json")?;
    let index: VersionData = serde_json::from_slice(&bytes)?;
    for record in index.sentences {
        let path = RecordPath::try_from(record.path.as_str())?;
        println!("{} {}", record.key, path.as_relative());
    }
    Ok(())
}
```

Use `json::to_vec` for the generator's Go-compatible indentation and escaping.
Protocol 1.0.1 adds optional `sha256` and `size` fields to file records.
Enable `specta` for type export or `schemars` for JSON Schema generation.
Both are off by default.
