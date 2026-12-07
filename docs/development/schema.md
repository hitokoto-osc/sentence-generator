# Schema

Bundle protocol types live in crates/bundle-schema. Field order and wire names are part of the protocol.
Nullable from_who must be present. Millisecond integers export to JavaScript numbers.
Generate bindings from Rust types; never edit generated files. Changing wire types requires golden and schema validation.
