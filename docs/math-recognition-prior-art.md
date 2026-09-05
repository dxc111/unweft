# PDF 数学公式：识别型应用的做法

调研日期：2026-09-05。范围为 Mathpix、MinerU、Docling、Marker、Nougat、pix2tex 的官方文档、作者文章、论文和源码；没有上传本地 PDF，也没有运行这些模型做准确率对比。分支源码和在线文档会变化，以下是本次查阅时的行为。

## 共同设计

公式处理需要分开回答三个问题：区域在哪里、区域表示什么、怎样排版。MinerU 的公式片段、Docling 的公式增强处理、pix2tex 的图像输入均把公式作为专门对象处理；它们没有把普通文本逐行合并视为数学结构恢复。[MinerU 输出格式](https://github.com/opendatalab/MinerU/blob/master/docs/en/reference/output_files.md)、[Docling 内容增强](https://docling-project.github.io/docling/usage/enrichments/)、[pix2tex 作者说明](https://github.com/lukas-blecher/LaTeX-OCR)

对本项目的推论：公式必须在正文合段、统一字号之前被识别并隔离。正确输出一个 `<sup>` 只能说明某个字形位置得到保留，不能证明分式、根号范围、矩阵或分段条件已恢复。

## 应用对比

| 方案 | 检测和识别 | 输出与阅读方式 | 对纯 Rust 浏览器 WASM 的边界 |
|---|---|---|---|
| Mathpix / Snip | OCR API 接收 PDF 或图像，输出带 LaTeX 的 Mathpix Markdown | 区分行内与独立公式；Snip 可在原 PDF 中按行、选区复制 LaTeX | 已核实的是远程 API 产品；不能当成当前离线 WASM 的本地依赖 |
| MinerU | 流水线分别处理版面、公式识别和文本 OCR；另有 VLM/混合后端 | 行内公式属于片段，独立公式属于块；结构化输出保留 LaTeX 和公式图像来源 | 官方部署包括 Python、模型和本地服务；可以借鉴数据模型，不能直接塞进现有 WASM |
| Docling | 默认关闭的公式 enrichment 对公式对象运行专用模型 | 提取 LaTeX，HTML 导出转换为 MathML | CodeFormulaV2 模型卡标示约 0.3B 参数；不是无模型的 PDF 字符重排 |
| Marker | 版面分析加原生文本提取；公式和行内数学交给 VLM | 独立公式与 TextInlineMath 有独立类型，支持 Markdown/HTML/JSON | 当前官方运行方式使用 Python/PyTorch，并经本地推理服务调用模型 |
| Nougat | 整页图像直接生成文档标记，不依赖嵌入文本 | MMD 中保留数学标记，整页生成同时决定正文和数学边界 | Python/PyTorch 路线；原版偏英文论文，不适合直接承担当前中文资料的通用恢复 |
| pix2tex / LaTeX-OCR | 输入已裁出的单个公式图像，模型生成 LaTeX | GUI 用 MathJax 预览，允许重试并复制结果 | Python/PyTorch 路线；还需要本项目自己解决整页检测、边界和段落锚点 |

表中依据分别见下述官方来源；WASM 适配结论是根据这些运行方式作出的工程判断，不是“模型绝不可能移植”的判断。

## Mathpix：把行内和独立公式当作不同内容

官方 OCR 接口分别设置 `math_inline_delimiters` 与 `math_display_delimiters`，默认是 `\(...\)` 和 `\[...\]`。这保留了公式与段落之间的关系；后续格式转换独立于识别。[图像 OCR API](https://docs.mathpix.com/reference/post-v3-text)

2022 年作者博客展示 Snip 的另一层体验：在原 PDF 上选择一行或区域，复制对应文字或 LaTeX，而不必先把整页重排。2018 年产品博客已经明确区分行内公式和块级公式；旧博客适合说明设计思路，参数应以当前文档为准。[原 PDF 选区复制](https://website.mathpix.com/blog/select-text-from-pdfs)、[混合文字与数学的设计说明](https://website.mathpix.com/blog/mathpix-text-ocr)

PDF API 的行数据有区域、父子关系和置信度，方便回到原位置检查。置信度是模型估计，不能替代公式正确性验收；本次未发现并核实“低置信度公式必定自动显示原图”的产品契约。[PDF OCR 和行数据](https://docs.mathpix.com/reference/post-v3-pdf)

## MinerU：公式对象和原图同时保留

pipeline 的源码将公式识别与文本 OCR 分开，并提供公式区域遮罩，避免普通文字 OCR 在同一区域重复处理公式。公式识别器由独立入口初始化。[处理管线](https://github.com/opendatalab/MinerU/blob/master/mineru/backend/pipeline/batch_analyze.py)、[模型初始化](https://github.com/opendatalab/MinerU/blob/master/mineru/backend/pipeline/model_init.py)

`INLINE_EQUATION` 参与段落片段的拼接，`INTERLINE_EQUATION` 独立输出；后者的 V2 内容包含 `math_content`、`math_type: latex` 和 `image_source`。这能同时保存可重新排版的表达式和核对用的视觉来源。[公式输出源码](https://github.com/opendatalab/MinerU/blob/master/mineru/backend/pipeline/pipeline_middle_json_mkcontent.py)

这里证实的是“保留双重表示”，不是所有前端都自动实现错误识别后的图像回退。对本项目可借鉴的是：保留页码、区域、公式内部原始证据，显示方案改变时仍能查看原式。官方部署支持本地离线，但带有模型运行环境。[官方部署说明](https://github.com/opendatalab/MinerU)

## Docling：识别是可选增强，HTML 渲染是后续步骤

官方 enrichment 文档说明：额外模型会增加时间，公式增强默认关闭；开启后提取 LaTeX，并在 HTML 导出时使用 MathML。CodeFormulaV2 接收公式或代码区域图像，模型卡给出 120 DPI 输入与约 0.3B 参数规模。[公式增强](https://docling-project.github.io/docling/usage/enrichments/)、[模型卡](https://huggingface.co/docling-project/CodeFormulaV2)

官网描述支持行内与独立公式；但本次所核实的标准 enrichment 接口针对已标为 FORMULA 的对象，不能据此推断任意 PDF 的行内边界都能正确识别。[官网数学能力描述](https://docling.ai/)、[pipeline 参数](https://docling-project.github.io/docling/reference/pipeline_options/)

## Marker：文字层可用不代表公式可用

当前 README 明确：公式和行内数学由 VLM 识别；balanced 模式自动转换行内公式，fast 模式需开启 `force_ocr` 或 `ocr_inline_math`。禁用 OCR 会禁用公式模型路径。它对普通文本提取和数学恢复采用不同策略。[官方实现和模式说明](https://github.com/datalab-to/marker/blob/master/README.md#usage)

README 还区分 `Equation` 与 `TextInlineMath` 类型。不能仅凭 HTML 包含 `<math>` 标签就认定得到完整的浏览器 MathML；还需检查标签内部是不是结构化数学节点，以及宿主如何渲染。[输出格式](https://github.com/datalab-to/marker/blob/master/README.md#output-formats)、[HTML renderer 源码](https://github.com/datalab-to/marker/blob/master/marker/renderers/html.py)

## Nougat 与 pix2tex：两个不同粒度的神经识别方案

Nougat 是整页图像到标记的模型。原论文讨论了行内公式与数字、标点之间的边界歧义，且实验中检测框质量会影响“裁图后送公式 OCR”的准确性；因此检测和识别应分别验收。[Nougat 论文，5.2–5.3 节](https://arxiv.org/html/2308.13418v1)

原版 FAQ 明确不支持中文等非拉丁文字；论文还记录生成重复和跨页一致性限制。它说明整页模型能够恢复语义结构，也说明这种路线不能无条件替换已有的中文正文提取。[官方 FAQ](https://github.com/facebookresearch/nougat#faq)、[原论文，5.4–5.5 节](https://arxiv.org/html/2308.13418v1)

pix2tex 针对单个公式截图，用编码器/解码器产生 LaTeX，GUI 再用 MathJax 显示。作者明确建议仔细核对结果，图像分辨率改变可能改变预测。它没有替本项目解决双栏正文中的区域定位和阅读顺序。[作者 README](https://github.com/lukas-blecher/LaTeX-OCR)

## 对本项目的决策建议

以下为基于上述资料的设计建议，尚未实现，也不代表这些应用统一采取完全相同策略。

1. 首先独立建模行内公式和独立公式，保存原始页码、边界与正文锚点。检测失败、误吞正文、式号丢失、跨栏串接，应单独记录。
2. 暂无可信 LaTeX/MathML 时，保留局部原式视觉表示；不要从已打乱的字符串猜分式和上下标关系。完整边界应包含根号横线、大括号、多行条件、上下限和式号。
3. 公式视觉回退需适应小屏：行内公式随相邻文字基线，独立长公式在自身区域滚动或放大。缩放整体公式；正文统一字号不能压平公式内部比例。
4. 如以后引入数学 OCR，把它作为独立的可选识别能力，输出与原图并存。Rust 重写调度代码不能消除模型权重、算子、浏览器内存和设备耗时的验证成本。
5. 对比验收至少覆盖数字 PDF、中文混排、双栏、扫描/隐藏 OCR 层、分段式、分式、矩阵、大运算符上下限、表内公式和跨行行内公式。检查内容、结构、图像与周围正文四项，不能只统计生成了多少公式节点。

不引用第三方排行榜作为本项目准确率结论；本次调研没有测量各应用在 下载目录样本上的表现，也没有确认所有方案都能提供自动原图回退。
