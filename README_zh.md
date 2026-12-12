# Hitokoto Sentence Generator

[English](README.md) | 简体中文

从 MySQL 或 PostgreSQL 读取一言句子库，生成 bundle 协议 1.0.1 的 JSON 文件，并在数据变化时通过 Git 发布 patch 版本。
可读取 Go 版的配置与数据卷；数据库无变化则不产生提交。
同一仓库还提供共享协议类型与低内存流式解析器。

## 主要特性

- 生成器兼容 Go 版配置、数据卷及 bundle 格式，数据不变时不产生提交。
- Bundle 协议 1.0.1 在 version.json 中增加文件的 SHA-256（标准 Base64）与原始 JSON 字节数（size）；继续兼容 1.0.0。
- Rust 与 TypeScript 流式解析器支持本地目录与远端 URL，按需加载分类、逐条解码句子，无需将整个 bundle 载入内存。
- 共享 Rust 协议类型，生成 TypeScript 类型及 JSON Schema。
- 提供独立二进制与多架构 Docker 镜像。

## Workspace

| 组件                                                        | 用途                                                                                           |
| ----------------------------------------------------------- | ---------------------------------------------------------------------------------------------- |
| [hitokoto-sentence-generator](crates/generator)             | 生成器 CLI、数据库读取、bundle 生成及 Git 发布。                                               |
| [hitokoto-bundle-schema](crates/bundle-schema)              | 共享协议类型及生成的 [bindings](bindings)。                                                    |
| [hitokoto-bundle-parser](crates/bundle-parser)              | Rust 流式解析器，暂不发布到 crates.io。                                                        |
| [@hitokoto/bundle-parser](packages/bundle-parser/README.md) | TypeScript 流式解析器，已发布到 [npm](https://www.npmjs.com/package/@hitokoto/bundle-parser)。 |

## 构建和配置

可从 [GitHub Releases](https://github.com/hitokoto-osc/sentence-generator/releases/latest) 下载二进制，或从源码构建。

需要 Rust 1.100.0、Git >= 2.31；SSH 认证需要系统 OpenSSH。
GNU/Linux 构建使用系统 OpenSSL（Ubuntu 需安装 `pkg-config` 和 `libssl-dev`）。
Linux musl 和 Docker 构建使用 C 编译器、Make 和 Perl 静态编译 OpenSSL。
Windows 使用 Schannel，macOS 使用 Security.framework。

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
- `database.ssl_mode` 默认为 `preferred`（可选值：`disabled`、`preferred`、`required`、`verify_ca`、`verify_identity`）。服务器不支持 TLS 时，`preferred` 允许明文连接。
- `core.interval` 默认 1800 秒，`core.max_failures` 默认 5 次。
- `git.driver = "ssh"`：推荐系统 SSH agent；也可配置 OpenSSH 私钥及口令。私钥只写入本轮临时文件，子进程退出后删除。Windows OpenSSH 的文件 ACL 由系统管理，推荐 agent。
- `git.driver = "http"`：用户名和密码只通过 Git 子进程环境注入 Basic header。不得将凭据放在远程 URL 中；建议 HTTPS。

## Linux 下连接旧版 MySQL 5.6

若服务器仅支持 TLS 1.0 或 1.1，请设置 `database.ssl_mode = "required"` 强制加密，
或使用 `verify_identity` 同时校验证书和主机名。仅为此生成器进程启用
[OpenSSL 兼容配置](data/openssl-legacy.cnf)。Linux 发布包将配置放在二进制文件旁，
Docker 镜像将配置放在数据卷外。

```sh
OPENSSL_CONF="$PWD/openssl-legacy.cnf" ./generator --config config.toml start
docker run --rm -v "$PWD/data:/app/data" -e OPENSSL_CONF=/app/openssl-legacy.cnf hitokoto/generator:latest
```

生成器使用 native-tls 连接数据库，默认保留 OpenSSL 安全级别。模板设置
`MinProtocol=TLSv1` 和 `SECLEVEL=0`，会放宽整个进程的密钥和签名检查。
请勿在系统范围启用，升级服务器后应移除该环境变量。生成器启动 Git 子进程时
始终移除 `OPENSSL_CONF`。Windows 和 macOS 遵从系统 TLS 策略，不使用该模板。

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

可直接使用 [Docker Hub](https://hub.docker.com/r/hitokoto/generator) 的镜像：

```sh
docker run --rm --name generator -v "$(pwd)/data:/app/data" hitokoto/generator:latest
```

也可以本地构建：

```sh
docker build -t hitokoto-generator-local .
# ./data 中可放 Go 版的 config.toml、init.lock、sentences/；或通过环境变量配置。
docker run --rm --name generator -v "$(pwd)/data:/app/data" hitokoto-generator-local
```

镜像入口为 `./generator start`，工作目录 /app，挂载 /app/data，时区 Asia/Shanghai。
运行镜像内含 Git、OpenSSH、CA 证书和 tzdata。发布流水线构建 Linux musl（x86_64/aarch64）、Windows、macOS 产物以及多架构镜像 hitokoto/generator。

## 使用 Bundle 解析器

两个解析器均支持稳定版协议 1.0.x。按需读取分类元数据，逐条流式解析句子，并在完整读到文件末尾后校验可用的摘要和大小。流结束前已返回的记录应视为暂定，事务式消费者应在 EOF 校验成功后提交。

Rust crate 默认启用 `fs` feature，提供异步本地文件读取；启用 `http` feature 支持异步 HTTP(S)。禁用默认 feature 后仍可使用 sans-I/O 解码核心及同步迭代器。

```sh
cargo run --locked -p hitokoto-bundle-parser --example stream_dir -- ./snapshot d
```

另见 [HTTP 示例](crates/bundle-parser/examples/stream_url.rs)。

npm 包为纯 TypeScript，无运行时依赖，支持 Node.js 24+ 和 Bun 1.4.5，也支持 CommonJS：

```sh
npm install @hitokoto/bundle-parser
```

```ts
import { openBundle } from "@hitokoto/bundle-parser";

const bundle = await openBundle({ dir: "./snapshot" });
for await (const sentence of bundle.sentences("d")) {
  console.log(sentence.hitokoto);
}
```

远端 URL、固定版本文件路径、CommonJS 及批量迭代示例见 [npm 包 README](packages/bundle-parser/README.md)。

## Go 兼容与有意修正

协议 1.0.1 随下一次自然内容发布生成，version.json 中每个文件索引记录包含 `sha256` 与 `size`，校验对象为 HTTP 内容编码前的原始 JSON 字节。旧 1.0.0 bundle 仍可读取。仅新增完整性元数据并不触发发布；分类和句子文件的 JSON 字节保持原有格式。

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
pnpm build:parser
pnpm lint:parser
pnpm test:parser
```

[开发指南](docs/development/README.md)；协议类型在 crates/bundle-schema，生成的 TypeScript/JSON Schema 在 bindings/，不可手改。
发布文件的 golden fixture 来自公开 sentences-bundle 的 v1.0.1392 tag。

## License

Apache-2.0，与 Go 原版一致，见 [LICENSE](LICENSE)。
