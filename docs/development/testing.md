# Testing

Put pure unit tests in the owning module; use integration tests for boundary contracts.
Use per-test temporary directories, in-memory databases or disposable service containers.
Do not read real configuration, connect to production, or synchronize through arbitrary sleeps.
Assert meaningful values and concrete errors. Reproduce bugs before fixing them.
Golden fixtures record byte-level Go compatibility, including escaping, field order and whitespace.
Verify bindings against fixtures and check generated files for drift.

## Commands

The default suite uses SQLite and temporary bare Git repositories and does
not access the network or production data. Run integration tests against
disposable MySQL 8 and PostgreSQL instances only, using database name
hitokoto_test:

```sh
export HITOKOTO_TEST_MYSQL=mysql://root@127.0.0.1:3306/hitokoto_test
export HITOKOTO_TEST_POSTGRES=postgres://postgres@127.0.0.1:5432/hitokoto_test
cargo test -p hitokoto-sentence-generator --test mysql_timezone -- --ignored
cargo test -p hitokoto-sentence-generator --test store_sqlite -- --ignored
```

The timezone probe changes the disposable MySQL global time zone to +08:00;
run it before the shared storage tests. Never run these tests against an
existing database. The CI workflow starts and tears down both service containers.
