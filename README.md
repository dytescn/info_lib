# info_lib

System Basic Information Repository：`database/info.db` 的 `router` / `setting`
读写、`designdb/setting.setting_note` 分类对象，以及当前目录 `dytes.json` 的
应用元信息（`app_info`）。
**本库就是 `setting_lib`**：基础信息 / 设置的读写修改统一走 `info_lib`（`router_*` / `info_*`）。

`dytes.json` 的 `dependencies-sys` 声明 `database`、`designdb`；两者都以
`./libary/*.dll` 形式在运行时加载。

## 接口

| FFI-Symbol | 作用 |
| --- | --- |
| `router_get` / `router_list` | 读取单条 / 列表 |
| `router_post` / `router_update` | 新增 / 修改 |
| `info_get` / `info_list` | 读取单条 / 列表（合并 `note`；`value_type=secret` 的 `value` 返回 `****`） |
| `info_post` / `info_update` | 新增 / 修改；`note` 写入 designdb |
| `app_info` | 读取当前工作目录 `dytes.json` 的应用元信息（`author` / `name` / `version` 等） |

## 文档

- [docs/mcp.md](docs/mcp.md)：MCP 工具规范（8 个工具、输入 / 输出 Schema、错误码与安全约定）。

## 构建与测试

```bash
cargo build --release    # target/release/info_lib.dll
cargo test
cargo clippy --all-targets
```

## 目录

```text
src/
  ffi/router.rs / info.rs   C ABI 导出
  service.rs                校验、响应组装
  backend/real.rs           database.dll / libdesigndb.dll
  backend/memory.rs         测试后端
  model.rs                  请求 / 数据模型
  utils/cjson.rs            1 MiB JSON 输出
```
