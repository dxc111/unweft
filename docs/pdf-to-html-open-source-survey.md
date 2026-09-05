# PDF → HTML 开源方案广泛调查

2026-09-05 决策更新：采用[纯 Rust 实现方案](pure-rust-plan.md)。下文为 2026-09-04 的调查快照，保留候选能力与缺口；原验证排序和非 Rust 路线不再作为当前实施主线。

核查日期：2026-09-04。当前目标是 Capacitor 与 Electron 共用转换能力；接受现成 JS/WASM，也接受自行编译或移植。`figtion` 按图片说明 `figcaption` 理解。

优先级：**文字完整、图片完整、阅读顺序与段落连续性 → 加粗、斜体、颜色、字号 → 原字体与原页面位置**。因此主线是可重排的语义 HTML。

证据范围：项目官方文档、公开源码、构建配置及产物元数据。未安装依赖、编译 WASM、转换样本或进行 Capacitor/Electron 运行验收；以下排序是工程判断，不是实测质量排名。

## 历史验证排序（已由纯 Rust 方案取代）

1. **BoxPDF**：已有纯 TypeScript 的语义 HTML、页内合段、图片和图注关联，最接近可直接修改的转换实现；但项目早期，跨页合段、中文和复杂 PDF 兼容性必须验证。
2. **pdf_oxide**：值得作为 Rust/WASM 对照。页内段落和双栏顺序有实现；需要补 WASM 图片选项、图片在正文中的顺序、跨页合段。
3. **MuPDF structured text / XHTML，或 PDFium + 共享结构重建层**：接受自己开发时的重要路线。解析与语义算法分层，保留文字位置和样式供合段、图注判断使用。MuPDF 的 AGPL/商业许可与 PDFium 的许可条件不同。
4. **Docling**：作为结构恢复的对照引擎；若允许服务或 Electron 本地 Python，可直接接入。纯客户端可研究 Granite WebGPU 或独立布局模型，但不是把整个 Python 管线直接编译一下就完成。

尚没有证据证明其中任一方案在真实样本上同时解决完整文字、图片、跨页连续段落和全部基本样式。下面列出可用能力与具体缺口。

## 一、直接 HTML 或浏览器基础候选

| 项目 / 一手来源 | 实际能力 | 接入与主要缺口 |
| --- | --- | --- |
| [BoxPDF：reader + html-writer](https://github.com/earonesty/streaming-pdf-reader) | 视觉/语义 HTML；段落、标题、表格、栅格图、SVG 图形；图注关联 | MIT，纯 TS，浏览器字节/Blob 入口；早期 0.2.0。语义模式默认排除图片，要显式开启；跨页正文合段需补 |
| [pdf_oxide / pdf-oxide-wasm](https://github.com/yfedoseev/pdf_oxide) | 真实 HTML；页内合段、双栏排序、结构标签、粗斜体；Rust 可嵌图 | MIT OR Apache-2.0；已有 web/bundler/nodejs WASM。当前 WASM HTML 未开放图片开关；图片集中于每页正文后，跨页段落独立 |
| [MuPDF.js](https://github.com/ArtifexSoftware/mupdf.js) | structured text、带定位 HTML；原生另有可重排 XHTML 输出 | 官方 WASM；AGPL/商业许可。XHTML 与 `asHTML()` 不同；图注与跨页合段需补，基本样式可从结构文字提取 |
| [VenMail/pdf2html-client](https://github.com/VenMail/pdf2html-client) | PDFium/PDF.js 组合，semantic/flow/smart/absolute HTML、文字样式与图片 | package 声明 MIT，浏览器目标；依赖与安装脚本较多，未见 figure/figcaption 关联。不能仅凭 npm 包认定接入轻量 |
| [Aspose.PDF FOSS for TypeScript](https://github.com/aspose-pdf-foss/Aspose.PDF-FOSS-for-TypeScript) | 真正 PDF→HTML，semantic/fixed 模式，文本、图像、表格及部分行内样式 | 新 MIT 项目；当前 Node 22、含 fs/zlib/crypto 依赖，浏览器需适配。图像输出不等于图注关联；不要混同其商业产品 |
| [Poppler pdftohtml-wasm](https://github.com/shikharmishra1/pdftohtml-wasm) | 真正 `pdftohtml`，定位 HTML、PNG/JPEG、资源或内嵌图片 | GPL-2.0-or-later；有 WASM、Worker、构建脚本。关闭 JPEG2000，可能缺图；跨页合段和图注不是现成能力 |
| [pdf2htmlEX](https://github.com/pdf2htmlEX/pdf2htmlEX) + [WASM 构建配方](https://github.com/Edge-Tools/pdf2htmlex-wasm) | 字体、坐标和页面外观保留；已有实际 Emscripten 配方 | 主项目 GPLv3+，该配方声明 AGPL3-only；多原生依赖。当前需求下用于视觉对照，语义合段仍需重建 |
| [PDF.js](https://github.com/mozilla/pdf.js) | 文字、坐标、页面渲染、已有结构树 | Apache-2.0，浏览器 JS；不是完整 HTML 转换器。`getTextContent()` 不提供完整 CSS，图像、阅读顺序、段落与样式要整合 |
| [PDFium / EmbedPDF](https://github.com/embedpdf/embed-pdf-viewer) / [hyzyla/pdfium](https://github.com/hyzyla/pdfium) | 字符、页面对象、结构树、渲染的基础能力 | 已有 WASM；HTML 重建另写。不同 wrapper 暴露的 API 不同，不能把 core 全部能力当成 JS 已有 API |

## 二、没有现成完整 WASM，也值得考虑的原生路线

| 项目 / 一手来源 | 实际能力 | 自行移植判断 |
| --- | --- | --- |
| [Pdf2Dom](https://github.com/radkovo/Pdf2Dom) / [lite](https://github.com/radkovo/Pdf2Dom-lite) | Java/PDFBox → HTML DOM、CSS、图像；lite 删减字体解码依赖 | LGPL3。Electron 可用 JVM helper；浏览器要处理 JVM、图像/字体依赖，未核到完成的 Pdf2Dom WASM 配方；固定布局仍需合段 |
| [PdfToSvg.NET](https://github.com/dmester/pdftosvg.net) | MIT，PDF→SVG，文字、图片、WOFF | [ducflair 配方](https://github.com/ducflair/pdftosvg) 有 .NET9 browser-wasm 工程，未验收构建。SVG 嵌 HTML 不提供连续正文，优先级较低 |
| [PdfPig](https://github.com/UglyToad/PdfPig) | Apache-2.0；字符/图像提取、词组装、页面分区与阅读顺序算法 | .NET 自建语义 HTML 的候选；不是完整转换器。值得借鉴 Docstrum/阅读顺序算法，浏览器部署需另验证 |
| [pdfalto](https://github.com/kermitt2/pdfalto) | C++ / Xpdf → ALTO XML，坐标、样式、图片和矢量信息 | 可自行 Emscripten 移植；还需 ALTO→文档结构→HTML，未核到现成完整浏览器管线。适合结构提取基础 |
| [pdfminer.six HTMLConverter](https://github.com/pdfminer/pdfminer.six/blob/master/pdfminer/converter.py) | MIT，定位文字和部分字体样式；配 ImageWriter 可输出图片 | 可研究 Pyodide；cryptography/Pillow 等需匹配 runtime。LTFigure 不等于图注关系，正文合段另做 |
| [PyMuPDF + Pyodide](https://pymupdf.readthedocs.io/en/latest/pyodide.html) | 官方实验性 WASM wheel/build；HTML、XHTML、结构提取沿用 MuPDF 能力 | 已有 Python 处理代码时有价值；从零 JS 产品不必额外带 Python runtime。许可仍需按 PyMuPDF/MuPDF 核对 |

“能自行编译”只解决运行环境；原始库如果只输出坐标、SVG 或按页文字，编成 WASM 后仍要补阅读顺序、段落连续性和图文关联。

## 三、文档结构、OCR 与图注专用路线

| 项目 / 一手来源 | 与当前需求相关的能力 | 运行环境与边界 |
| --- | --- | --- |
| [Docling](https://github.com/docling-project/docling) | 结构化文档、HTML；图片输出器真实生成 figure/figcaption | MIT 代码、模型另核；Python。服务或 Electron 本地进程可研究，不能直接等同 WebView 库 |
| [IBM Granite Docling 258M WebGPU](https://huggingface.co/spaces/ibm-granite/granite-docling-258M-WebGPU/tree/main) | 图片→DocTags→HTML，包含 figure/figcaption | 官方 Apache-2.0 示例；输入是图片，生成的 img src 为空。需补 PDF 页图、裁剪资源、多页组装；字体/颜色等原始属性另提取 |
| [conceptadev/docling-sdk](https://github.com/conceptadev/docling-sdk) | BSD3 TS SDK，API/CLI/Web，浏览器模型 OCR | Web 快速示例是 processImage；未验证完整多页 PDF、真实图片资源与 HTML 关系，暂列集成候选 |
| [PP-StructureV3](https://github.com/PaddlePaddle/PaddleOCR/blob/main/docs/version3.x/pipeline_usage/PP-StructureV3.en.md) | 布局、OCR、表格等；JSON/Markdown/Word | Python 管线；save_to_html 指表格导出。ONNX Runtime 后端不等于完整 ORT Web，需要分别移植模型和前后处理 |
| [web-sdk-PP-DocLayoutV3](https://github.com/chenmohan123/web-sdk-PP-DocLayoutV3) / [ppu-doclayout](https://github.com/PT-Perkasa-Pilar-Utama/ppu-doclayout) | 浏览器布局检测，可提供图片/正文/图注等区域线索 | 第三方 WebGPU/WASM/ONNX 路线；输出检测框，非端到端 HTML。适合与原 PDF 文本提取组合 |
| [PDFFigures2](https://github.com/allenai/pdffigures2) | Apache-2.0；图像、图注、图与图注包围框、页码/编号 | Scala/PDFBox，论文场景；非整篇 HTML。可移植其图注算法，或作为桌面/服务补充 |
| [GROBID](https://github.com/grobidOrg/grobid) | Apache-2.0；论文 TEI、章节/段落/图注/引用及 PDF 坐标 | Java 与原生依赖；需 TEI→HTML 和图像裁剪。服务路线更直接，完整浏览器移植成本高 |
| [MinerU](https://opendatalab.github.io/MinerU/reference/output_files/) | Markdown/JSON、图片与 image_caption；可生成语义 HTML | Python/模型；HTML 适配另做。[当前许可有附加条件](https://github.com/opendatalab/MinerU/blob/master/LICENSE.md)，不能标成纯 Apache-2.0 |
| [Marker](https://github.com/datalab-to/marker) | HTML/JSON、结构块和图片/图注分组 | Python/推理依赖；代码与模型许可分别核对。输出标签、样式、跨页连续性仍需样本验证 |

## 四、Rust 与提取基础库补充

| 项目 / 一手来源 | 保留价值 | 不能直接承诺的能力 |
| --- | --- | --- |
| [iyulab/unpdf](https://github.com/iyulab/unpdf) | MIT，Rust/WASM，Markdown/JSON/text、多栏与页内段落处理 | 与 unjs/unpdf 不同；当前 WASM 不暴露图片字节，图片无定位且追加页尾，段落构造丢失行内样式，无跨页合段；适合 fork 的基础库 |
| [hayro / hayro-svg](https://github.com/LaurenzV/hayro) | MIT/Apache-2.0，PDF→PNG/SVG，真实 WASM demo | 实验性解析/渲染基础；不恢复连续正文和语义图注 |
| [lopdf](https://github.com/J-F-Liu/lopdf) | MIT，PDF 对象/文字基础，有 WASM/WASI CI | HTML、布局语义和图注层需自建 |
| [pdfsink-rs](https://github.com/clark-labs-inc/pdfsink-rs) | MIT，位置文字、表格、图像、结构树；字节入口 | 未核到完整浏览器 HTML 包；适合自建重建层 |
| [pdf-extract](https://docs.rs/pdf-extract/latest/pdf_extract/struct.HTMLOutput.html) | MIT；确有 HTMLOutput，不能标成只提纯文本 | [实现](https://docs.rs/pdf-extract/latest/src/pdf_extract/lib.rs.html#1891-1993) 是简单定位文字，含调试式红色字符输出，无图片回调；不宜当成成品 |
| [pdf-rs 系列](https://github.com/pdf-rs) | PDF 读写、文字、渲染与 view-wasm 示例 | 各组件不是完整语义 HTML 管线 |
| [pdfium-render](https://github.com/ajrcarey/pdfium-render) | Rust 包装 PDFium C API；文字、图片、对象提取，支持原生与浏览器 WASM | 不是纯 Rust 解析器或 HTML 转换器；不包含 PDFium。浏览器方案需要额外的 PDFium WASM 模块，段落/图注层自行实现 |
| [mupdf-rs](https://github.com/messense/mupdf-rs) | Rust 安全封装 MuPDF，结构文字、带坐标词、图片和矢量图提取 | AGPL-3.0；原生构建需要 MuPDF/C/C++ 工具链。没有在本轮验证这套 Rust 绑定的浏览器构建，不能与官方 MuPDF.js 混同 |
| [printpdf](https://github.com/fschutt/printpdf) | MIT；可实验性读取 PDF→SVG，有 WASM 示例 | HTML 功能主要是 HTML→PDF，不能按关键词当作成熟反向转换器 |
| [unjs/unpdf](https://github.com/unjs/unpdf) / [modesty/pdf2json](https://github.com/modesty/pdf2json) | PDF.js 提取包装，可供文字/图像/JSON 管线使用 | 不自动变成段落、图注完整的 HTML 转换器；与同名 Rust/C++ 项目分别判断 |

另外核查了 [node-poppler](https://github.com/Fdawgs/node-poppler)、[shebinleo/pdf2html](https://github.com/shebinleo/pdf2html)、[bitextor/pdf-extract](https://github.com/bitextor/pdf-extract)：分别包装原生 Poppler、Java Tika/PDFBox 或面向语料文字处理，不因为存在 npm/HTML 接口就成为浏览器完整方案。

排除项：[pdf-lib](https://github.com/Hopding/pdf-lib) 不提供普通页面正文提取；iText pdfHTML、Typst、dompdf 等主要方向相反。[gigapdf-lib](https://github.com/QrCommunication/gigapdf-lib/blob/main/LICENSE) 是非商业许可，[Dolphin 当前 master](https://github.com/bytedance/Dolphin/blob/master/LICENSE) 是 Qwen Research License；[Parsade](https://parsade.com/) 未确认应用本身的源码许可，均不作为默认开源客户端依赖。

## 五、影响选型的源码细节

### BoxPDF：功能接近需求，但要补跨页与中文细节

- `profile: "semantic"` 默认 `imageOptions: "excluded"`。需要显式指定 `"embedded"`，或 `"references"` 配资源回调；后者涵盖栅格图与 SVG。[配置文档](https://github.com/earonesty/streaming-pdf-reader/blob/d2fd653763a52f40cda852dc033ff8d506db892a/packages/html-writer/README.md)
- 图注算法结合位置、间距、字体差异及重复对齐，生成 figure/figcaption；属于启发式匹配，不是正确率保证。[关联算法](https://github.com/earonesty/streaming-pdf-reader/blob/d2fd653763a52f40cda852dc033ff8d506db892a/packages/html-writer/src/semantic-caption.ts)、[图文输出](https://github.com/earonesty/streaming-pdf-reader/blob/d2fd653763a52f40cda852dc033ff8d506db892a/packages/html-writer/src/semantic-media.ts)
- 页内按坐标和行距合段，并处理断行连字符；普通两行间补空格，中文需验证。文档层虽会去重复页眉页脚、合跨页表格，当前输出代码未合跨页正文，不能用“document-level”概括为已支持跨页连续段落。[页内算法](https://github.com/earonesty/streaming-pdf-reader/blob/d2fd653763a52f40cda852dc033ff8d506db892a/src/structure/semantic.ts)、[文档输出](https://github.com/earonesty/streaming-pdf-reader/blob/d2fd653763a52f40cda852dc033ff8d506db892a/packages/html-writer/src/semantic-document.ts)
- 语义输出有 strong/em 和非默认颜色；粗斜体依赖字体名推断，这条路径没有逐片段保留原字号。字体文件不是首要输出项，但字体元数据仍有助于识别样式和标题。[行内输出](https://github.com/earonesty/streaming-pdf-reader/blob/d2fd653763a52f40cda852dc033ff8d506db892a/packages/html-writer/src/semantic-inline.ts)

### pdf_oxide：自己编 WASM 有意义，单加开关还不够

- 当前 `toHtml`/`toHtmlAll` 未设置 `include_images`，其默认值为 false。可扩展 WASM 绑定，而不用重写解析器。[绑定](https://github.com/yfedoseev/pdf_oxide/blob/3be1951b171edb9d69a10f42ef72ee73f52e51bf/src/wasm.rs#L695-L742)、[默认配置](https://github.com/yfedoseev/pdf_oxide/blob/3be1951b171edb9d69a10f42ef72ee73f52e51bf/src/converters/mod.rs#L369-L395)
- Rust 嵌图路径把图放在各页正文末尾；`to_html_all` 逐页组装，段落按页关闭。因此仍需按阅读流插图、图注关联与跨页合段。[文档转换源码](https://github.com/yfedoseev/pdf_oxide/blob/main/src/document.rs)
- 语义模式应使用 `preserveLayout=false`；页内合段、断词处理和双栏排序已有算法。合段依赖纵向距离，不能由“双栏排序”推定左栏末段与右栏首段正确接续。定位模式的颜色/字号能力也不能直接算成语义模式全部保留。[HTML 两种路径](https://github.com/yfedoseev/pdf_oxide/blob/3be1951b171edb9d69a10f42ef72ee73f52e51bf/src/pipeline/converters/html.rs)

### iyulab/unpdf：不能只添加 HTML 序列化

- WASM 有 `withResources(true)`，但没有获取图片字节的接口；JSON 又跳过 `Resource.data`。补充资源 ID/MIME/bytes 接口可解决 JS 取图问题，图片位置仍需另外处理。[WASM 选项](https://github.com/iyulab/unpdf/blob/main/unpdf-wasm/src/options.rs)、[文档绑定](https://github.com/iyulab/unpdf/blob/main/unpdf-wasm/src/document.rs)、[资源模型](https://github.com/iyulab/unpdf/blob/main/src/model/resource.rs)
- 解析器明确将未定位的图片追加各页末尾；正文由 `block.text()` 转 `Paragraph::with_text()`，生成默认样式，未传递原有 TextSpan 的粗斜体/字号。颜色也需要扩充解析路径，不能因最终模型预留样式字段就认定提取已保留。[解析器](https://github.com/iyulab/unpdf/blob/main/src/parser/pdf_parser.rs)、[段落模型](https://github.com/iyulab/unpdf/blob/main/src/model/paragraph.rs)、[TextSpan](https://github.com/iyulab/unpdf/blob/main/src/parser/layout.rs)
- 页内有合段和文本清理；文档与 Markdown 按页输出，没有跨页段落合并阶段。接 HTML 序列化相对简单，但图文关系、样式贯穿与跨页接续是实质开发量。[Markdown 输出](https://github.com/iyulab/unpdf/blob/main/src/render/markdown.rs)、[清理器](https://github.com/iyulab/unpdf/blob/main/src/render/cleanup.rs)

### MuPDF、Docling 与底层选择

- MuPDF 的 [DocumentWriter 格式](https://mupdf.readthedocs.io/en/latest/reference/common/document-writer-options.html) 包含 xhtml。原生 XHTML 输出会合块内文字行、处理连字符、输出图片及 b/i/sup；按字号推断标题，但不完整保留颜色/原字号，仍按页输出，无图注关联。需要更多样式时用 structured text 重建。[XHTML 实现](https://github.com/ArtifexSoftware/mupdf/blob/master/source/fitz/stext-output.c)
- Docling 的 [HTMLPictureSerializer](https://github.com/docling-project/docling-core/blob/main/docling_core/transforms/serializer/html.py) 明确输出 figure/figcaption；[官方示例](https://docling-project.github.io/docling/_generated/examples/export_figures/) 可保存真实图片资源。Granite 浏览器示例的 [parser](https://huggingface.co/spaces/ibm-granite/granite-docling-258M-WebGPU/blob/main/parser.js) 则留下空 img src，两者完成度不能混写。
- EmbedPDF 当前主干 SDK [许可](https://github.com/embedpdf/embed-pdf-viewer/blob/main/LICENSING.md) 为 Apache-2.0，engine-runtime 是 3.0.0-next.11；旧 2.x `@embedpdf/pdfium` 的 MIT 说明不能代表整个新仓库。实际采用时固定版本、API 与 native/WASM 产物，附带 PDFium/第三方 notices。
- Aspose FOSS 当前只是新的 Node 路线，源码已验证 `ToHtml` 方向正确，但浏览器需拆分 Node I/O/压缩等；内置字体资源还有独立许可。VenMail 的 postinstall 会下载 OCR 资源，开始试验前应检查其配置。[Aspose 源码](https://github.com/aspose-pdf-foss/Aspose.PDF-FOSS-for-TypeScript/blob/76f83fcf6b843b387a19d7331e6b2e10fc889b36/src/html.ts)、[VenMail package](https://github.com/VenMail/pdf2html-client/blob/4b2dee35b762b9ba1fb883385264da10557153c1/package.json)

## 六、自行移植的投入在哪里

以下是基于依赖的相对判断，没有实测工期、体积或峰值内存。

| 路线 | 运行环境工作 | 满足本次内容需求的工作 |
| --- | --- | --- |
| BoxPDF / pdf_oxide | 复用 JS/WASM；后者扩展绑定与功能特性 | 修正文连续性、图片插入顺序、图注和基本样式，优先投入这里 |
| MuPDF / PDFium | 可复用已有 WASM；按需补导出接口 | 建立文档级中间模型，恢复段落、图片关系与样式 |
| Poppler pdftohtml | 已有 WASM；补编解码器、可复现构建 | 固定 HTML/XML 需再做语义重建，不能只删 absolute CSS |
| pdf2htmlEX | FontForge/Poppler/Cairo/GLib 等多依赖 | 主要收益是原版视觉；当前需求下收益相对低 |
| Pdf2Dom / PdfPig / PdfToSvg.NET | Java/.NET runtime、图像与字体桥接 | 部分算法可复用；完整移植未必比单独移植布局算法划算 |
| 模型路线 | WebGPU/ORT Web，模型资源、预后处理 | 图像裁剪、文字对齐、跨页结构组装，扫描件 OCR 单独接入 |

Poppler 配方初始内存 64 MiB，pdf2htmlEX 配方 256 MiB 且线程池为 4；这是构建参数，不是运行峰值。线程 WASM 依赖共享内存和隔离条件；不能直接推定目标 WebView 支持。可评估单线程、逐页处理和资源释放。[Poppler 构建](https://github.com/shikharmishra1/pdftohtml-wasm/blob/main/scripts/build.ps1)、[pdf2htmlEX 构建](https://github.com/Edge-Tools/pdf2htmlex-wasm/blob/main/build/Dockerfile)、[Emscripten 线程要求](https://emscripten.org/docs/porting/pthreads.html)

## 七、当时建议的共享转换结构与验收

建议流程：PDF 字节 → 原始文字/图片/坐标 → 栏和阅读顺序 → 段落/跨页连续性 → 图片与图注关系 → HTML + 图片资源。底层可替换，连续性逻辑由两端共享；原字体文件可后置，文字编码与字体度量仍需正确读取。

输出采用段落及行内片段，保留来源页码、范围和图片资源；一个段落允许引用多个页面。先完成合段，再序列化 HTML，避免对按页生成的 HTML 字符串做脆弱拼接。文字型 PDF 优先用原有文字，扫描页再走 OCR；布局模型可辅助区域识别。

| 验收维度 | 必须检查的实例与结果 |
| --- | --- |
| 文字完整 | 中文/英文/混排、连字、特殊编码；漏字、重复、顺序错误分别统计 |
| 图片完整 | 栅格、JPEG2000、遮罩/透明、矢量组合图；实际图形可见且归属正确，不以整页截图替代独立正文与插图 |
| 页内连续 | 多行同段、不相邻段不误合；中文不乱插空格，英文正常断词与真实连字符分别处理 |
| 跨栏/跨页 | 双栏一段接下一栏、同段跨页；去页眉页脚后不吞正文，不把新标题/新段误拼接 |
| 图文关系 | 正文顺序、图片位置、图注配对；多行图注、并排图、子图与跨页图注，不复制或误吞文字 |
| 基本样式 | 合段后 strong/em、颜色、相对字号仍对应正确文字范围；不要求原字体文件和像素位置一致 |
| 两端运行 | Capacitor iOS/Android 与打包 Electron 分别验证；长文档进度、取消、内存、Worker/WASM 资源路径 |

首轮原型建议控制在 BoxPDF、pdf_oxide、一个 MuPDF/PDFium 提取基线，再用 Docling 作结构对照。以同一组真实 PDF 比较文字、图片与连续性后再决定采用哪套解析器及需复用/改写哪些算法。
