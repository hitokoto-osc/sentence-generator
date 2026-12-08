# Architecture

The workspace is split into pure bundle-schema (protocol data and JSON) and generator (configuration, storage, bundle I/O, git and orchestration).
The generator and streaming bundle-parser depend on the schema. The pure TypeScript package uses its generated bindings and JSON schemas; the Node package has no Rust or native runtime dependency. The schema depends on neither; generator does not use parser because its diff requires whole snapshots. The shared RecordPath validates relative record paths without I/O.
Storage reads database records and transforms them into schema snapshots; the pipeline works only with snapshots.
Use runtime table identifiers validated at the storage boundary and explicit dependency injection.
Per-round state is loaded from the synchronized disk repository, not retained across iterations.

## P0 spikes

- S1: SeaORM 2.0.4 EntityName::table_name returns a static name, so the proposed OnceLock is process-global and cannot accommodate independent source instances. Use the planned fallback: SeaORM FromQueryResult records with SeaQuery Alias and a validated per-source table name. SQLite probe reads two distinct tables successfully.
- S2: Specta rc.28 and specta-typescript 0.0.15 export required nullable from_who and rustdoc; a per-export i64-to-Number remapper gives non-null number (f64 override would allow null). Schemars 1.2.3 Serialize contract emits required nullable keys and date-time annotations. specta-jsonschema 0.0.6 emits required and nullable shapes, but does not infer date-time formats for String; keep Schemars and verify both outputs.
- S3: full version.json, categories.json and sentences/a.json from public bundle tag v1.0.1392 round-trip byte-for-byte (fixture files unmodified). Synthetic HTML, U+2028/U+2029 and emoji escape test passes.
- S4: disposable MySQL 8, global time zone +08:00, TIMESTAMP(6) 2020-05-15 10:52:50.929000. Go driver (original module version) outputs 2020-05-15T10:52:50.929Z. SeaORM/SQLx 0.9.1 defaults to +00:00 and outputs 2020-05-15T02:52:50.929Z. MySqlConnectOptions::timezone(None) retains +08:00 and OffsetDateTime decodes to the identical Go result. PrimitiveDateTime rejects TIMESTAMP. Use OffsetDateTime in legacy records and preserve server session zone. No production database was used.

## Implementation details

- The CLI derives live in the binary because Clap generates a broad lint allow
  incompatible with the library's forbid(clippy::unwrap_used). Both libraries
  retain forbid; the binary uses deny and handwritten code never unwraps.
- Database record projections normalize unsigned MySQL and narrower PostgreSQL
  integers to signed 64-bit values before checked conversion to the protocol's
  unsigned 32-bit fields. Numeric Unix seconds are read as strings just as Go
  scanned them into string fields. Test DDL covers unsigned MySQL identifiers.
- On a disposable fixture, Go upper/db returned a SQL Scan error for NULL into
  a required string, rather than converting it to empty. LegacyTransformer
  rejects required NULL fields with the record id and field. Optional from_who
  remains a required nullable wire key.
- MySQL and PostgreSQL take a read-only repeatable-read snapshot; SQLite uses
  its normal read transaction for local tests.

## MySQL 5.6 compatibility

Before releasing generator v2.0.0, the MySQL 5.6.51 image was tested with
nonempty fixture passwords (mysql_native_password), utf8mb4, +08:00 server
time zone, microsecond TIMESTAMP, and UINT32_MAX sentence IDs. The actual
generator CLI completed a no-push round against both the default image
(without SSL) and a separate disposable instance with a test certificate
and a remote account requiring SSL. The latter recorded completed SSL
accepts; no production data or credentials were involved and no generator
connection settings changed. The CI matrix now exercises MySQL 5.6 and 8
alongside PostgreSQL with an actual no-push generation.
