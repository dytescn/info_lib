# info_lib MCP 服务

> 状态：接口文档（对应 `info_lib` 0.2.0 的 FFI）
> 更新日期：2026-12-21
> 打包产物：`target/release/info_lib.dll`
> 底层接口：`post_router_*`（路由）、`post_info_*`（设置 + 分类 note）、`post_app_info`（应用元信息）

本文把 `info_lib` 的 9 个 FFI 接口整理为 MCP 工具：工具名、输入 / 输出结构、
错误语义与实现注意事项。MCP server 由宿主实现，底层通过 FFI 调用
`info_lib.dll`，也可以直接依赖本 crate 的 `rlib`。

`info_lib` 是系统基础信息仓库：

- `router_*`：`database/info.db` 的 `routers` 表（侧边栏 / 页面路由）；
- `info_*`：`database/info.db` 的 `setting` 表，并把 `note` 分类对象写入
  `designdb/setting.setting_note`；
- `app_info`：读取当前工作目录 `dytes.json` 的应用元信息（`author` / `name` /
  `version` / `description` / `license` / `type` / `uuid` / `keywords`）；
- 首次调用惰性创建 `routers` / `setting` 表；不提供删除与 `setup` 接口。

**`info_lib` 就是 `setting_lib`**：本项目的基础信息 / 设置读写修改统一由
`info_lib` 承担（`router_*` 管路由，`info_*` 管设置与分类 note）；不再单独存在
`setting_lib.dll`。页面和插件不直连 `database.dll` / `designdb`。

---

## 1. 工具映射规则

| 项 | 规则 |
| --- | --- |
| 工具名 | `router_*` → `info_router_*`；`info_*` → `info_setting_*`；`setting_*` 为 `info_setting_*` 的别名 |
| 底层符号 | `post_` + FFI-Symbol（如 `router_list` → `post_router_list`） |
| HTTP（可选） | `POST /info_lib` + `FFI-Symbol: <FFI-Symbol>` |
| 输出外壳 | `{ "code": 200, "data": {}, "msg": "success" }` |
| 只读工具 | `*_get` / `*_list` |
| 写工具 | `router_post` / `router_update` / `info_post` / `info_update` |

工具清单：

| 工具名 | FFI-Symbol | 导出符号 | 读/写 | 说明 |
| --- | --- | --- | --- | --- |
| `info_router_get` | `router_get` | `post_router_get` | 只读 | 获取单条路由 |
| `info_router_list` | `router_list` | `post_router_list` | 只读 | 查询路由列表 |
| `info_router_post` | `router_post` | `post_router_post` | 写 | 新增路由 |
| `info_router_update` | `router_update` | `post_router_update` | 写 | 修改路由 |
| `info_setting_get` | `info_get` | `post_info_get` | 只读 | 获取单条设置项（含 note；secret 掩码） |
| `info_setting_list` | `info_list` | `post_info_list` | 只读 | 设置项分页列表（含 note；secret 掩码） |
| `info_setting_post` | `info_post` | `post_info_post` | 写 | 新增设置项，可 upsert `note` |
| `info_setting_update` | `info_update` | `post_info_update` | 写 | 修改设置项，可 upsert `note` |
| `info_app_info` | `app_info` | `post_app_info` | 只读 | 读取当前目录 `dytes.json` 的应用元信息 |

> 别名（兼容旧文档 / 宿主命名）：`setting_get` / `setting_list` / `setting_set` /
> `setting_update` 均映射到对应的 `info_setting_*` 工具（底层 FFI 仍为
> `post_info_get` / `post_info_list` / `post_info_post` / `post_info_update`）；
> 项目中的 `setting_lib` 即本库 `info_lib`，不另设工具前缀。

MCP 侧建议：

- 工具结果同时返回 `content`（摘要）与 `structuredContent`（原始 `{code,data,msg}`）；
- `code=200` 时 `isError=false`；其余 `isError=true`，文本使用 `msg`；
- FFI 返回 `-1` / `-2` 视为 server 内部错误；
- 工具 `description` 必须写明 `info_setting_*` 对 `value_type=secret` 的值脱敏，
  以及写操作会修改 `info.db.setting` / `designdb/setting.setting_note` 的副作用。

---

## 2. 调用约定

### 2.1 FFI

```c
int post_router_list(const char *json_in, char *json_out);
```

| 项 | 约定 |
| --- | --- |
| `json_in` | NUL 结尾 UTF-8 JSON |
| `json_out` | 至少 1 MB（1048576 字节，含结尾 NUL） |
| 返回值 | `0` 已写入；`-1` 输出指针为空；`-2` 输出超过 1 MB |
| 字段命名 | `snake_case` |
| 分页 | `page` 从 1 开始 |

### 2.2 错误码

| code | 含义 |
| --- | --- |
| `200` | 成功 |
| `400100` | `json_in` 为空 |
| `400101` | 入参不是合法 UTF-8 |
| `400102` | JSON 解析失败 / 字段类型不符 |
| `400103` | 必填字段为空（`title`、`path`、`key` 等）或没有可更新字段 |
| `400104` | 非法参数（未知字段、非法 `value_type`、缺 `id`/`key` 等） |
| `404100` | 路由 / 设置项不存在 |
| `409100` | 设置键冲突（`setting.key` 已存在） |
| `500100` | `database` / SQLite 操作失败 |
| `500101` | `designdb` / PoloDB 操作失败 |
| `500300` | 当前目录 / `dytes.json` 读取或解析失败 |
| `500900` | 输出超过 1 MB |

---

## 3. 数据字段

### 3.1 `router`（`info.db.routers`）

| 字段 | 类型 | `router_post` 必填 | 说明 |
| --- | --- | --- | --- |
| `id` | integer | 否 | 固定整数 ID；省略时自增 |
| `title` | string | 是 | 菜单标题 |
| `icon` | string | 否 | 图标名 |
| `hide` | integer | 否 | `1` 不在侧边栏显示 |
| `path` | string | 是 | 页面路由路径 |
| `child` | string | 否 | 历史 JSON 字段；运行时以 `parent_id` 为准 |
| `url` | string | 否 | 页面脚本路径；分组节点可为空 |
| `show` | integer | 否 | 入口是否展示 |
| `parent_id` | integer | 否 | 父路由 ID；根为 `0` |
| `level` | integer | 否 | `1` / `2` |

`router_update` 只允许更新上述字段（`id` 必填定位），未知字段返回 `400104`。

### 3.2 `setting`（`info.db.setting`）

| 字段 | 类型 | `info_post` 必填 | 说明 |
| --- | --- | --- | --- |
| `id` | integer | 否 | 自增主键 |
| `key` | string | 是 | 设置键，唯一 |
| `title` | string | 否 | 显示标题 |
| `value` | string | 否 | 值（按 `value_type` 解释） |
| `value_type` | string | 否 | `string` / `number` / `boolean` / `json` / `array` / `date` / `enum` / `path` / `url` / `color` / `secret` |
| `category` | string | 否 | 分类键，对应 `setting_note.key` |
| `description` | string | 否 | 说明 |
| `note` | object | 否 | 分类对象；写入 `designdb/setting.setting_note` |

`note` 对象：

```json
{
  "key": "silicon_info",
  "language": "default",
  "title": "硅基配置",
  "description": "硅基流动 API 相关配置"
}
```

### 3.3 脱敏与 note

- `info_get` / `info_list` 返回的 `value_type=secret` 设置项，`value` 非空时统一返回 `"****"`；
- `note` 不写入 `setting` 表，而是按 `{key, language}` upsert 到
  `designdb/setting.setting_note`；`info_get` / `info_list` 读取时按分类合并返回，
  不存在时为 `null`；
- `info_update` 不能修改 `key`，可更新 `title` / `value` / `value_type` / `category` /
  `description`；`note` 存在时同步 upsert。

---

## 4. 工具定义

### 4.1 `info_router_get`

请求：`{ "id": 500 }`（`id` 必填）。

响应 `data`：路由对象；不存在返回 `404100`。

### 4.2 `info_router_list`

请求：

```json
{
  "parent_id": 0,
  "hide": 0,
  "path": "/setting",
  "keyword": "设置",
  "page": 1,
  "page_size": 100
}
```

| 字段 | 类型 | 说明 |
| --- | --- | --- |
| `parent_id` | integer | 按父路由过滤 |
| `hide` | integer | `0` / `1` |
| `path` | string | 精确匹配 |
| `keyword` | string | `title` / `path` 模糊匹配 |
| `page` / `page_size` | integer | 默认 1 / 100，上限 500 |

响应 `data`：`{ "list": [], "page": 1, "page_size": 100, "total": 0 }`；
排序 `parent_id ASC, id ASC`。

### 4.3 `info_router_post`

请求：

```json
{
  "id": 503,
  "title": "设置 / 通用",
  "icon": "",
  "hide": 1,
  "path": "/setting/general",
  "url": "/setting/general.js",
  "show": 1,
  "parent_id": 500,
  "level": 2
}
```

- `title`、`path` 必填；`id` 省略时自增；`id` 已存在返回 `409100`；
- 响应 `data` 为写入后的路由对象。

### 4.4 `info_router_update`

请求：

```json
{ "id": 503, "title": "设置 / 通用设置", "hide": 0 }
```

- `id` 必填；只接受路由白名单字段；至少一个字段；
- 响应 `data` 为更新后的路由对象；不存在返回 `404100`。

### 4.5 `info_setting_get`

请求：`{ "id": 1 }` 或 `{ "key": "silicon_app_model" }`（至少一个）。

响应 `data`：完整设置项（含 `note`）；`secret` 的 `value` 为 `"****"`；不存在返回 `404100`。

### 4.6 `info_setting_list`

请求：

```json
{
  "category": "base",
  "keyword": "语言",
  "page": 1,
  "page_size": 50
}
```

| 字段 | 类型 | 说明 |
| --- | --- | --- |
| `category` | string | 按分类过滤 |
| `keyword` | string | `key` / `title` / `description` 模糊匹配 |
| `page` / `page_size` | integer | 默认 1 / 50，上限 200 |

响应 `data`：`{ "list": [], "page": 1, "page_size": 50, "total": 0 }`；
排序 `category ASC, id ASC`；每项合并 `default` 语言分类 `note`；`secret` 掩码。

### 4.7 `info_setting_post`

请求：

```json
{
  "key": "language",
  "title": "界面语言",
  "value": "zh-CN",
  "value_type": "enum",
  "category": "base",
  "description": "zh-CN / en",
  "note": {
    "key": "base",
    "language": "default",
    "title": "基础",
    "description": "系统基础设置"
  }
}
```

行为：`key` 必填（重复返回 `409100`）→ 写 `setting` → 有 `note` 时按
`{note.key || category, note.language || "default"}` upsert 到 designdb →
返回完整设置项（含 `note`）。

### 4.8 `info_setting_update`

请求：

```json
{
  "key": "language",
  "value": "en",
  "note": {
    "key": "base",
    "language": "default",
    "title": "基础设置"
  }
}
```

- `id` 或 `key` 至少一个；不能改 `key`；至少更新一个字段或提供 `note`；
- `note` 写入 designdb，不影响 `setting` 表字段；
- 响应 `data` 为更新后的设置项（含 `note`）。

---

### 4.9 `info_app_info`

请求：`{}`（可省略或 null）。

响应 `data`：当前工作目录 `dytes.json` 的白名单字段：

```json
{
  "author": "funxdata",
  "name": "dowell_show_disk",
  "version": "0.1.0",
  "description": "dowell_show_disk package",
  "type": "app",
  "uuid": "7a98ba95-8925-45c0-b128-da0cef707ec7"
}
```

- 仅返回 `author` / `name` / `version` / `description` / `license` / `type` / `uuid` /
  `keywords` 中存在字段，不暴露 `dependencies-*` / `exports` 等配置；
- 当前目录没有 `dytes.json` 返回 `404100`；读取或解析失败返回 `500300`；
- 用于界面展示应用作者 / 名称等元信息（如 `init_ui` 侧边栏左下角）。

## 5. MCP 工具 Schema 示例

### 5.1 `info_setting_get`

```json
{
  "name": "info_setting_get",
  "description": "读取单个设置项（含分类 note）。secret 类型的 value 返回 ****。",
  "inputSchema": {
    "type": "object",
    "properties": {
      "id": { "type": "integer" },
      "key": { "type": "string" }
    },
    "anyOf": [
      { "required": ["id"] },
      { "required": ["key"] }
    ],
    "additionalProperties": false
  }
}
```

### 5.2 `info_setting_update`

```json
{
  "name": "info_setting_update",
  "description": "更新设置项（可按 note 更新分类标题）；写入 info.db.setting，有副作用。",
  "inputSchema": {
    "type": "object",
    "properties": {
      "id": { "type": "integer" },
      "key": { "type": "string" },
      "title": { "type": "string" },
      "value": { "type": "string" },
      "value_type": {
        "type": "string",
        "enum": ["string", "number", "boolean", "json", "array", "date", "enum", "path", "url", "color", "secret"]
      },
      "category": { "type": "string" },
      "description": { "type": "string" },
      "note": {
        "type": "object",
        "properties": {
          "key": { "type": "string" },
          "language": { "type": "string", "default": "default" },
          "title": { "type": "string" },
          "description": { "type": "string" }
        },
        "required": ["title"],
        "additionalProperties": false
      }
    },
    "anyOf": [
      { "required": ["id"] },
      { "required": ["key"] }
    ],
    "additionalProperties": false
  }
}
```

---

## 6. 输出

| 工具类型 | `data` |
| --- | --- |
| `info_router_get` / `info_router_post` / `info_router_update` | 路由对象（含 `id` / `title` / `path` 等） |
| `info_router_list` | `{ "list": [], "page": 1, "page_size": 100, "total": 0 }` |
| `info_setting_get` / `info_setting_post` / `info_setting_update` | 设置项对象（含 `note`） |
| `info_setting_list` | `{ "list": [], "page": 1, "page_size": 50, "total": 0 }` |
| `info_app_info` | 当前目录 `dytes.json` 的白名单字段：`author` / `name` / `version` / `description` / `license` / `type` / `uuid` / `keywords` |

---

## 7. 实现指南

### 7.1 FFI 调用

```c
int post_router_list(const char *json_in, char *json_out);
```

```rust
let lib = unsafe { Library::new("info_lib.dll")? };
let f: Symbol<unsafe extern "C" fn(*const c_char, *mut c_char) -> i32> =
    unsafe { lib.get(b"post_info_list\0")? };
let input = CString::new(r#"{"category":"base","page":1,"page_size":50}"#)?;
let mut out = vec![0 as c_char; 1024 * 1024];
let ret = unsafe { f(input.as_ptr(), out.as_mut_ptr()) };
assert_eq!(ret, 0);
```

### 7.2 缓冲区与并发

- 固定 **1 MB**（含 NUL）；`-2` 时不保证内容完整，应扩容重试或报内部错误；
- 调用会通过 FFI `database.dll` / `designdb` 同步读写，建议 MCP server 串行化写操作；
- 首次调用惰性建表；`router_post` / `info_post` 的幂等性需由调用方控制（冲突返回 `409100`）。

### 7.3 安全

- 调用方不接触 SQL；字段由库内白名单校验；
- `secret` 类型默认只返回 `"****"`，不提供明文读取接口；不要尝试用 `info_update`
  空值覆盖已有密钥；
- 设置项 / 路由 / note 可能包含用户数据，输出遵循宿主脱敏策略；
- 写工具（`info_router_post` / `info_router_update` / `info_setting_post` /
  `info_setting_update`）会修改数据库，应标记 `isError` 并在需要时要求确认。

---

## 8. 版本与兼容

| 项 | 值 |
| --- | --- |
| 包名 / 版本 | `info_lib` / 0.2.0 |
| 发布产物 | `info_lib.dll` |
| 端点数 | 9 |
| 平台 | Windows / Linux / macOS（`platform-exports`） |
| 输出缓冲 | 1 MB |

升级时：

- 新增字段保持向后兼容；
- 错误码只新增，不复用；
- 不提供删除 / `setup` 接口，后续如新增需沿用本文工具映射规则。

---

## 9. 关联

- `sys/workspace_lib/docs/mcp.md`：项目管理 MCP 规范（统一插件 / MCP 约定）
- `sys/material_lib/docs/mcp.md`、`sys/designsoft_lib/docs/mcp.md`：其它本地能力库 MCP 规范
- `info_lib/README.md`、`sysinfo/sys/info_lib/ffi.md`：接口与实现说明
