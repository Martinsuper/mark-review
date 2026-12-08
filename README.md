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
- **审阅工作流**：浮动审阅面板，一键「确认通过」/「提出修改」，支持附加批注；`⌘ + Enter` 快捷通过
- **脏标记与自动标题**：文档修改状态实时显示，标题栏展示文件名
- **AI 审阅中徽标**：收到 Agent 请求时顶部显示审阅状态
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

#### 配置 MCP（以 Claude Code 为例）

无需手动拉起服务：MCP 模式会自动检测 GUI 是否在线，未运行时自动启动。只需在 MCP 客户端注册本应用二进制即可：

```json
{
  "mcpServers": {
    "mark-review": {
      "command": "/Applications/mark-review.app/Contents/MacOS/mark-review",
      "args": ["--mcp"]
    }
  }
}
```

### 📄 License

MIT
