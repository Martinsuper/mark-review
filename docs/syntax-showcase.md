---
title: Mark Review 语法效果一览
author: Mark Review
date: 2026-12-08
tags: [markdown, showcase]
---

# 语法总览

本文档覆盖 Mark Review 编辑器（基于 Muya 引擎）支持的全部 Markdown 语法，逐段查看渲染效果。

> 打开方式：直接把本文件拖入 Mark Review 窗口，或用命令行 `mark-review docs/syntax-showcase.md`。

## 一、标题

一个 Markdown 文档最多支持六级标题：

# 一级标题

## 二级标题

### 三级标题

#### 四级标题

##### 五级标题

###### 六级标题

## 二、段落与强调

普通段落之间用空行分隔。**加粗**、*斜体*、***粗斜体***、~~删除线~~、`行内代码` 都是行内语法。

行内上下标：化学式 H~2~O 与 C~6~H~12~O~6~，序数词 29^th^，光速 c = 3×10^8^ m/s……
（注意：上标/下标标记需紧跟在字符之后，且内容不能包含空格；个别组合可能不生效，以实际渲染为准）

强制换行用行尾两个空格，或行尾反斜杠：  
上面这一行行尾有两个空格，所以和这一行是同一个段落里的两行。

被反斜杠转义的语法符号会原样显示：\*不是斜体\*、\# 不是标题、\`不是代码\`。

## 三、引用

> 单层引用：引用内容会显示在带竖线的块中。
>
> > 嵌套引用：引用中还可以继续嵌套引用。
> >
> > - 引用里也能放列表
> > - 也可以放 **强调** 等行内语法

## 四、列表

无序列表（`-`、`*`、`+` 均可）：

- 苹果
- 香蕉
  - 子项支持无限缩进嵌套
    - 再嵌套一层
- 橙子

有序列表（支持 `1.` 和 `1)`）：

1. 第一步：写下草稿
2. 第二步：AI 审阅
   1. 子步骤：补充论据
   2. 子步骤：核对引用
3. 第三步：人工确认

任务列表（点击复选框可直接勾选）：

- [x] 已完成：编写语法示例
- [ ] 待完成：AI 批注
- [ ] 待完成：人工审阅通过

## 五、表格

标准 GFM 表格，支持 `:---`（左对齐）、`:---:`（居中）、`---:`（右对齐），编辑器内支持拖拽调整列宽、行列菜单：

| 功能     | 语法                    | 支持情况 |
| :------- | :---------------------: | -------: |
| 加粗     | `**文本**`              |     支持 |
| 删除线   | `~~文本~~`              |     支持 |
| 上标     | `29^th^`                |     支持 |
| 下标     | `H~2~O`                 |     支持 |
| 脚注     | `[^1]`                  |     支持 |
| 数学公式 | `$E=mc^2$`              |     支持 |

## 六、代码块

代码块支持语法高亮和行号显示（本编辑器已开启行号）：

```javascript
// 行内演示：一个简单的求和函数
function sum(...nums) {
  return nums.reduce((a, b) => a + b, 0);
}

console.log(sum(1, 2, 3)); // 6
```

```python
def greet(name: str) -> str:
    """带类型注解的 Python 函数"""
    return f"Hello, {name}!"

print(greet("Mark Review"))
```

```bash
# Shell 脚本
git tag v0.1.0
git push origin v0.1.0
```

## 七、数学公式

行内公式：质能方程 $E = mc^2$，勾股定理 $a^2 + b^2 = c^2$。

独立公式块（`$$` 包裹）：

$$
\int_{-\infty}^{\infty} e^{-x^2}\,dx = \sqrt{\pi}
$$

$$
\hat{H}\Psi = E\Psi
$$

## 八、脚注

这里有一个脚注引用[^1]，还有一个带名字的脚注[^note]。

[^1]: 我是脚注内容，点击编号会跳转或弹出预览。
[^note]: 带名字的脚注：引用标记可以自定义名称，渲染时显示为编号。

## 九、Emoji 表情

输入英文冒号短代码即可：:tada: :smile: :rocket: :heart: :fire: :+1: :bulb: :coffee:

也可以直接输入 Unicode：🚀 😄 ✨ 🎉

## 十、链接与图片

普通链接：[Mark Review 主页](https://github.com/Martinsuper/mark-review)

自动链接：<https://github.com/Martinsuper/mark-review>

带标题的链接：[Tauri 官网](https://tauri.app "点击访问 Tauri")

图片（网络图片可直接显示，支持拖拽调整大小）：

![示例图片](https://img.shields.io/badge/Mark%20Review-v0.1.0-blue)

## 十一、HTML 片段

支持有限的内联 HTML：

<p style="text-align: center;">居中的一段 HTML 文字</p>

<kbd>Ctrl</kbd> + <kbd>Enter</kbd> 快速通过审阅

<details>
<summary>点开查看详情</summary>

details 内部仍然支持 **Markdown 语法**。

</details>

## 十二、图表

支持三种图表语法（代码块的语言标记决定渲染方式）。

### 12.1 Mermaid（流程图）

```mermaid
graph LR
    A[AI Agent] -->|提交 Markdown| B(Mark Review)
    B --> C{人工审阅}
    C -->|确认通过| D[继续任务]
    C -->|提出修改| A
```

### 12.2 Mermaid（时序图）

```mermaid
sequenceDiagram
    participant A as AI Agent
    participant M as Mark Review
    participant U as 用户
    A->>M: review_markdown(文档)
    M->>U: 弹出审阅面板
    U->>M: 确认通过 / 提出修改
    M->>A: 返回审阅结果
```

### 12.3 PlantUML（需要联网加载渲染服务）

```plantuml
@startuml
actor 用户
participant "Mark Review" as MR
用户 -> MR: 打开文档
MR -> 用户: 展示编辑器
@enduml
```

### 12.4 Vega-Lite（声明式统计图表）

```vega-lite
{
  "$schema": "https://vega.github.io/schema/vega-lite/v5.json",
  "description": "一个简单的柱状图",
  "data": {
    "values": [
      {"语法": "标题", "数量": 6},
      {"语法": "列表", "数量": 3},
      {"语法": "表格", "数量": 1},
      {"语法": "公式", "数量": 2},
      {"语法": "图表", "数量": 4}
    ]
  },
  "mark": "bar",
  "encoding": {
    "x": {"field": "语法", "type": "nominal"},
    "y": {"field": "数量", "type": "quantitative"}
  }
}
```

## 十三、分隔线

以下三种写法都渲染为水平分隔线：

---

***

## 十四、Front Matter

本文档顶部的 `---` 包裹部分就是 Front Matter（文档元数据），编辑器中会以特殊样式渲染，不参与正文：

```yaml
---
title: Mark Review 语法效果一览
author: Mark Review
---
```

## 备注

- Mermaid / PlantUML / Vega-Lite 图表渲染依赖图表库资源，首次渲染可能需要网络
- 表格、代码块、公式、脚注等区块语法前后需保留空行
- 本文件放在 `docs/syntax-showcase.md`，可作为回归测试素材
