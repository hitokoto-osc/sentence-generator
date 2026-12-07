# Hitokoto Sentence Generator（Rust）

从 MySQL 或 PostgreSQL 读取一言句子库，生成 bundle 协议 1.0.0 的 JSON 文件，并在数据变化时通过 Git 发布 patch 版本。
Rust 版可读取 Go 版的配置与数据卷；数据库无变化则不产生提交。

## 构建和配置

需要 Rust 1.100.0、Git >= 2.31；SSH 认证需要系统 OpenSSH。

```sh
cargo build --locked --release -p hitokoto-sentence-generator --bin generator
cp data/config.example.toml config.toml
# 编辑 config.toml（不要提交真实凭据）
./target/release/generator --config config.toml start
```

配置优先级：明确的 `--config` 指定文件，否则依次查找 `./config.toml`、`./data/config.toml`；
进程环境变量覆盖文件，无配置文件时也可仅用环境变量启动。
键名大小写不敏感，`database.port` 可用整数或字符串。
详见 [config.example.toml](data/config.example.toml) 和 [.env.example](data/.env.example)。
环境变量统一以 `SENTENCE_GENERATOR_` 开头，例如 `SENTENCE_GENERATOR_DATABASE_HOST`。
.env.example 是供部署工具或 shell 加载的示例，不会自动读取 .env 文件。

- `database.driver = "mysql"` 或 `"postgres"`；`record_profile = "legacy"` 对应现有数据表。
- `core.interval` 默认 1800 秒，`core.max_failures` 默认 5 次。
- `git.driver = "ssh"`：推荐系统 SSH agent；也可配置 OpenSSH 私钥及口令。私钥只写入本轮临时文件，子进程退出后删除。Windows OpenSSH 的文件 ACL 由系统管理，推荐 agent。
- `git.driver = "http"`：用户名和密码只通过 Git 子进程环境注入 Basic header。不得将凭据放在远程 URL 中；建议 HTTPS。

## 命令

| 命令                             | 用途                                                       |
| -------------------------------- | ---------------------------------------------------------- |
| generator start                  | 首次无 data/init.lock 时 clone；之后按间隔同步、比较、发布 |
| generator start --once           | 只运行一轮                                                 |
| generator start --once --no-push | 只写 bundle 文件，无 commit、tag 或 push                   |
| generator clone                  | 克隆配置的分支                                             |
| generator sync                   | fetch、强制 reset 到远端分支、清除未跟踪文件               |
| generator release                | 对已有 bundle 提交并创建附注 tag，原子推送                 |
| generator version                | 版本、构建时间、Git tag、编译器信息                        |

全局参数：`--config <PATH>`、`-D/--debug`。CLI 错误码：0 成功，2 配置/CLI，3 数据库/转换，4 Git，5 bundle/I/O。
注意：工作目录必须是专用于 bundle 的 Git checkout，因为每轮会强制同步。
SIGINT/SIGTERM 等当前一轮结束后退出；连续失败达到阈值退出，由部署系统重启。

## Docker

```sh
docker build -t hitokoto-generator-local .
# ./data 中可放 Go 版的 config.toml、init.lock、sentences/；或通过环境变量配置。
docker run --rm --name generator -v "$(pwd)/data:/app/data" hitokoto-generator-local
```

镜像入口为 `./generator start`，工作目录 /app，挂载 /app/data，时区 Asia/Shanghai。
运行镜像内含 Git、OpenSSH、CA 证书和 tzdata。发布流水线构建 Linux musl（x86_64/aarch64）、Windows、macOS 产物以及多架构镜像 hitokoto/generator。

## Go 兼容与有意修正

- 文件名、协议字段顺序、2 空格缩进、HTML/Unicode 转义、RFC3339Nano 时间与末尾无换行均兼容 Go。
- 分类时间变化本身不触发发布；句子按完整字段的无序多重集合比较，length 为 Unicode 码点数。
- 修复 Go 分类 timestamp 未更新，以及分类有变化时未正确刷新句子的错误。
- 每轮 fetch/prune/reset 后重新加载磁盘数据，推送失败后下轮可以重试相同版本；分支与 tag 原子推送。
- 分类删除后不删旧分类文件；未知分类的 type 仍输出该句子文件。
- 修复 Go 的文件权限、密钥日志、初始化等待、失败直接退出及示例环境变量前缀问题。
- MySQL 保留服务器会话墙钟时间并标为 UTC，兼容 Go 的既有时间格式；PostgreSQL 分类时间使用 TIMESTAMPTZ。
- DB 不可转换的记录导致整轮失败并报告 id/field，不发布残缺数据。PostgreSQL 支持是新增功能。

完整契约见 [compat.md](docs/development/compat.md)。影子运行和切换需使用独立的只读数据库与 bundle 仓库，由运维另行验证和决定。

## 开发与协议类型

```sh
pnpm install --frozen-lockfile
cargo +nightly fmt --all --check
cargo clippy --workspace --all-targets --all-features
cargo test --workspace --all-features
pnpm lint:bindings
```

[开发指南](docs/development/README.md)；协议类型在 crates/bundle-schema，生成的 TypeScript/JSON Schema 在 bindings/，不可手改。
发布文件的 golden fixture 来自公开 sentences-bundle 的 v1.0.1392 tag。

## License

Apache-2.0，与 Go 原版一致，见 [LICENSE](LICENSE)。
