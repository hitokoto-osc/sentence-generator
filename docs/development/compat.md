# Compatibility

Protocol 1.0.0 follows Go sentence-generator's CLI, nested TOML and SENTENCE*GENERATOR* environment variables.
Bundle files are version.json, categories.json and sentences/{type}.json; relative record paths begin with ./.
JSON uses two spaces, Go HTML/Unicode escaping and no final newline. Category dates are RFC3339Nano, sentence timestamps are Unix seconds strings.
Compare category id/name/desc/key/path ignoring timestamps and order, and compare full sentence records ignoring order.
Go version metadata uses Unix milliseconds; release increments patch and emits build: vX and annotated release vX tags.
Intentional deviations: update changed category sentence timestamps (B1); refresh categories and sentences together (B2);
always reset and reload from disk (B3/B4); use ordinary file permissions (B5); keep secrets out of logs (B6);
no startup sleep (B7); bounded retry (B8); prefixed env examples (B9).
Old category files are retained.

## Notes and limitations

The CLI command names and flag semantics match Go; help layout uses Clap and
the version footer identifies Rust instead of Go. The v2 draft's flat keys
and .env autoload are not supported (D1); use nested TOML or process
environment. The SSH private-key configuration supports OpenSSH format;
other key formats can be handled by the system SSH agent. The Windows file
ACL behavior of temporary SSH identities depends on the host; use the agent
if OpenSSH rejects the file.

For an active category whose sentences have all been removed, write an empty
array when the category's data changes, rather than retaining stale sentences.
A file whose category was removed stays in the repository; orphan type
groups present in the database are still written and compared against their
existing files.

## Protocol 1.0.1

On the next natural content release, the generator emits protocol 1.0.1
and adds optional standard-base64 SHA-256 and byte-size fields to every
record in version.json. Digests cover the exact original JSON bytes
(before any HTTP content encoding). Old 1.0.0 bundles remain readable;
the generator and parser accept stable 1.0.x. No release is generated merely
to add metadata. Categories and sentence JSON bytes, timestamps, and paths
otherwise retain the 1.0.0 behavior.
