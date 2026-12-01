# Unweft

[![CI](https://github.com/dxc111/unweft/actions/workflows/ci.yml/badge.svg)](https://github.com/dxc111/unweft/actions/workflows/ci.yml)
[![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg)](./LICENSE)
[![Rust](https://img.shields.io/badge/Rust-2024_Edition-dea584?logo=rust)](./crates/unweft/Cargo.toml)
[![WebAssembly](https://img.shields.io/badge/Target-WebAssembly_%2B_Native_CLI-654ff0?logo=webassembly)](./docs/ARCHITECTURE.md)

[English](./README.md) | **简体中文**

> **解开固定页面，舒展文档文脉。**

**Unweft** 是一个本地优先（Local-First）的 **PDF 结构化逆向解析与可重排 HTML 转换引擎**，采用 **100% 纯安全 Rust** 编写并编译为**单模块 WebAssembly**（`wasm32-unknown-unknown`）。它在浏览器 `Web Worker` 或本地命令行中直接完成阅读顺序重建、跨栏/跨页中英文段落续接、矢量网格与三线表拓扑恢复、双语图注绑定与高像素密度数学公式保留——**零服务端上传、零数据出域风险、零 C/C++ PDFium 运行时依赖**。

名称取“解开编织（Unweave）”之意，与将 HTML 编排为分页出版物的姊妹项目 [**Pageweft**](https://github.com/dxc111/page-weft) 相互呼应，同时服务于**跨端自适应流式阅读**与**企业级 RAG / Agentic Document Processing 结构化文档摄入**。

---

## 核心特性

固定版面 PDF 天生缺失语义流：双栏论文容易左右串栏、中文折行碎成单行、内嵌子集字体映射丢失变乱码、学术三线表退化为无序文本。Unweft 在底层流解析与几何拓扑层系统解决这些问题：

- **纯 Rust 单模块 WASM 内核**：核心位于 `crates/unweft`（基于 `lopdf`、`skrifa`、`read-fonts`、`hayro`），同一套源码同时编译为原生 CLI/库与浏览器 WASM 模块，无需 C++ 桥接，也不要求 `SharedArrayBuffer` / COOP / COEP 响应头。
- **证据优先的字体与字形解码**：严格按 `ActualText` → `ToUnicode` → Adobe 预定义/内嵌 CMap → 竖排 CID `DW2`/`W2` 度量 → 内嵌 Type1/CFF/TrueType 轮廓顺序解析。遇到缺失 Unicode 映射的符号字体时，精确提取原始字形输出 `<svg class="pdf-glyph">`，绝不凭上下文猜测篡改原文。
- **结构化阅读顺序与跨页续段**：在 PDF 标记结构树（`MCID`）完整无歧义时优先采用，混合或残缺页面自动回退几何分栏并记录诊断；保守处理跨栏、跨页中英文段落续接与本篇词形核验断词恢复，并将连续页码/页眉页脚隔离至可逆展开的 `<aside>` 区域。
- **矢量边缘表格拓扑与双语图注关联**：从裁剪后的矢量直线段恢复有框网格表与局部横线三线表（支持 `rowspan` / `colspan` 与共享多级表头），支持多面板组合图及中英文双语图注（`Figure` / `图`）双向绑定。
- **3 倍高清数学公式区域保留**：结构化隔离行内与块级公式（避免把 `320 m²/g` 等普通单位或编号误判为公式），默认按 `28px` 阅读字号下的 `3x` 像素密度独立渲染 PNG，并内置离线 Noto Sans CJK 回退字体渲染公式内中文条件。
- **统一显式资源配额（`ResourceLimits`）**：移除生硬的 200 页上限，在 Rust、WASM 与 CLI 统一执行显式字节与像素预算（默认输入 `128 MiB`、累计 PNG `256 MiB`、HTML `512 MiB`），超限时快速明确报错，绝不静默丢页或偷降清晰度。

---

## 架构管线

```mermaid
flowchart LR
  A[PDF 字节流] --> B[PDF I/O 与资源配额守卫]
  B --> C[字体 / CMap / 字形轮廓解码]
  C --> D[内容流状态机: 字形与矢量路径]
  D --> E[分栏 / 表格拓扑 / 图组 / 公式识别]
  E --> F[阅读顺序与跨栏跨页续接]
  F --> G[逐页 CPU 栅格化与无损通道瘦身]
  G --> H[独立自包含可重排 HTML]
  H --> I[幂等 formatHtml 阅读样式重排]
```

完整分层职责见 [`docs/ARCHITECTURE.md`](./docs/ARCHITECTURE.md)，核心架构决策记录见 [`docs/adr/`](./docs/adr/)。

---

## 验证指标与工程实证

以下指标均可由仓库内测试套件与验收脚本复现（详见 [`docs/ordered-fixes.md`](./docs/ordered-fixes.md)）：

| 验证维度 | 实测结果 |
| --- | --- |
| **纯 Rust 自动化测试门禁** | **82 / 82** 项单元与集成测试全通过（覆盖字体程序、流提取、版面关系、语义续接、数学公式、表格、容量配额等 8 大套件），`clippy -D warnings` 零警告 |
| **真实复杂语料双端一致性** | **34 份真实 PDF / 1,942 页**（涵盖双栏论文、古籍、法学期刊至 704 页扫描教材）：原生 CLI 与 Chrome WASM **34 / 34 结构与文本 100% 一致**（28 份整文件逐字节一致） |
| **内嵌图像完整性** | **2,939 / 2,939** 张导出 PNG 在浏览器真实解码通过，**0 全白漏图**，无损剔除冗余透明/彩色通道后像素 100% 一致 |
| **跨屏宽与大字号自适应** | **48 / 48** 项视口检查通过（8 个代表复杂页 × `18px/28px` 字号 × `320px/390px/1100px` 屏宽），公式最低像素密度 `≥ 3x`，宽表与长公式局部平滑滚动 |
| **Worker 内存回收与所有权** | 每次转换独立创建并在完成/报错/`AbortSignal` 取消时立即终止 Worker 释放线性内存；调用方 `Uint8Array` 缓冲区永不分离（Detached） |

---

## 快速开始

### 环境要求

- **Rust** `1.93+`，并安装 `wasm32-unknown-unknown` 目标：`rustup target add wasm32-unknown-unknown`
- **wasm-pack**（用于构建浏览器端 WASM 包）
- **Node.js** `22+`（仅用于本地静态预览服务与打包脚本，无运行时 npm 依赖）

### 运行测试与交互式 Playground

```bash
# 运行 82 项纯 Rust 单元与集成测试
npm test

# 构建纯 Rust WASM 产物并启动本地预览服务
npm run build
npm run dev
```

浏览器打开 **[`http://127.0.0.1:4173/playground.html`](http://127.0.0.1:4173/playground.html)** 体验双栏工作区：
- 左右同屏对照原始 PDF 与重排后的流式 HTML，内置 4 份典型版式样本，支持拖入本地文件与密码解密；
- 无需重新解析 PDF 即可实时调节字号、图注比例、行距及切换重复页眉页脚显隐；
- 查看结构化诊断报告、HTML 源码并一键下载可离线独立打开的 `.html` 文件。

---

## 接入方式

### 1. 浏览器 / WebView Worker 接口（`JavaScript / TypeScript`）

将 `pure-converter.js`、`pure-worker.js`、`pure-converter.d.ts` 与 `pure-pkg/` 同目录分发至本地资源源站：

```ts
import { convertPdf, formatHtml } from './pure-converter.js';

const controller = new AbortController();

const result = await convertPdf(new Uint8Array(await file.arrayBuffer()), {
  password: '',
  mathPixelRatio: 3,
  signal: controller.signal,
  onProgress: ({ stage, page, total }) => {
    console.log(`[${stage}] ${page}/${total}`);
  },
});

// result.html 为内嵌 CSS 与 PNG 的独立可离线 HTML 文档
// 无需重新转换 PDF，即可幂等调整阅读排版参数：
const updatedHtml = await formatHtml(result.html, {
  fontSize: 20,
  captionFontSize: 15,
  lineHeight: 1.8,
  hideRunning: true,
});
```

完整类型定义与 `ResourceLimits` 字段说明见 [`web/pure-converter.d.ts`](./web/pure-converter.d.ts)。

### 2. 原生命令行（CLI）

```bash
cargo run --manifest-path crates/unweft/Cargo.toml --release -- input.pdf output.html
# 可选第三个参数传入自定义资源配额 JSON：
cargo run --manifest-path crates/unweft/Cargo.toml --release -- input.pdf output.html limits.json
```

### 3. 构建独立分发压缩包

执行 `npm run build` 后运行 `python3 scripts/package-rust.py`，即可生成附带第三方声明与逐文件 SHA-256 校验清单的 `output/unweft/unweft-wasm.zip`。

---

## 能力边界说明

- **内置不包含 OCR**：无文本层的纯扫描页会保留整页图像并给出明确诊断，不会虚报文字提取成功。
- **公式保留视觉外观**：公式以高 DPI PNG 呈现，不逆向猜测生成 LaTeX 或 MathML（详见 [ADR 0002](./docs/adr/0002-high-dpi-formula-rasterization.md)）。
- **源文档编码缺陷不盲猜**：若源 PDF 自身的 `ToUnicode` 或隐藏 OCR 层已写错字符，Unweft 保留原始字符证据与诊断，不按上下文猜字替换。

---

## AI-Native 工程规范与文档导航

本仓库遵循面向人类工程师与 AI Coding Agent（Claude Code / Codex / Cursor）协同的渐进式文档架构：

- [`CLAUDE.md`](./CLAUDE.md) — Claude Code 快速入口、验证门禁命令与按主题路由表
- [`AGENTS.md`](./AGENTS.md) — 模块职责边界、四大不可违背解析不变量与垂直切片 TDD 规范
- [`GLOSSARY.md`](./GLOSSARY.md) — 领域统一语言词典（`Glyph Evidence`、`Table Topology`、`ResourceLimits` 等）
- [`docs/README.md`](./docs/README.md) — 架构文档、ADR 决策记录、开源方案调研与全量语料验收索引

---

## 许可证

基于 [MIT License](./LICENSE) 开源。随附字体与第三方依赖声明见 [`crates/unweft/data/NOTICE.md`](./crates/unweft/data/NOTICE.md) 与 [`THIRD_PARTY.md`](./THIRD_PARTY.md)。
