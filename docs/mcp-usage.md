# Mark Review MCP 使用文档

Mark Review 以 `--mcp` 参数启动时进入 **MCP Server 模式**（stdio 传输），实现 MCP 协议 `2024-11-05` 版本，暴露两个工具供 AI Agent 调用。本文档说明其工作原理、安装配置、工具参数与审阅结果格式。

## 一、架构与工作原理

Mark Review 同时承担两个角色，通过本机 HTTP 桥接连接：

```plantuml
@startuml
left to right direction

component "AI Agent / MCP Client" as client
component "mark-review --mcp\n(MCP Server)" as mcp
component "mark-review GUI\n(Muya 审阅窗口)" as gui

client <--> mcp : stdio (JSON-RPC 双向)
mcp --> gui : HTTP (127.0.0.1 随机端口)
@enduml
```

- **MCP Server 模式**：同一二进制以 `--mcp` 启动，通过 stdin/stdout 交换 JSON-RPC 消息，不弹窗、不渲染界面。
- **GUI 模式**：正常启动为桌面应用，在 `127.0.0.1` 随机端口监听 HTTP，并将端口写入应用数据目录的 `~/.mark-review/server.json`（Windows 为 `%USERPROFILE%\.mark-review\server.json`）。
- **自动拉起**：MCP 模式收到工具调用时先检测 GUI 是否在线（读取 `server.json` 并探测健康检查端点）；不在线则自动启动 GUI 并等待，最长 12 秒。因此**无需手动先打开应用**。
- **安全边界**：HTTP 服务仅绑定 `127.0.0.1`，不对局域网开放；健康检查无副作用，审阅提交携带完整文档内容。

## 二、安装与注册 MCP Server

### 2.1 定位二进制

先安装桌面应用（见 [README](../README.md) 的「下载安装」），然后确认可执行文件路径：

| 平台             | 典型路径                                                       |
| -------------- | ---------------------------------------------------------- |
| macOS          | `/Applications/mark-review.app/Contents/MacOS/mark-review` |
| Windows        | `C:\Program Files\mark-review\mark-review.exe`             |
| Linux（deb/rpm） | `/usr/bin/mark-review`                                     |

> macOS 下必须指向 `.app/Contents/MacOS/` 内的可执行文件本身，而不是 `.app` 目录。可执行文件以 `--mcp` 参数运行即为 MCP Server。

### 2.2 注册到 MCP 客户端

**Claude Code**（CLI 一条命令）：

```bash
claude mcp add mark-review -- <BINARY> --mcp
# 示例：claude mcp add mark-review -- /Applications/mark-review.app/Contents/MacOS/mark-review --mcp
```

**通用 `mcpServers` JSON**（Claude Desktop / Cursor / Windsurf / Cline 等）：

```json
{
  "mcpServers": {
    "mark-review": {
      "command": "<BINARY>",
      "args": ["--mcp"]
    }
  }
}
```

**OpenCode**（项目 `opencode.json` 或全局 `~/.config/opencode/opencode.json`）：

```json
{
  "mcp": {
    "mark-review": {
      "type": "local",
      "command": ["<BINARY>", "--mcp"]
    }
  }
}
```

修改 JSON 配置后需重启 / 重载客户端。可用 `claude mcp list`（Claude Code）确认连接状态。

### 2.3 验证连接

客户端连接成功后应列出两个工具：`review_markdown` 与 `open_markdown_file`。让 Agent 提交一行 `# Hello` 测试：Mark Review 窗口自动启动并显示内容（首次启动最长等待约 12 秒），点「确认通过」后 Agent 收到裁决结果。

## 三、工具参考

### 3.1 review_markdown

提交 Markdown 内容或文件路径到审阅窗口，供用户阅读、编辑，并选择「确认通过」或「提出修改」。

| 参数                | 类型      | 必填                | 说明                                |
| ----------------- | ------- | ----------------- | --------------------------------- |
| `content`         | string  | 与 `file_path` 二选一 | 要渲染审阅的 Markdown 内容                |
| `file_path`       | string  | 与 `content` 二选一   | 本地 Markdown 文件的绝对路径               |
| `title`           | string  | 否                 | 审阅窗口标题栏标题                         |
| `wait_for_review` | boolean | 否（默认 `true`）      | `true` 时阻塞等待人工裁决；`false` 只打开窗口不等待 |

**调用示例**：

```jsonc
// 审阅内存中的内容
{
  "name": "review_markdown",
  "arguments": {
    "content": "# 接口设计\n\n- 支持分页\n- 支持筛选",
    "title": "接口设计文档",
    "wait_for_review": true
  }
}

// 审阅磁盘上的文件
{
  "name": "review_markdown",
  "arguments": {
    "file_path": "/Users/me/project/docs/design.md"
  }
}
```

### 3.2 open_markdown_file

打开本地 Markdown 文件预览，**不等待**审阅结论，立即返回。

| 参数          | 类型     | 必填  | 说明               |
| ----------- | ------ | --- | ---------------- |
| `file_path` | string | 是   | Markdown 文件的绝对路径 |
| `title`     | string | 否   | 窗口标题             |

### 3.3 协议支持范围

| 方法           | 支持   | 说明                                                                              |
| ------------ | ---- | ------------------------------------------------------------------------------- |
| `initialize` | ✅    | 返回 `protocolVersion: 2024-11-05`、`serverInfo: { name: "mark-review", version }` |
| `ping`       | ✅    | 返回空 result                                                                      |
| `tools/list` | ✅    | 返回两个工具及其 JSON Schema                                                            |
| `tools/call` | ✅    | 分发到 `review_markdown` / `open_markdown_file`                                    |
| 其他方法         | —    | 返回 JSON-RPC 错误 `-32601`（method not found）                                       |
| 无 `id` 通知    | 静默忽略 | 不产生响应                                                                           |

## 四、审阅结果格式

`wait_for_review: true` 时，工具调用会**阻塞**直到用户在界面上点击「确认通过」或「提出修改」，返回 JSON 字符串：

```json
{
  "status": "approved",
  "content": "# 用户编辑后的最终 Markdown 全文",
  "comment": "可选的用户批注，无批注时为 null",
  "file_path": "提交 file_path 时原样返回"
}
```

| 字段          | 说明                                                                  |
| ----------- | ------------------------------------------------------------------- |
| `status`    | `approved`（确认通过）/ `changes_requested`（提出修改）/ `cancelled`（窗口在裁决前被关闭） |
| `content`   | 审阅后文档全文；用户在编辑器中的手动修改会实时反映在此字段                                       |
| `comment`   | 用户批注文本；无批注时为 `null`                                                 |
| `file_path` | 提交时使用的文件路径（若有）                                                      |

**Agent 侧处理建议**：

```text
status = approved
  → 采纳 content 为最终稿，继续后续工作流
status = changes_requested
  → 检查 comment 与 content 中的修改，按批注重写后再提交审阅
status = cancelled
  → 窗口被提前关闭，可选择重新提交或中止任务
```

> `⌘ + Enter` 提交时按批注是否为空自动判定：无批注 = `approved`，有批注 = `changes_requested`。

## 五、推荐工作流

```plantuml
@startuml
start
:Agent 生成 Markdown 初稿\n(设计文档、报告、变更说明等);
:Agent 调用 review_markdown\n(阻塞等待);
partition "用户在 Muya 所见即所得编辑器中查阅" {
  :修改内容\n(支持公式 KaTeX、Mermaid / PlantUML 图表、表格、脚注等);
  :复杂图表点右上角放大按钮\n滚轮缩放查看细节;
  :写下批注，点击「确认通过」或「提出修改」\n(或 ⌘ + Enter 自动判定);
}
if (裁决结果) then (approved)
  :Agent 采用 content 为最终稿;
else (changes_requested)
  :Agent 按批注重写\n(回到提交审阅步骤，循环);
endif
:Agent 继续后续工作流;
stop
@enduml
```

## 六、常见问题

| 现象                          | 原因与处理                                                                                |
| --------------------------- | ------------------------------------------------------------------------------------ |
| 调用报 "等待 Mark Review 界面启动超时" | 应用未能启动。macOS 首次运行被 Gatekeeper 拦截时，到「系统设置 → 隐私与安全性」中允许运行；Linux AppImage 需先 `chmod +x` |
| GUI 明明在运行但仍超时               | `~/.mark-review/server.json` 缺失或端口过期。删除该文件后重启应用让它重新写入                                |
| 客户端看不到工具                    | 检查 JSON 语法、`command` 是否为绝对路径；修改配置后重启客户端；Claude Code 用 `claude mcp list` 排查           |
| 提交 `file_path` 报读取失败        | 路径必须是绝对路径，且当前用户对该文件有读取权限                                                             |
| 阻塞调用一直不返回                   | 属正常：`wait_for_review: true` 会一直等到人工裁决。若只想打开不等待，传 `false` 或改用 `open_markdown_file`    |

## 七、本仓库开发调试

以开发模式运行桌面应用：

```bash
npm install
cargo tauri dev
```

验证 MCP Server 模式（可直接对二进制发送 JSON-RPC）：

```bash
# cargo tauri dev 产物或 cargo build 产物路径因平台而异，以下为示例
echo '{"jsonrpc":"2.0","id":1,"method":"initialize","params":{}}' | <BINARY> --mcp
```

返回 `protocolVersion: 2024-11-05` 即协议层正常。相关实现位于 `src-tauri/src/mcp.rs`（协议与工具分发）与 `src-tauri/src/bridge.rs`（HTTP 服务、端口发现与审阅结果回传）。
