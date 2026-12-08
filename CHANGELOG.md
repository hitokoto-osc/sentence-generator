# Changelog

All notable changes to this project will be documented in this file.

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
