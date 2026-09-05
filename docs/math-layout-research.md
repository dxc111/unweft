# PDF 公式显示与小屏阅读调研

日期：2026-09-05。结论来自官方文档、作者文章、源码，以及本地多个 PDF 的既有转换证据。本文是修复前的调研和方案修订；生产转换器尚未加入下述数学对象。识别型应用的细节见 [配套调研](math-recognition-prior-art.md)。

后续公式保护实现及多 PDF 验收见 [实现记录](math-layout.md)；本文保留修复前的调查状态。

## 结论

当前应增加“公式区域保护”，并把“公式语义识别”作为另一个能力阶段。正文可以重排；数学内部的分子分母、根号范围、上下限、矩阵行列和分段条件必须保持关系。只增大行合并阈值、统一字号或接入一个公式渲染器，都不能恢复已经丢失的二维关系。

这是基于当前纯 Rust + 浏览器 WASM、离线输入及小屏阅读要求的工程选择，不是声称所有应用都使用相同算法，也不是声称 Rust 不能运行识别模型。

## 其他应用和作者如何处理

| 应用/项目 | 已核实的处理方式 | 可以借鉴的部分与边界 |
|---|---|---|
| Mathpix / Snip | OCR 得到 LaTeX；区分行内和独立公式；HTML 使用 MathJax；原 PDF 还支持按选区复制识别结果 | 将识别结果、原文定位和阅读排版分开。API 产品不能直接作为当前离线 WASM 依赖。[产品说明](https://mathpix.com/pdf-to-html)、[作者博客](https://website.mathpix.com/blog/select-text-from-pdfs) |
| MinerU | 行内公式是段落内的片段，独立公式是块；独立公式输出可同时保留 LaTeX 和图像来源 | 借鉴原式与结构化表示并存，不能把源码中的双重表示说成已经验证的 UI 自动回退。[源码](https://github.com/opendatalab/MinerU/blob/master/mineru/backend/pipeline/pipeline_middle_json_mkcontent.py) |
| Docling | 可选公式增强分析已标识的公式，提取 LaTeX；HTML 再转 MathML | 识别和导出是不同步骤，模型增加时间。仅有普通文字层不等于有数学结构。[官方文档](https://docling-project.github.io/docling/usage/enrichments/) |
| pdf2htmlEX | 用 CSS 精确定位文字并嵌入字体，非文字内容用栅格或矢量图，侧重保留原版外观 | 借鉴局部坐标保真；整页固定坐标输出不能直接满足正文随窄屏换行。[作者 2013 年技术文章](https://pdf2htmlex.github.io/pdf2htmlEX/doc/tb108wang.html) |
| K2pdfopt | 作者明确记录文本重排会拆散公式；建议用区域框保护公式等内容。native 模式保留 PDF 内容及缩放裁剪，但不能同时做文字换行 | 公式可以作为整体参与文档重排，内部不拆。这里借鉴保护思想，不采用修改原 PDF 加框的工作流。[作者说明](https://willus.com/k2pdfopt/help/boxes.shtml)、[模式约束](https://willus.com/k2pdfopt/help/options.shtml) |
| arXiv / LaTeXML | 从作者的 TeX/LaTeX 源码生成 HTML、MathML 等；强调移动阅读和无障碍 | 有源公式时优先保留源结构；不能把这类转换效果当作任意 PDF 逆向恢复的效果。[arXiv](https://info.arxiv.org/about/accessible_HTML.html)、[NIST LaTeXML](https://math.nist.gov/~BMiller/LaTeXML/) |

Marker、Nougat、pix2tex 的模型流程和限制另见配套调研。Nougat 原论文还指出行内数学边界有歧义，公式区域框的质量会影响后续公式 OCR；需要分别评估“找到公式”和“识别正确”。[原论文 5.2–5.3 节](https://arxiv.org/html/2308.13418v1)

Adobe 的 Liquid Mode 官方文档和作者博客提供了正文、标题、图片重排，以及字号和间距设置的交互参考；本次找到的资料没有披露足以复用的复杂公式识别算法，因此不推断它如何恢复分式或矩阵。[官方用法](https://helpx.adobe.com/ca/acrobat/mobile/view-manage-files/liquid-mode.html)、[Adobe 博客](https://blog.adobe.com/en/publish/2020/12/10/adobe-delivers-enhanced-pdf-reading-experience-for-accessibility)

## MathJax、KaTeX、MathML 的位置

- MathJax 接收 LaTeX、MathML 或 AsciiMath；它是显示引擎，不是 PDF 公式检测/OCR。v4 支持独立公式滚动、缩放或数学断行；行内可在合法位置断行。独立公式在初次排版后不会仅因窗口变宽自动重算断行，需要重新排版。[引擎说明](https://docs.mathjax.org/en/latest/index.html)、[断行文档](https://docs.mathjax.org/en/stable/output/linebreaks.html)
- KaTeX 默认可输出视觉 HTML 加无障碍 MathML；行内允许部分运算符处换行，display 模式默认不自动断行。因此不能笼统承诺“加 KaTeX 就自动适配长公式”。[官方选项](https://katex.org/docs/options)
- 浏览器原生 MathML Core 为分式、上下标、根号和矩阵提供排版节点，适合 Rust 输出 HTML 的路线。它同样要求先得到正确结构；规范支持并不等于已完成 iOS、Android WebView 和 Electron 实测。[W3C 规范](https://w3c.github.io/mathml-core/)、[浏览器支持概览](https://developer.mozilla.org/en-US/docs/Web/MathML)
- Rust 的 `pulldown-latex` 0.8.0 是 LaTeX → MathML 候选，不能从 PDF 自动识别 LaTeX。作者仍提示需要更多生产测试；需单独验证命令覆盖、字体、CSS 和 WASM 构建，不能直接视为已选定依赖。[版本文档](https://docs.rs/pulldown-latex/0.8.0/pulldown_latex/)、[作者说明](https://github.com/carloskiki/pulldown-latex)

## 多 PDF 的实际证据

本轮读取 `output/reading-format/native/*.html.json` 中的既有结果，筛选不同数学结构；没有重新声称全量转换验收。以下页码为 PDF 物理页，从 1 开始。

| 下载目录样本 | 原式 | 当前输出事实 | 要解决的层次 |
|---|---|---|---|
| 10：GPU / 5G LDPC，第 4 页式 (15) | 带大括号的两分支公式 | 公式与式号成为 7 个段落；同页行内连乘相关内容成为 9 个独立块，其中两个 `∏` 被认成标题 | 公式边界、二维结构、标题误判、行内段落锚点 |
| 13：“卡努”风浪分析，第 4 页式 (1) | 波陡的嵌套分式 | 分子、分母、指数、式号共 7 个段落；文本不能表达原来的两级分数线 | 路径与字符共同归属、分式整体保留 |
| 16：GNNSched，第 3 页式 (1) | 带求和上下限及根号的 GCN 表达式 | 文本是一段线性串，根号另外成为一张 figure，合计 2 个独立块 | 图形笔画不能与公式主体分离 |

可复查的脚本与结果：`output/math-research/inspect-baseline.py`、`output/math-research/baseline.json`。该脚本只读固定区域并记录当前块、文件哈希和原 PDF 哈希一致性；它不是公式正确性的通过门禁。三个原 PDF 的哈希均与初始清单一致。

同时检查到样本 07、24、25 的代码中含有大量 `=`、括号等；单凭数学符号密度会误判代码。科学论文的图表、参考文献编号和普通单位也必须作为负例。样本 05 的流程图不能仅因含有数字和变量就变成公式。

本轮重新渲染了 10、13、16 的对应原 PDF 页。10 的 Poppler 参考缺少未嵌入中文字体，不能把缺字参考当作标准答案；另用系统 Quartz 渲染对照。该差异也说明“裁出原式”仍需核对渲染器的字体和笔画覆盖。

## 当前代码缺口

1. `semantic.rs` 的 `Block` 没有数学类型。`page()` 在形成普通行后检测表格、图片，再判定正文或标题；较大的运算符可能落入标题规则。
2. `lines.rs` 的行聚合和 `script` 判断面向线性文字；竖线又可能参与行切分。绝对值线、大括号和多行条件需要一起归属数学区域。
3. `figures.rs` 对连通图形按宽高筛选；根号可能成为图片，单独的细分数线可能被过滤。数学候选必须在这些笔画丢失或独立分类之前获得完整原始证据。
4. `conversion.rs` 将块的行统一交给 `normalize::lines`；`html.rs` 没有公式输出分支。二维公式因此被排成普通段落或图片。
5. `reading.rs:64` 的正文字号归一化会覆盖段落内所有普通文字片段。即使先修复公式分组，也必须隔离公式内部比例，避免转换后格式化再次破坏排版。
6. `format_html()` 只替换 CSS，旧 HTML 未保存完整公式几何关系。此类结构修复需要重新转换原 PDF，不能只调整旧结果的样式。

## 修订后的实现顺序

每一步拆为可独立审查的改动，不把公式识别、普通段落规则和依赖升级混在一起。

1. **建立数学内容模型和标注样本。** 分行内、独立公式；保存页码、区域、正文锚点、内部字形/路径来源与式号。式号属于公式的外部标识，不能被误拼成乘数；实际显示可以作为整体或单独对齐。
2. **先保留完整视觉结构。** 对明确的数学区域输出整体表示。现有 Rust 渲染器可作为局部栅格输出候选；SVG 需要完整字形和路径支持后才能承诺。避免把整段正文裁成图片，避免同一批符号在正文重复输出。区域不确定时保留可核对来源和诊断，不能静默吞掉正文。
3. **隔离小屏样式。** 行内公式按基线嵌入并随文字整体缩放；独立公式保持完整，可在自身区域横向滚动和放大。正文统一字号、图注和标题样式不修改公式内部大小比例。栅格原式不能按普通文字规则任意断行；有数学结构后才考虑合法断行。
4. **可选语义输出。** 有可信源 LaTeX/MathML 或经过验证的识别结果，再输出可编辑、可搜索的数学结构，同时保留原式参照。识别模型的置信度、LaTeX 能成功渲染或视觉近似，都不能单独证明数学正确。规则分组本身不应伪造一个可信 LaTeX 结果。
5. **独立预算与验收。** 现有 500 张图、24 MiB PNG、48 MiB HTML 预算会受公式图片数量影响；应先记录增量、分辨率和峰值内存，再决定资源策略，不通过直接扩大上限掩盖问题。

## 验收矩阵

| 维度 | 必须覆盖 |
|---|---|
| 数学类型 | 行内变量、上下标、分式/嵌套分式、根号、绝对值、求和/积分/连乘上下限、矩阵、分段式、对齐多行、表内公式 |
| 文档结构 | 中文混排、双栏、跨行行内公式、相邻式号、前后正文；扫描件/隐藏 OCR 层单独记录识别能力边界 |
| 负例 | 代码、列表编号、年份、参考文献、表格线、图中标注、普通单位；不能误吞为公式 |
| 内容 | 不漏字/笔画，不重复，不串栏，不改运算符、上下限或下标归属；视觉保留与 LaTeX 正确性分别验收 |
| 阅读 | 320/390px，调字号、调行距、保存后重开；公式自身滚动，页面不横溢，式号不被遮挡 |
| 工程 | 纯 Rust native/WASM 对照、离线资源、长文档内存/体积、取消和恢复；实际 WebView/Electron 另列证据 |

本轮完成的是外部方案核对、多个本地失败类型定位和实现路线修订；尚未运行上述第三方应用对 下载目录样本进行横向准确率测试，数学显示问题也尚未修复。
