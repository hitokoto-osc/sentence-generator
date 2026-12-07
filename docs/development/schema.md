# Schema

Bundle protocol types live in crates/bundle-schema. Field order and wire names are part of the protocol.
Nullable from_who must be present. Millisecond integers export to JavaScript numbers.
Generate bindings from Rust types; never edit generated files. Changing wire types requires golden and schema validation.

## Refresh generated bindings

```sh
cargo test --locked -p hitokoto-bundle-schema --test export_bindings
cargo test --locked -p hitokoto-bundle-schema --test schema_validate
pnpm lint:bindings
git diff -- bindings/
```

The exporter uses the Schemars serialization contract, preserving nullable
required keys, and remaps only Specta i64 values to TypeScript numbers.
Never use floating-point overrides for integer timestamps: Specta maps
floating-point values to number or null.
