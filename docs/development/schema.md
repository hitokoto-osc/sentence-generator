# Schema

Bundle protocol types live in crates/bundle-schema. The default build has no Specta or Schemars dependency; enable the respective optional features for bindings and schemas. Field order and wire names are part of the protocol.
Nullable from_who must be present. Millisecond integers export to JavaScript numbers.
Generate bindings from Rust types; never edit generated files. Changing wire types requires golden and schema validation.

## Refresh generated bindings

```sh
cargo test --locked -p hitokoto-bundle-schema --all-features --test export_bindings
cargo test --locked -p hitokoto-bundle-schema --all-features --test schema_validate
pnpm lint:bindings
git diff -- bindings/
```

The exporter uses the Schemars serialization contract, preserving nullable
required keys, and remaps Specta i64 and u64 values to TypeScript numbers.
Never use floating-point overrides for integer timestamps: Specta maps
floating-point values to number or null.

The decoder requires the nullable from_who key to be present; null is valid.

From protocol 1.0.1, CategoriesRecord and SentenceRecord carry optional
sha256 (standard base64) and size (original byte count) fields.
Absent values are omitted on serialization; old 1.0.0 files remain valid.

The Node package build copies bindings/typescript/bundle.ts verbatim into
src/types.ts and dist/types.d.ts, and copies the JSON schemas into dist.
Do not edit the package's generated types; regenerate via the Rust exporter
then run pnpm build:parser. CI checks source and emitted declaration bytes.
