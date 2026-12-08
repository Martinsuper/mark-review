<div align="center">

<img src="public/logo.png" width="96" height="96" alt="Mark Review Logo" />

# Mark Review

**AI 时代的 Markdown 人机协作审阅工具** · AI Agent 写稿，人类一键审阅

*Human-in-the-loop Markdown review for AI Agents*

[![Release](https://img.shields.io/github/v/release/Martinsuper/mark-review?logo=github)](https://github.com/Martinsuper/mark-review/releases)
[![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg)](#license)
![Tauri 2](https://img.shields.io/badge/Tauri-2-FFC131?logo=tauri&logoColor=black)
![Platforms](https://img.shields.io/badge/Platform-macOS%20%7C%20Windows%20%7C%20Linux-cyan)

</div>

---

## 中文

Mark Review 是一款跨平台桌面应用（基于 **Tauri 2** 与 [Muya](https://github.com/marktext/muya) —— MarkText 编辑器内核），为 AI Agent 提供"人类在环"（Human-in-the-loop）的 Markdown 审阅能力：

> Agent 通过 MCP 把写好的 Markdown 提交到 Mark Review → 你在所见即所得编辑器里查阅、批注 → 点「确认通过」或「提出修改」→ 结果回传给 Agent 继续工作。

### ✨ 功能特性

- **所见即所得编辑**：基于 Muya，支持 Front Matter、脚注、上下标、公式（KaTeX / GFM TeX）、表格棋盘、代码块行号等
- **图表放大查看**：Mermaid / PlantUML（及 Vega-Lite）图表右上角提供放大按钮，支持滚轮缩放、拖拽平移、适应窗口与 1:1 查看，复杂图表也能看清细节
- **审阅工作流**：浮动审阅面板，一键「确认通过」/「提出修改」，支持附加批注；`⌘ + Enter` 提交时按批注是否为空自动判定（无批注=确认通过，有批注=提出修改）
- **脏标记与自动标题**：文档修改状态实时显示，标题栏展示文件名
- **审阅状态反馈**：顶部徽标实时显示「待你审阅 / 正在提交 / 已通过 / 已提出修改 / 提交失败」，提交后底部弹出结果提示
- **MCP 模式**：同一二进制以 `--mcp` 启动即为标准 MCP Server（stdio），供 Claude Code 等 Agent 集成
- **轻量跨平台**：Tauri 2 构建，支持 macOS（Apple Silicon / Intel）、Windows、Linux

### 🏗 工作原理

应用启动后会在本机随机端口启动一个仅监听 `127.0.0.1` 的 HTTP 服务，并在应用数据目录记录端口信息：

| 端点 | 方法 | 说明 |
| --- | --- | --- |
| `/api/health` | `GET` | 健康检查，用于探测 GUI 是否就绪 |
| `/api/review` | `POST` | 提交审阅请求，`wait_for_review: true` 时阻塞等待人工裁决 |

同一个二进制以 `--mcp` 参数运行时进入 MCP Server 模式（stdio），暴露两个工具：

| 工具 | 说明 |
| --- | --- |
| `review_markdown` | 提交 Markdown 内容或文件路径进行人工审阅，可等待审阅结果 |
| `open_markdown_file` | 在编辑器中打开本地 Markdown 文件 |

### 🚀 快速开始

#### 下载安装

前往 [Releases](https://github.com/Martinsuper/mark-review/releases) 页面下载对应平台的安装包：

| 平台 | 文件 |
| --- | --- |
| macOS (Apple Silicon) | `*-aarch64.dmg` |
| macOS (Intel) | `*-x64.dmg` |
| Windows | `*-setup.exe` / `*.msi` |
| Linux | `*.AppImage` / `*.deb` / `*.rpm` |

> macOS 首次运行若提示"无法验证开发者"，请到「系统设置 → 隐私与安全性」中允许运行。

#### 本地开发

环境要求：Node.js ≥ 18、Rust ≥ 1.77、[Tauri CLI](https://tauri.app/start/prerequisites/)（`cargo install tauri-cli`）。

```bash
# 安装依赖
npm install

# 以开发模式运行（自动启动 Vite + Tauri）
cargo tauri dev

# 构建生产版本（产物在 src-tauri/target/release/bundle/）
cargo tauri build
```

#### 配置 MCP

> 本节是面向 AI Agent / 用户的完整安装指南：按顺序执行即可把 Mark Review 注册为 MCP Server。无需手动启动 GUI——MCP 模式会自动检测应用是否在线，未运行时自动拉起。

##### 第 1 步：安装应用并定位二进制

先安装桌面应用（见上方「下载安装」），然后确认二进制的绝对路径：

| 平台 | 典型路径 |
| --- | --- |
| macOS | `/Applications/mark-review.app/Contents/MacOS/mark-review` |
| Windows | `C:\Program Files\mark-review\mark-review.exe` |
| Linux（deb/rpm） | `/usr/bin/mark-review` |
| Linux（AppImage） | 解包后 AppDir 内的 `mark-review` 可执行文件 |

可用以下命令自行探测（找到即成功）：

```bash
# macOS
ls /Applications/mark-review.app/Contents/MacOS/mark-review

# Linux
command -v mark-review

# Windows (PowerShell)
Test-Path "C:\Program Files\mark-review\mark-review.exe"
```

> 注意：macOS 下必须指向 `.app/Contents/MacOS/` 内的可执行文件本身，而不是 `.app` 目录。

##### 第 2 步：注册到 MCP 客户端

任选你所使用的客户端其一。将第 1 步探测到的路径替换 `<BINARY>`。

**Claude Code**（推荐用 CLI，一条命令完成）：

```bash
claude mcp add mark-review -- <BINARY> --mcp
# 示例：claude mcp add mark-review -- /Applications/mark-review.app/Contents/MacOS/mark-review --mcp
```

**通用 `mcpServers` JSON**（适用于 Claude Desktop、Cursor、Windsurf、Cline 等）：

在对应客户端的 MCP 配置文件（如 `claude_desktop_config.json` 或项目 `.mcp.json`）中添加：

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

修改 JSON 配置后需重启 / 重载客户端才能生效。

##### 第 3 步：验证

1. 在客户端中确认 `mark-review` 服务器已连接，并列出两个工具：`review_markdown`、`open_markdown_file`
2. 让 Agent 调用一次 `review_markdown`（如提交一行 `# Hello`）。正常表现：
   - Mark Review 窗口自动启动并显示内容（首次启动最长等待约 12 秒）
   - 工具调用阻塞等待，直到你在界面上点「确认通过」或「提出修改」，随后返回最终 Markdown 与裁决

##### MCP 工具参数说明

| 工具 | 参数 | 说明 |
| --- | --- | --- |
| `review_markdown` | `content` / `file_path` | 二选一：Markdown 内容字符串，或本地文件的绝对路径 |
| | `title` | 可选，审阅窗口标题 |
| | `wait_for_review` | 默认 `true`，阻塞等待人工裁决；设为 `false` 则只打开不等待 |
| `open_markdown_file` | `file_path`（必填） | 打开本地 Markdown 文件预览，不等待审阅结果 |
| | `title` | 可选，窗口标题 |

##### 常见问题

- **调用工具报 "timed out waiting for mark-review GUI to start"**：应用未能启动。macOS 首次运行若被 Gatekeeper 拦截，到「系统设置 → 隐私与安全性」中允许运行；Linux AppImage 需先 `chmod +x`
- **GUI 明明在运行但仍超时**：检查 `~/.mark-review/server.json`（Windows 为 `%USERPROFILE%\.mark-review\server.json`）是否存在且端口正确；删除该文件后重启应用让它重新写入
- **客户端看不到工具**：确认 JSON 语法正确、`command` 为绝对路径、修改配置后已重启客户端；Claude Code 可用 `claude mcp list` 检查连接状态

### 📄 License

MIT
