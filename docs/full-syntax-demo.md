---
title: Mark Review 全语法渲染演示
author: Mark Review
date: 2026-12-08
tags: [markdown, muya, showcase, verification]
---

# Mark Review 全语法演示文档

本文档涵盖 Mark Review（基于 `@muyajs/core` 引擎）支持的全部 Markdown 块级、行内、公式、图表与 HTML 语法，用于全面验证最新版本的渲染效果。

> 提示：你可以在编辑器中直接点击任意段落进行所见即所得（WYSIWYG）编辑，或使用工具栏的打开、保存、全屏按钮。

---

## 一、标题（ATX 与 Setext）

### 1.1 ATX 六级标题

# 一级标题（H1）

## 二级标题（H2）

### 三级标题（H3）

#### 四级标题（H4）

##### 五级标题（H5）

###### 六级标题（H6）

### 1.2 Setext 标题

Setext 一级标题
===

Setext 二级标题
---

---

## 二、段落、强调与行内扩展

普通段落之间使用空行分隔。行内格式支持：**加粗文本**、*斜体文本*、***粗斜体文本***、~~删除线文本~~、`行内代码`。

扩展行内语法支持：

- 上标：质能方程 $E = mc^2$ 或纯文本上标 E = mc^2^、指数形式 x^n+1^
- 下标：水分子 H~2~O、二氧化碳 CO~2~、序列下标 a~i,j~
- 高亮标记：<mark>这是使用 HTML mark 标签实现的高亮文本</mark>
- 下划线：<u>这是下划线文本</u>
- 注音（Ruby）：<ruby>汉字<rt>hàn zì</rt></ruby>、<ruby>东京<rt>とうきょう</rt></ruby>
- 按键样式：<kbd>⌘</kbd> + <kbd>S</kbd> 保存文件，<kbd>⌘</kbd> + <kbd>O</kbd> 打开文件

强制换行（行尾两个空格）：  
上一行结尾有两个空格，因此与本行处于同一段落内并换行显示。

反斜杠转义：\*不是斜体\*、\# 不是标题、\`不是代码\`、\~不是下标\~、\^不是上标\^。

HTML 实体字符：版权 &copy;、长破折号 &mdash;、红心 &hearts;、右箭头 &rarr;。

---

## 三、引用块（单层、嵌套与复合内容）

> 这是一个单层引用块，左侧会有竖线装饰。
>
> > 这是嵌套引用块，内部还可以包含更多 Markdown 元素：
> >
> > - 引用内的无序列表项 **加粗**
> > - 引用内的 `行内代码` 与公式 $a^2 + b^2 = c^2$
> > - 甚至可以嵌套任务列表：
> >   - [x] 已确认引用嵌套渲染
> >   - [ ] 待继续验证其他语法

---

## 四、列表（无序、有序与任务列表）

### 4.1 无序列表（`-` / `*` / `+`）

- 一级项目 A
  - 二级子项 A.1
    - 三级子项 A.1.1
* 一级项目 B（使用 `*`）
+ 一级项目 C（使用 `+`）

### 4.2 有序列表

1. 第一步：编写 Markdown 文档
2. 第二步：通过 AI 或本地命令打开审阅
   1. 检查排版与行内样式
   2. 检查代码块、数学公式与图表渲染
3. 第三步：确认通过并保存

### 4.3 GFM 任务列表

- [x] 修复 `@muyajs/core` 样式表加载（`core.css`）
- [x] 修复 Mermaid 图表循环依赖渲染异常
- [x] 修正 `Muya` 初始化配置项类型
- [ ] 在新版桌面应用中完成全语法人工核验

---

## 五、GFM 表格

支持左对齐（`:---`）、居中对齐（`:---:`）、右对齐（`---:`），以及单元格内的行内语法：

| 语法类别 | 示例写法 | 支持程度 | 备注说明 |
| :--- | :---: | ---: | :--- |
| 加粗 / 斜体 | `**粗体**` / `*斜体*` | 100% | 标准 CommonMark 语法 |
| 上标 / 下标 | `x^2^` / `H~2~O` | 100% | 已开启 `superSubScript` |
| 高亮文本 | `<mark>高亮</mark>` | 100% | Muya 使用 `<mark>` 标签 |
| 行内公式 | `$E=mc^2$` | 100% | 由 KaTeX 渲染 |
| 脚注引用 | `[^1]` | 100% | 已开启 `footnote` |

---

## 六、代码块（多语言 PrismJS 语法高亮与行号）

```typescript
interface ReviewResult {
  status: 'approved' | 'changes_requested'
  comment: string | null
  filePath?: string
}

async function submitReview(requestId: string, result: ReviewResult): Promise<void> {
  const payload = { requestId, ...result }
  console.log('Submitting review:', JSON.stringify(payload))
}
```

```python
from dataclasses import dataclass

@dataclass
class MarkdownDoc:
    title: str
    lines: int

    def summary(self) -> str:
        return f"{self.title} ({self.lines} lines)"

print(MarkdownDoc("full-syntax-demo.md", 200).summary())
```

```rust
use std::fs;
use std::path::Path;

pub fn read_markdown(path: &Path) -> Result<String, std::io::Error> {
    let content = fs::read_to_string(path)?;
    Ok(content)
}
```

```bash
# 重新构建并启动最新版 Mark Review
npm run build && cargo tauri build --bundles app
open -n -a src-tauri/target/release/bundle/macos/mark-review.app --args docs/full-syntax-demo.md
```

```json
{
  "app": "mark-review",
  "engine": "@muyajs/core",
  "features": ["katex", "prismjs", "mermaid", "plantuml", "vega-lite"]
}
```

```sql
SELECT id, title, status, updated_at
FROM markdown_reviews
WHERE status = 'approved'
ORDER BY updated_at DESC
LIMIT 10;
```

```diff
- import './style.css'
+ import '@muyajs/core/lib/core.css'
+ import './style.css'
```

---

## 七、数学公式（KaTeX）

行内公式：质能方程 $E = mc^2$，以及等差数列求和公式 $\sum_{i=1}^{n} i = \frac{n(n+1)}{2}$。

独立公式块（积分与矩阵）：

$$
\int_{-\infty}^{\infty} e^{-x^2}\,dx = \sqrt{\pi}
$$

$$
A = \begin{pmatrix}
a_{11} & a_{12} & \cdots & a_{1n} \\
a_{21} & a_{22} & \cdots & a_{2n} \\
\vdots & \vdots & \ddots & \vdots \\
a_{m1} & a_{m2} & \cdots & a_{mn}
\end{pmatrix}
$$

---

## 八、脚注

这段文字包含第一个数字脚注引用[^1]，以及一个命名脚注引用[^muya]。

[^1]: 这是第一个脚注的详细说明内容，支持在编辑器中预览和跳转。
[^muya]: Muya 是 MarkText 项目的核心 WYSIWYG Markdown 编辑器引擎。

---

## 九、Emoji 表情

短代码语法：:tada: :rocket: :smile: :heart: :fire: :+1: :bulb: :coffee:

Unicode 原生表情：🎉 🚀 😄 ❤️ 🔥 👍 💡 ☕

---

## 十、链接与图片

- 普通链接：[Tauri 官网](https://tauri.app)
- 带标题链接：[Mark Review GitHub](https://github.com/Martinsuper/mark-review "访问项目仓库")
- 引用式链接：[查看 Muya 引擎][muya-repo]
- 尖括号自动链接：<https://github.com/Martinsuper/mark-review> 与邮箱 <hello@example.com>
- 裸 URL 自动识别：https://tauri.app/

[muya-repo]: https://github.com/marktext/muya "Muya Markdown Editor"

本地应用图标（打包内资源）：

![Mark Review Logo](/logo.png)

网络徽章图片（需联网）：

![Mark Review Badge](https://img.shields.io/badge/Mark%20Review-v0.1.0-21b56f)

---

## 十一、HTML 片段

<p style="text-align: center; color: #188c55;">这是一段居中的自定义样式 HTML 段落</p>

快捷键组合提示：<kbd>⌘</kbd> + <kbd>Enter</kbd> 快速确认通过审阅，<mark>重点内容高亮</mark>。

<details>
<summary>点击展开折叠详情（details / summary）</summary>

折叠块内部同样可以正常渲染 **加粗**、`行内代码` 以及列表：

1. 折叠项一
2. 折叠项二

</details>

---

## 十二、图表渲染（Mermaid / PlantUML / Vega-Lite）

### 12.1 Mermaid 流程图

```mermaid
graph LR
    A[编写 Markdown] --> B{Mark Review 渲染}
    B -->|样式正常| C[KaTeX / Prism / 表格]
    B -->|图表正常| D[Mermaid / PlantUML / Vega-Lite]
    C --> E[审阅通过]
    D --> E
```

### 12.2 Mermaid 时序图

```mermaid
sequenceDiagram
    participant U as 用户 / AI
    participant T as Tauri 后端
    participant M as Muya 编辑器
    U->>T: 打开 full-syntax-demo.md
    T->>M: 发送 DocumentPayload
    M-->>U: 渲染完整 Markdown 视图
```

### 12.3 Mermaid 饼图

```mermaid
pie title Mark Review 支持的图表类型
    "Mermaid" : 50
    "Vega-Lite" : 30
    "PlantUML" : 20
```

### 12.4 PlantUML 时序图（需联网请求渲染服务）

```plantuml
@startuml
actor 开发者
participant "Mark Review" as MR
开发者 -> MR: 传入 full-syntax-demo.md
MR --> 开发者: 实时所见即所得渲染
@enduml
```

### 12.5 Vega-Lite 声明式柱状图

```vega-lite
{
  "$schema": "https://vega.github.io/schema/vega-lite/v6.json",
  "description": "Markdown 语法覆盖统计",
  "width": 420,
  "height": 220,
  "data": {
    "values": [
      {"类别": "标题与段落", "示例数": 12},
      {"类别": "列表与引用", "示例数": 8},
      {"类别": "代码高亮", "示例数": 7},
      {"类别": "数学公式", "示例数": 4},
      {"类别": "图表渲染", "示例数": 5}
    ]
  },
  "mark": {"type": "bar", "cornerRadiusTopLeft": 4, "cornerRadiusTopRight": 4, "color": "#21b56f"},
  "encoding": {
    "x": {"field": "类别", "type": "nominal", "axis": {"labelAngle": 0}},
    "y": {"field": "示例数", "type": "quantitative"}
  }
}
```

---

## 十三、水平分隔线

上方和下方分别使用了 `---`、`***` 与 `___` 三种水平分隔线写法：

***

___

*文档结束 — 以上内容用于验证 Mark Review 最新版本的完整 Markdown 渲染能力。*
