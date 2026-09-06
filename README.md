# Unweft

**解开页面，舒展文脉。**

Unweft 在本地将 PDF 转换为可重排、便于阅读的 HTML。名称取“解开编织”的意象，表达从固定页面中恢复阅读脉络；与将 HTML 内容编排成分页文档的 Pageweft 相互呼应。

仓库保存源码、文档和合成测试样本。WASM 构建产物、PDFium 运行库、分发包和 `output/` 中的本地验收证据不纳入版本控制；首次克隆后需按下文步骤构建。文档中的本地产物链接仅在生成相应文件后可用。

当前目标架构采用纯 Rust 转换核心，并编译为 WASM。依赖约束、实施阶段和验收条件见[实现方案](docs/pure-rust-plan.md)。

纯 Rust 实现位于 `crates/unweft`，独立浏览器入口为 `pure.html`。它使用单个 WASM 模块，不回退到 PDFium；旧原型保留为迁移基线。当前验证证据与剩余限制见[接入与验收](docs/pure-rust-implementation.md)。

## 纯 Rust WASM

```sh
rustup target add wasm32-unknown-unknown
npm test
npm run build
npm run dev
```

打开[纯 Rust 演示页面](http://127.0.0.1:4173/pure.html)。

```js
import { convertPdf } from './pure-converter.js';

const controller = new AbortController();
const result = await convertPdf(new Uint8Array(await file.arrayBuffer()), {
  password: '',
  signal: controller.signal,
  onProgress: ({ stage, page, total }) => console.log(stage, page, total),
});
// result.html 是内嵌 PNG 图片和 CSS 的独立 HTML 文档。
// 默认正文为 18px、行距为 1.8，图注和 h1–h6 标题使用独立样式。
```

无需重新转换 PDF，即可调整已保存 HTML 的阅读格式：

```js
import { formatHtml } from './pure-converter.js';
const html = await formatHtml(result.html, {
  fontSize: 20, captionFontSize: 15, lineHeight: 1.8, hideRunning: true,
});
```

演示页面提供阅读格式控件，也支持重新打开已生成的 HTML。识别出的重复页眉页脚可以隐藏并恢复，正文与资源始终保留。选项和限制见[阅读格式与段落延续](docs/reading-format.md)。

检测到的公式完整渲染为高清 PNG，默认达到 28px 正文字号下的 3 倍像素密度（`mathPixelRatio: 1–6`），随阅读字号缩放，并在自身区域内滚动。未嵌入中文字体时使用随 WASM 分发的 Noto Sans CJK 字体，文字直接进入 PNG。这种方式保留公式外观，不恢复 LaTeX 或 MathML，也不提供逐符号选择。旧 HTML 需重新转换 PDF 才能获得高清图片。

固定 200 页、全篇字形/图片数量和 WASM 512 MiB 构建上限已移除。`limits` 集中配置资源预算，默认输入 128 MiB、累计 PNG 256 MiB、HTML 512 MiB；保留单图、解压和递归保护。`convertPdf(bytes, { limits })` 与 `formatHtml(html, readingOptions, { limits })` 使用相同预算字段，CLI 支持第三个参数 `limits.json`。这些数值不是实际内存上限；完整 HTML、PDF 对象与浏览器传输仍需内存，不能承诺任意大小文件都可完成。字段见 [pure-converter.d.ts](web/pure-converter.d.ts)，本轮结果见[顺序修复验收](docs/ordered-fixes.md)。

将 `pure-converter.js`、`pure-worker.js`、`pure-converter.d.ts` 和 `pure-pkg/` 一起分发，并保留相对路径。通过应用的本地资源源站提供这些文件，设置正确的 JavaScript 和 WASM MIME 类型。转换算法全部由 Rust 实现；JavaScript 负责字节数据、Worker、进度和取消。
输入缓冲区始终由调用方持有，每次运行独立创建并释放一个 Worker。接入目标为当前版本的浏览器和 WebView，使用模块不要求安装特定的 Capacitor 或 Electron 包。真机、应用打包和复杂版式质量仍需分别验收。

执行 `npm run build` 后，运行 `python3 scripts/package-rust.py`，生成包含接入文件、第三方声明和 SHA-256 哈希的
[`output/unweft/unweft-wasm.zip`](output/unweft/unweft-wasm.zip)。Rust crate 和命令行工具均命名为
`unweft`，生成的 WASM 入口为 `pure-pkg/unweft.js`。命令行调用方式为
`cargo run --manifest-path crates/unweft/Cargo.toml -- input.pdf output.html`。
根目录中的 `unweft-pdfium` crate 保留旧原型。已生成 HTML 的 `pdf2html` / `rust-reading-v1` 格式标记继续保留，以兼容重新打开。

## 既有 Rust + PDFium 原型

这是面向浏览器环境的本地转换原型，设计上可供 Capacitor 和 Electron 复用。Rust 负责文字与图片提取、阅读顺序、段落、基本样式和 HTML 序列化；PDFium 负责解析和页面渲染。

## 运行旧原型

环境要求：已安装 `wasm32-unknown-unknown` 目标的 Rust、wasm-pack、Node.js 22+ 和 `tar`。

```sh
rustup target add wasm32-unknown-unknown
npm run setup:pdfium
npm run fixture
npm run build:pdfium
npm run dev
```

打开[旧原型演示页面](http://127.0.0.1:4173)，选择 PDF，或点击 **Try sample**（试用示例）。转换在 Worker 中运行，文档不会上传。下载的 HTML 自带 CSS 和 PNG 图片，可脱离转换器独立打开。

`npm run setup:pdfium` 下载 PDFium 7902 并校验 SHA-256。使用已下载的压缩包时，设置 `PDFIUM_ARCHIVE=/absolute/path/wasm.tgz`。此后的转换仅访问应用本地资源，不需要其他网络请求。

## 旧原型的 JavaScript / TypeScript 接口

```js
import { convertPdf } from './converter.js';

const controller = new AbortController();
const result = await convertPdf(new Uint8Array(await file.arrayBuffer()), {
  signal: controller.signal,
  onProgress: ({ page, total }) => console.log(page, total),
});

// 返回结果：{ html, pages, paragraphs, images, warnings }
// 调用 controller.abort() 可取消转换；调用方的输入缓冲区仍然可用。
```

将 `converter.js`、`worker.js`、`pkg/` 和 `vendor/` 一起分发，并保留相对路径。接口声明见 `converter.d.ts`。每次转换创建一个 Worker，并在成功、错误或取消时终止，释放两个 WASM 堆。进度报告表示逐页提取；最后一页提取完成后再重建文档。

Capacitor 应通过文件适配层获取 PDF 字节，再调用共享接口。Electron 渲染进程可在启用上下文隔离的情况下使用同一接口，无需启用 Node 集成。固定版本的构建采用单线程，不要求 SharedArrayBuffer、COOP 或 COEP。具体 WebView 版本、资源提供策略和打包后的 Electron 仍须在接入应用中验证。

## 旧原型的输出与限制

- 文字保留为可选择的 HTML。折行合并为段落，中日韩文字接续时避免额外插入空格。基本粗体、斜体、颜色和字号以行内样式保留。
- 阅读顺序通过页面几何分区确定。跨页、跨栏接续采用保守条件：字号匹配、位置从底部回到顶部，且末尾没有句末标点。因此部分连续段落仍会被保留为多个段落。
- 重复的小字号页边文字和疑似页码保留在可展开的 **Page margins**（页边内容）区域，并给出提示。正文字号的重复文字保留在主阅读流中。标题和图注采用启发式识别，复杂文档仍需人工检查。
- 栅格图片和矢量区域以渲染页面的 PNG 裁剪图输出，保留遮罩和变换效果，但**不是无损提取原始图片文件**。页面栅格化上限约为 400 万像素，缩放上限为 PDF 点尺寸的 2 倍。
- 与渲染区域重叠的文字继续显示在阅读流中：仅凭几何关系无法区分图表标签和背景上的正文，因此标签可能同时出现在图片和可选择文字中。整页大小的矢量背景会被省略并给出提示；批注不单独导出，但检测到时会报告。
- `figure` / `figcaption` 关联附近带编号的 `Figure` / `Fig.` / `图` / `圖` 图注。复杂子图、表格、公式、含文字的图表和特殊版式尚不能完整重建。
- 不提供 OCR。扫描页在无法提取文字时返回页面图像并给出提示；无法读取的字符或视觉区域也会报告提示，不据此声称转换成功率。
- 加密文档可传入 `password`。无效输入会使 Promise 拒绝。预览 iframe 启用沙箱，PDF 文字经过 HTML 转义。
- 原型限制：PDF 输入 64 MiB、200 页、每页 10 万字符/全篇 100 万字符、每页 128 个图像区域/全篇 500 个、PNG 编码数据 24 MiB、最终 HTML 48 MiB。超出预算时整次转换失败，不返回部分 HTML。这些限制不代表已测得的移动端内存上限。

## 旧原型的构建来源

- Rust 桥接层：`pdfium-render` 源码提交 `6cee8b9a3951832ac0ff62ce4c32800278001cb8`，源码版本为 0.9.4。该版本包含上游重复释放修复，选用时尚未发布到 crates.io。
- PDFium 运行时：[pdfium-lib 7902 版本](https://github.com/paulocoutinhox/pdfium-lib/releases/tag/7902)，使用 Rust 桥接层支持的 `pdfium_7881` API 定义。两个 WASM 模块分别编译，在运行时连接。
- PDFium 压缩包 SHA-256：`153871da7e958a9440c84648eb45ddd9ad603efda9fcd8f021766dba5a9157a2`。
- `Cargo.lock` 固定 Rust 依赖。`web/pkg/` 和 `web/vendor/` 是生成产物。无需安装 npm 依赖，运行时也不依赖 CDN。
- `npm run test:pdfium` 运行 Rust 行为测试。`npm run fixture` 生成确定性的 PDF 样本，用于样式、阅读顺序、中文、页面旋转和背景文字验收。

已验证的构建、浏览器检查、输出大小和剩余接入工作见[验证结果](docs/wasm-validation.md)。

库的比较见[源码调查](docs/pdf-to-html-open-source-survey.md)，依赖许可见[第三方说明](THIRD_PARTY.md)。
