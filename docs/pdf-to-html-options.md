# PDF 转 HTML：Capacitor / Electron 选型

2026-09-05 决策更新：主线已改为[纯 Rust 实现方案](pure-rust-plan.md)。下文保留 2026-09-04 的选型调查与接入参考，不再代表当前实施建议。

核对日期：2026-09-04。依据官方文档与源码；未安装转换器、未转换实际 PDF、未做真机或 Electron 打包验收。当前工作目录为空目录起步，尚未初始化 Git。

需求中的 `figtion` 暂按 `figcaption`（图片说明）理解。优先级为文字、图片、段落连续性在前，粗斜体、颜色和字号其次，原字体后置。**历史候选与排序见[广泛开源调查](./pdf-to-html-open-source-survey.md)**；本文保留第一轮 API 与接入细节。

## 历史建议（已由纯 Rust 方案取代）

- **直接修改已有语义 HTML 实现**：优先验证 [BoxPDF](https://github.com/earonesty/streaming-pdf-reader) 与 [pdf_oxide](https://github.com/yfedoseev/pdf_oxide)。两者都有页内合段，但跨页正文接续需补；后者还需扩展 WASM 图片选项与正文中的图片顺序。
- **自建共享重建层**：比较 MuPDF 结构化文本 / XHTML、PDFium 与 PDF.js。它们提供提取基础，连续段落与图注仍需文档级算法。MuPDF 的定位 `asHTML()` 示例用于接口说明，不作为本次语义输出的首选。[MuPDF 输出格式](https://mupdf.readthedocs.io/en/latest/reference/common/document-writer-options.html)、[PDF.js API](https://mozilla.github.io/pdf.js/api/draft/module-pdfjsLib-PDFPageProxy.html)
- **图片与图注、阅读顺序等结构优先**：先验证 **Docling**。其 HTML 图片输出器明确生成 `figure` / `figcaption`，适合自建服务；Electron 也可配套本地 Python 进程。[输出源码](https://github.com/docling-project/docling-core/blob/main/docling_core/transforms/serializer/html.py)、[运行环境](https://github.com/docling-project/docling)

上述是基于接口及运行时的选型判断，不是转换质量排名。

| 方案 | 实际 HTML 能力 | 图片与图注 | Capacitor / Electron 接入 |
| --- | --- | --- | --- |
| MuPDF.js | 带定位和部分样式的 HTML | 图片可保留，图注关联需补充 | 浏览器 WASM 候选；Electron 有官方示例 |
| PDF.js | 需自行实现 HTML 输出 | 读取已有结构，缺失时自行恢复 | 浏览器 JS；需检查目标 WebView |
| Docling | 原生 HTML 导出 | 输出器支持 figure / figcaption | Python / 模型服务；桌面可做本地进程 |
| MinerU | Markdown / JSON，再生成 HTML | JSON 有 image_caption | Python / 模型服务；桌面可做本地进程 |
| pdf2htmlEX | 强调原字体与位置的 HTML | 未找到语义图注保证 | 原生二进制，也已找到第三方 WASM 构建配方 |

各项来源与具体边界见下面对应方案；“两端显示转换结果”不等于“在两端 WebView 内完成转换”。

## 为什么“带样式”和 `figcaption` 是两项能力

固定版面 HTML 可以使用定位文字、图片和 CSS 重现页面；可重排 HTML 则需要段落、标题、图表及阅读顺序。PDF.js 的 `getStructTree()` 在页面没有结构树时返回 `null`，因此转换器不能假设输入总有可用语义。[PDFPageProxy API](https://mozilla.github.io/pdf.js/api/draft/module-pdfjsLib-PDFPageProxy.html)

目标结构可以是：

```html
<figure>
  <img src="assets/figure-1.png" alt="">
  <figcaption>图 1：实验装置示意图</figcaption>
</figure>
```

这是目标 HTML 示例。写出标签很容易，可靠确定“这段文字属于哪张图”才是识别任务；图注文字和图片替代文本也应分别保存。

## MuPDF.js：本地转换候选

官方 `mupdf` 是 C 引擎的 WebAssembly 封装，支持现代浏览器与 Node.js，使用 ESM；不要与旧社区包 `mupdf-js` 混淆。官方还有 Electron 示例。Capacitor 可接入属于基于 Web 运行时的推断，尚无本项目真机证据。[官方 README](https://github.com/ArtifexSoftware/mupdf.js)、[Electron 示例说明](https://mupdfjs.readthedocs.io/en/latest/apps/desktop/index.html)、[Capacitor 运行时](https://capacitorjs.com/docs)

`page.toStructuredText(options)` 可配合 `asHTML(id)` 或 `walk()`；`preserve-images` 保留图片，`preserve-spans` 保留行内不同文字片段，`structured` 收集已有结构标记。[StructuredText API](https://mupdf.readthedocs.io/en/latest/reference/javascript/types/StructuredText.html)、[选项](https://mupdf.readthedocs.io/en/latest/reference/common/stext-options.html)

核对当前 HTML 输出源码后，能力边界如下：[stext-output.c](https://github.com/ArtifexSoftware/mupdf/blob/master/source/fitz/stext-output.c)

- 输出字体族、字号、粗体、斜体、颜色及定位信息；图片使用内嵌 data URI。
- 输出依赖固定页面坐标，不能直接当成适合手机重排的文章结构。
- 该输出路径没有完整导出原字体文件；设备缺字体时可能发生替代。
- HTML 分支处理文字、图片与结构块，没有完整重绘矢量、遮罩、裁剪等页面绘制效果的承诺，不能把引擎渲染保真等同于 HTML 保真。
- 当前结构到 HTML 的映射没有专门生成 `figure` / `figcaption`；图片与图注关系仍需自己恢复。
- 纯扫描页保留成图片不等于识别出文字或图注；OCR 应作为独立能力验证。

下面仅展示调用位置，依据官方 API 编写，尚未安装运行。返回单页 HTML 片段，未实现图注识别、OCR 或字体打包：

```js
import * as mupdf from 'mupdf';

export function pdfPageToHtml(pdfBytes, pageIndex = 0) {
  const doc = mupdf.Document.openDocument(pdfBytes, 'application/pdf');
  let page;
  let text;
  try {
    page = doc.loadPage(pageIndex);
    text = page.toStructuredText('preserve-images,preserve-spans');
    return `<style>
      .pdf-page > div { position: relative; background: white; }
      .pdf-page p { position: absolute; white-space: pre; margin: 0; }
      .pdf-page img { left: 0; top: 0; }
    </style><div class="pdf-page">${text.asHTML(pageIndex + 1)}</div>`;
  } finally {
    text?.destroy();
    page?.destroy();
    doc.destroy();
  }
}
```

`asHTML()` 是页面片段，需提供对应页面定位 CSS；示例用局部类名承载。对象释放方式见[官方内存管理说明](https://mupdfjs.readthedocs.io/en/latest/how-to-guide/destroy.html)。WASM 的资源路径和加载配置仍需按所用打包器接入。

## PDF.js：自建结构转换的基础

- `getTextContent()` 提供文字片段、变换矩阵、尺寸、字体关联；`styles` 提供部分字体度量，不是完整 CSS 样式表，不能直接保留全部原始样式。[文字数据定义](https://mozilla.github.io/pdf.js/api/draft/module-pdfjsLib.html)
- `getTextContent({ includeMarkedContent: true })` 与 `getStructTree()` 可用于关联已有结构；无结构页需要另外分析阅读顺序、段落、图表和图注。[页面 API](https://mozilla.github.io/pdf.js/api/draft/module-pdfjsLib-PDFPageProxy.html)
- Canvas 及文字选择层适合查看 PDF；把它们放进 HTML 容器不能替代 `p`、`table`、`figure` 等结构化导出。[官方架构说明](https://mozilla.github.io/pdf.js/getting_started/)
- 使用目标 WebView 支持的构建并固定版本。当前官方 FAQ 将 Safari 18+ 列在 legacy 构建的 Mostly 支持范围；不能仅凭桌面 Chrome 通过推断旧 iOS 也通过。[兼容性说明](https://github.com/mozilla/pdf.js/wiki/Frequently-Asked-Questions)

## Docling：图注结构优先

`HTMLPictureSerializer` 调用 `serialize_captions(..., tag="figcaption")`，将图注及图片包入 `figure`。这是输出器能保留已关联图注的证据，实际输入 PDF 的检测与关联正确率仍要验收。[HTML 序列化源码](https://github.com/docling-project/docling-core/blob/main/docling_core/transforms/serializer/html.py)

官方导出例子启用 `generate_picture_images`、`generate_page_images`，通过 `save_as_html(..., image_mode=ImageRefMode.REFERENCED)` 输出 HTML 和图片资源。可配置图像分辨率。[完整示例](https://docling-project.github.io/docling/_generated/examples/export_figures/)

适合把识别出的标题、段落、表格、图片与图注输出成可重排 HTML，再用应用 CSS 呈现。HTML 导出能力不能证明原字体、字号、颜色和整页几何关系全部保留；若需要这些样式，应单独检查输出及中间数据。

项目要求 Python 3.10+，支持桌面操作系统；代码为 MIT，模型许可单独核对。现有 `docling-serve` 可供服务化接入。由此判断，它更适合转换服务或 Electron 的独立本地进程，不是可以直接塞进 Capacitor WebView 的 JS 库。[项目说明](https://github.com/docling-project/docling)、[docling-serve](https://github.com/docling-project/docling-serve)

## 其他候选

- **MinerU**：主产物是 Markdown 与 JSON；`image` 项包含 `img_path`、`image_caption[]`、位置及页码，可映射成 `figure`。表格字段含 HTML 不等于整篇文档原生导出 HTML。推荐锁定后端和输出数据结构，再做 HTML 适配层。[输出格式](https://opendatalab.github.io/MinerU/reference/output_files/)
- MinerU 的官方运行矩阵包含 Python、桌面系统及模型资源要求；当前许可有 Apache-2.0 之外的附加条款，不能当作纯 Apache-2.0 包处理。[部署要求](https://opendatalab.github.io/MinerU/quick_start/)、[许可](https://github.com/opendatalab/MinerU/blob/master/LICENSE.md)
- **pdf2htmlEX**：目标是保留字体、位置及页面外观，主项目 GPLv3+；已找到[第三方 WASM 构建配方](https://github.com/Edge-Tools/pdf2htmlex-wasm)，其许可声明与上游不同，需按选用版本核对。当前文字、图片、连续段落优先时作为视觉对照，语义图注仍需补充。[项目说明](https://github.com/pdf2htmlEX/pdf2htmlEX)、[上游许可](https://github.com/pdf2htmlEX/pdf2htmlEX/blob/master/LICENSE)
- **Marker**：有 HTML 与 JSON 输出及图片/图注分组，需 Python 和推理依赖。代码与模型许可分别核对；标准 `figure` / `figcaption` 标签要求仍需检查输出或后处理。[项目](https://github.com/datalab-to/marker)、[模型许可](https://github.com/datalab-to/marker/blob/master/MODEL_LICENSE)
- **Adobe PDF Extract**：云端提取结构、文字样式信息、图片等，HTML 需要自行生成；不能因为有 Node SDK 就视为本地转换引擎。本轮未找到可靠图注配对的明确保证。[官方 API](https://developer.adobe.com/document-services/docs/overview/pdf-extract-api/)

## 两端接入建议

以下是建议架构，尚未实现：

1. 共享转换核心接收 `Uint8Array` / `ArrayBuffer`，避免核心依赖 Node 文件 API。
2. Capacitor 用文件适配层读取 PDF，转换任务放到 Web Worker；WASM、Worker 与必要字体资源随应用打包。设备文件 URL 需要时使用 `Capacitor.convertFileSrc()` 转换。[Capacitor 文件 URL](https://capacitorjs.com/docs/core-apis/web)
3. Electron 可复用 Web Worker 路径；需要 Node 或本地进程时单独适配。Electron `utilityProcess` 提供 Node 子进程，不代表它能直接执行 Python 模型。[Electron utilityProcess](https://www.electronjs.org/docs/latest/api/utility-process)
4. 若使用 Python 语义引擎，两端可调用同一自建服务；Electron 另有随应用分发 Python、模型并启动本地进程的路线，但会增加安装体积与运维工作。
5. 输出包含 HTML、CSS、图片资源及诊断信息。区分来源已有标签、规则推断、模型识别；无法确定图注关联时保留独立文字，并允许修正。

图注关联建议：优先利用已有结构；缺少结构时结合阅读栏、图像范围、图号、相邻文字与字号分析。单靠“最近的下方文字”无法覆盖双栏、跨页图注、子图及表格标题。

## 最小验收范围

实际选型应使用同一组真实 PDF，同时检查以下项目；不预设成功率：

| 输入 | 重点检查 |
| --- | --- |
| 中文单栏、不同字体和字号 | 文本完整、粗斜体与颜色、缺字体时的结果 |
| 双栏论文、图片与图注 | 阅读顺序、图注归属、是否误吞正文 |
| 子图、矢量图、透明图片 | 图片范围、子图组合、显示内容是否缺失 |
| 表格、公式、跨页内容 | 表格是否结构化、公式表示、跨页关联 |
| 扫描版、无标签 PDF | OCR 能力和不能识别时的明确结果 |
| 长文档与高分辨率图片 | 移动端峰值内存、取消、进度与对象释放 |

Capacitor 的 iOS、Android 真机和打包后的 Electron 分别验收。当前未提供样本，暂不能报告样式保真度、图注识别准确率或耗时。
