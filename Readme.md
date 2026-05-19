# Hitokoto Sentence Generator (Rust)

`hitokoto-osc/sentence-generator` 的 Rust 1:1 重写版本，用于从数据库同步一言句子，生成 JSON bundle，并通过 Git 发布。

## 与 Go 版本的对照

| 维度 | Go 版本 | Rust 版本 |
|------|---------|-----------|
| CLI 入口 | `cobra` | `clap` derive |
| 配置 | `viper` + TOML 嵌套 | `envy` + `dotenvy` + 扁平 TOML 兼容层 |
| 日志 | `zap` | `tracing` |
| 数据库 | `upper/db` 仅 MySQL | `sqlx` 支持 MySQL **和** PostgreSQL |
| Git | `go-git` | `gix` (gitoxide) |
| 异步 | 同步循环 | `tokio` |
| 错误 | `cockroachdb/errors` | `thiserror` (lib) + `anyhow` (bin) |

## 行为差异

- **文件权限**：bundle 写入修正为 Unix `0o644`，不再复刻 Go 的十进制 `666` bug
- **SSH 私钥**：使用 `SecretString` 包装，不会泄漏到日志（Go 原版在 `utils/git.go:27` 会将私钥打印到 ERROR 日志）
- **初始化等待**：不再强制 5 秒等待
- **JSON HTML 转义**：Rust 的 `serde_json` 默认不会转义 `<`, `>`, `&`。如果需要与 Go 输出字节级一致，请在后续版本通过 `--go-compat` flag 切换。这会影响 sentence MD5 hash 值；扁平 diff 仍然有效

## 构建

```bash
cargo build --release --all-features
```

二进制产物：`generator`

## 配置

环境变量优先：

```bash
cp data/.env.example .env
# 编辑 .env 后...
generator version
```

TOML 兼容：

```bash
cp data/config.example.toml ./config.toml
generator --config ./config.toml version
```

加载顺序（后者覆盖前者）：

1. TOML 文件（CLI `--config` 或 `./config.toml` 或 `./data/config.toml`）
2. `.env` 文件
3. 当前进程环境变量（前缀 `SENTENCE_GENERATOR_`）

新配置使用扁平键名（如 `db_driver`），同时兼容 Go 旧版的嵌套 `[database] driver = "..."`。

## 命令

```text
generator start      # 启动循环任务
generator clone      # 克隆远程仓库
generator sync       # 从远程强制同步
generator release    # 提交 + tag + push
generator version    # 显示版本信息
```

全局参数：

- `--config <PATH>`：指定 TOML 配置文件
- `-D`, `--debug`：启用开发模式日志（彩色 + DEBUG 级别）

## SSH 凭据

`gix` 通过系统 `ssh` 二进制完成 SSH 传输。推荐：

- 将私钥放在 `~/.ssh/id_rsa` 或加载到 `ssh-agent`
- 或在配置文件中提供 `git_ssh_private_key`，启动期会将其写入临时文件并通过 `GIT_SSH_COMMAND` 注入

## License

MIT
