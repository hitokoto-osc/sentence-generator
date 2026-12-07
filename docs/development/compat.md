# Compatibility

Protocol 1.0.0 follows Go sentence-generator's CLI, nested TOML and SENTENCE_GENERATOR_ environment variables.
Bundle files are version.json, categories.json and sentences/{type}.json; relative record paths begin with ./.
JSON uses two spaces, Go HTML/Unicode escaping and no final newline. Category dates are RFC3339Nano, sentence timestamps are Unix seconds strings.
Compare category id/name/desc/key/path ignoring timestamps and order, and compare full sentence records ignoring order.
Go version metadata uses Unix milliseconds; release increments patch and emits build: vX and annotated release vX tags.
Intentional deviations: update changed category sentence timestamps (B1); refresh categories and sentences together (B2);
always reset and reload from disk (B3/B4); use ordinary file permissions (B5); keep secrets out of logs (B6);
no startup sleep (B7); bounded retry (B8); prefixed env examples (B9).
Old category files are retained.
