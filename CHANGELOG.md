# Changelog

All notable changes to this project will be documented in this file.

## [2.2.0] - 2026-12-12

### <!-- 1 -->✨ Features

- **generator:** Use native TLS for legacy MySQL connections by @greenhat616 in [#159](https://github.com/hitokoto-osc/sentence-generator/pull/159)
- **generator:** Add database.ssl_mode configuration option by @freejishu in [#158](https://github.com/hitokoto-osc/sentence-generator/pull/158)

**Full Changelog**: https://github.com/hitokoto-osc/sentence-generator/compare/v2.1.0...v2.2.0

## [2.1.0] - 2026-12-08

### <!-- 1 -->✨ Features

- **release:** Record npm parser changelog and GitHub release by @greenhat616 in [#155](https://github.com/hitokoto-osc/sentence-generator/pull/155)
- **release:** Record generator changelog and release notes by @greenhat616 in [#154](https://github.com/hitokoto-osc/sentence-generator/pull/154)
- **release:** Configure scoped changelogs and history by @greenhat616 in [#153](https://github.com/hitokoto-osc/sentence-generator/pull/153)
- **parser:** Pure TypeScript package and RSS gate by @greenhat616 in [#145](https://github.com/hitokoto-osc/sentence-generator/pull/145)
- **parser:** Lazy FS/HTTP sources and integrity by @greenhat616 in [#144](https://github.com/hitokoto-osc/sentence-generator/pull/144)
- **parser:** Bounded sans-IO and synchronous reader by @greenhat616 in [#143](https://github.com/hitokoto-osc/sentence-generator/pull/143)
- **bundle:** Protocol 1.0.1 checksum metadata by @greenhat616 in [#142](https://github.com/hitokoto-osc/sentence-generator/pull/142)

### <!-- 2 -->🐛 Bug Fixes

- **parser:** Expose ESM entry points to CommonJS require by @greenhat616 in [#150](https://github.com/hitokoto-osc/sentence-generator/pull/150)
- **release:** Publish parser tarball via local path by @greenhat616 in [#149](https://github.com/hitokoto-osc/sentence-generator/pull/149)

### <!-- 3 -->📚 Documentation

- Refresh bilingual generator and parser READMEs by @greenhat616 in [#152](https://github.com/hitokoto-osc/sentence-generator/pull/152)

### <!-- 5 -->🔨 Refactoring

- **schema:** Optional exporters and shared RecordPath by @greenhat616 in [#141](https://github.com/hitokoto-osc/sentence-generator/pull/141)

### <!-- 8 -->🧹 Maintenance

- **release:** Use npm trusted publishing without token by @greenhat616 in [#151](https://github.com/hitokoto-osc/sentence-generator/pull/151)
- **release:** Parser npm publication preparation by @greenhat616 in [#147](https://github.com/hitokoto-osc/sentence-generator/pull/147)
- **parser:** Benchmark and five-platform compiled smoke by @greenhat616 in [#146](https://github.com/hitokoto-osc/sentence-generator/pull/146)

**Full Changelog**: https://github.com/hitokoto-osc/sentence-generator/compare/v2.0.0...v2.1.0

## [2.0.0] - 2026-12-07

### <!-- 0 -->💥 Breaking Changes

- Replace the Go implementation with the Rust rewrite by @greenhat616

### <!-- 1 -->✨ Features

- Establish Rust workspace and bundle protocol schema by @greenhat616
- Introduce vfs abstraction for bundle I/O layer by @greenhat616

### <!-- 2 -->🐛 Bug Fixes

- **deps:** Update module go.uber.org/zap to v1.26.0 by @renovate[bot] in [#87](https://github.com/hitokoto-osc/sentence-generator/pull/87)

### <!-- 5 -->🔨 Refactoring

- Migrate generator to SeaORM and git CLI by @greenhat616

### <!-- 7 -->✅ Testing

- Exercise generator with MySQL 5.6 and PostgreSQL by @greenhat616

### <!-- 8 -->🧹 Maintenance

- License under Apache-2.0 to match the Go project by @greenhat616
- Add release packaging and development checks by @greenhat616

**Full Changelog**: https://github.com/hitokoto-osc/sentence-generator/compare/v1.1.3...v2.0.0
