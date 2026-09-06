# PDF 版面识别实现参考审查

核验日期：2026-09-05。范围：官方文档、维护者源码及已核验的实现边界；未安装这些库、未向服务上传 PDF、未做同一语料的横向准确率测试。下列分支链接会变化，结论对应本次读取的源码。本文提供外部算法参考，当前项目缺陷及依赖清单由本轮代码审查单独给出。

建议保留纯 Rust / WASM 的生产边界：借鉴阶段划分、几何特征和验收方法，先不叠加另一套 PDF 解析器。正文重排、图片视觉保留、结构识别、字体/图片解码分别评估；PDF 依赖数量少，并不自动代表解析能力或发布体积更好。

## 1. pdfminer.six：字符 → 行 → 文本框 → 层级

- 字符以相对字宽的横向距离和相对字高的纵向重叠组成行；词间空格、行合并分别由独立参数控制。文本框继续按包围盒间的空白面积层级聚合，而不是一次按 `(y, x)` 排序。[布局算法](https://pdfminersix.readthedocs.io/en/latest/topic/converting_pdf_to_text.html)
- 源码的 `group_objects`、`group_textlines`、`group_textboxes` 分开处理各阶段；文本框合并检查中间是否存在其他对象，`boxes_flow` 控制排序取向。[layout.py](https://github.com/pdfminer/pdfminer.six/blob/master/pdfminer/layout.py)
- **借鉴判断**：保留原始字形、人工插入的空格和语义合并边界；行级与段落级阈值独立，按局部字体统计归一化。
- **限制**：几何文本框不等同语义段落；该页算法是页面内布局，不提供可靠跨页续段保证。倾斜、混合书写方向和异常字体框需另行处理。

## 2. MuPDF / PyMuPDF：准确字形框、分区、段落切分分别处理

- MuPDF 提供 `accurate-bboxes`（从轮廓取得字形框）、`structured`、`segment`、`paragraph-break`、`dehyphenate` 等独立选项。[结构化文本选项](https://mupdf.readthedocs.io/en/1.28.2/reference/common/stext-options.html)
- `stext-boxer.c` 将内容占据的区域送入空白分区，递归拆分局部区域；已有结构节点时跳过页面几何分区。[分区源码](https://github.com/ArtifexSoftware/mupdf/blob/master/source/fitz/stext-boxer.c)
- `stext-para.c` 综合缩进、字体/下划线、行尺度变化、前行剩余宽度是否能容纳下一词来切段；源码明确部分规则带 Latin 文本假设。[段落源码](https://github.com/ArtifexSoftware/mupdf/blob/master/source/fitz/stext-para.c)
- PyMuPDF 官方 `multi_column.py` 示例利用文字、图形背景、非横排文字和图片区域约束文本框扩展，避免跨不同背景合并；该示例明确只支持横排从左到右文字，不识别图注。[经典几何示例](https://github.com/pymupdf/PyMuPDF-Utilities/blob/master/text-extraction/multi_column.py)
- **借鉴判断**：区分布局框与实际墨迹框；先构建局部分区，再判断段落。有效 PDF 结构标签可以作为优先证据，仍须检查来源和覆盖程度。
- **版本边界**：上述几何示例不代表现版 PyMuPDF4LLM 的完整默认实现。现版默认带 layout 模块，并可启用 OCR；依赖 MuPDF C 引擎，不能作为纯 Rust 的直接替换。[现版说明](https://pymupdf.readthedocs.io/en/latest/pymupdf4llm/)

## 3. PDFFigures2：图注起点不等于完整图注，图片不等于 Image XObject

- Scala 实现先检测图注起点，再扩展完整图注；结合文档字体/布局统计将文字划为正文和其他文字。对每个图注提出相邻候选区域，候选可包括矢量、位图和图中文字，再评分并避免不同图注选中重叠区域。[流程及已知错误](https://github.com/allenai/pdffigures2)
- `FigureDetector` 使用上下左右候选、空白分割、跨栏裁剪与图形覆盖加分；正文区域构成扩展障碍。[FigureDetector.scala](https://github.com/allenai/pdffigures2/blob/master/src/main/scala/org/allenai/pdffigures2/FigureDetector.scala)
- **借鉴判断**：图片/图注用显式关联记录，而非把最近一行不可逆吞入图片；多图共享页面时共同解决候选冲突。图内坐标文字保留在视觉区域，同时避免重复进入正文。
- **限制**：重点是有图注的学术图表；作者明确列出密集图注误吸收正文、公式/列表误入图区、L 形图和相邻多图等失败情形。该工具抽取表格区域，不等于恢复单元格结构。

## 4. pdfplumber：表格由边线拓扑形成

- 表格检测支持真实线、排除矩形边的严格线、文字对齐推定线、显式输入线；先吸附接近的平行线、合并同轴短线，再构建交点、封闭单元格和相连表格。[TableFinder 源码](https://github.com/jsvine/pdfplumber/blob/stable/pdfplumber/table.py)
- 横轴和纵轴策略可分别选择；单元格内文字提取的容差与表格边线容差独立。[官方参数说明](https://github.com/jsvine/pdfplumber#table-extraction-settings)
- **借鉴判断**：已有 PDF 路径足够提供候选边线时，直接在 Rust 建边线拓扑；合并单元格由缺失内部边决定，表格检测与文字分配分开。
- **限制**：只有平行线或多列对齐不足以证明表格；文字策略依赖词框，误分词会产生多余列。图表坐标轴、装饰矩形、短破折线必须加入反例。

## 5. Camelot：有线表格与无框表格需要不同证据

- `Stream` 用文字行、text edges、各行词数众数估计列；`Network` 检查文字框的左右/中心及上下/中心对齐，反复剔除不能同时连接两轴的节点，从高连接度种子扩展表格。[工作原理](https://camelot-py.readthedocs.io/en/latest/user/how-it-works.html)
- `Lattice` 默认经 PDFium 渲染，再以 OpenCV 形态学找线和交点；`Hybrid` 用线改善文字网络的边界。现版还提供可选模型型后端，不能把所有 Camelot 流程概括为纯文本算法。[同页各后端说明](https://camelot-py.readthedocs.io/en/latest/user/how-it-works.html)
- **借鉴判断**：优先移植“双轴连通”的无框表格证据和矢量线拓扑；不要为此增加 PDFium、OpenCV 与另一套文字解析器。
- **限制**：两轴连接有助排除普通左对齐正文，但不保证复杂财务表、合并单元格、扫描件准确；结构识别成功后仍要独立验证每个字属于哪个单元格。

## 6. pdfalto / GROBID：保留布局 token，分阶段赋予语义

- pdfalto 基于 Xpdf 输出 ALTO，保存位置、样式、空格和图形信息。GROBID 文档说明其 token/行/块来自 XY 投影与启发式，随后模型处理语义。[pdfalto](https://github.com/kermitt2/pdfalto)、[GROBID 原理](https://grobid.readthedocs.io/en/latest/Principles/)
- GROBID 使用级联序列标注：先以行级布局特征分主区，再对子区执行细粒度模型；Layout Token 保留文字、字体、样式和位置，并让标签与来源坐标同步。[GROBID 原理](https://grobid.readthedocs.io/en/latest/Principles/)
- **借鉴判断**：识别器共享稳定的字形/行/区域证据，保留“源内容 + 推定类型”；逐层缩小候选，而不是每个模块独立重猜整页。
- **限制**：这是科学论文导向的解析器加模型体系；直接接入 Xpdf/JVM/模型不符合当前少依赖的 Rust WASM 路线，且其学术字段能力不能外推为通用阅读器准确率。

## 7. Docling：阅读顺序、图注关系、续段是独立决策

- 当前 `ReadingOrderPredictor` 明确采用规则：建立上下/左右关系、有限横向扩展、检查中间元素阻断、遍历关系得到顺序；页眉、正文、页脚分别处理。[当前规则源码](https://github.com/docling-project/docling/blob/main/docling/models/postprocessing/reading_order_rb.py)
- 图注候选来自阅读顺序中两侧连续的图表段，按几何间距排序，并用增广路径调整一对一分配；续段独立产生链式合并关系，跳过页眉页脚等类型，但其文字匹配使用 Latin 字符范围。[同一源码：`_rank_caption_candidates` / `_match_caption` / `predict_merges`](https://github.com/docling-project/docling/blob/main/docling/models/postprocessing/reading_order_rb.py)
- 输出层单独应用顺序、图注、脚注、合并映射，合并后保留多个 provenance；`DoclingDocument` 用 body 子节点顺序表示阅读序列，并把页面装饰置于 furniture。[输出阶段](https://github.com/docling-project/docling/blob/main/docling/models/stages/reading_order/readingorder_model.py)、[文档模型](https://docling-project.github.io/docling/concepts/docling_document/)
- **借鉴判断**：保留可复查的关联边和合并理由；同一段跨页的多个矩形不应被粗暴压成一个页面矩形。中文连续性要另设语言规则。
- **限制**：规则化后处理不意味着整套 Docling 无模型；标准 PDF pipeline 将布局、表格等阶段分别装配。可借鉴此规则层，不必引入整套 Python 模型链。[标准 pipeline](https://github.com/docling-project/docling/blob/main/docling/pipeline/standard_pdf_pipeline.py)

## 8. MinerU：模型结果仍需有边界的段落与关联后处理

- pipeline 的版面结果带类型、bbox、index、score；将文字 span 分配到块，图片/表格/图表/代码的 body、caption、footnote 组成子块并按 index 排序；无法配对的图注退回文字。[MagicModel](https://github.com/opendatalab/MinerU/blob/master/mineru/backend/pipeline/pipeline_magic_model.py)
- `para_split` 在标题/独立公式边界分组，按首末行齐边、块宽相似、标点、起始数字/大写判断续段；跨页延续在 span 留标记，纵排有独立规则。[段落后处理源码](https://github.com/opendatalab/MinerU/blob/master/mineru/backend/pipeline/para_split.py)
- **借鉴判断**：未知图注保留为可读文字；跨页来源与显式边界不能丢失；图表子块不要硬编码“图注永远在下面”。
- **限制**：这些是上游已识别版面块之后的规则，不能把后处理代码当作独立的无模型 PDF 识别器；标点/大小写规则也只是证据，不能作为中文或技术文档的唯一连接条件。

## 对当前纯 Rust 方案的借鉴优先级

以下是基于上述机制的设计建议，不是已完成实现或准确率承诺。

| 顺序 | 改进对象 | 优先借鉴 | 验收必须区分 |
| --- | --- | --- | --- |
| 1 | 统一字符与区域证据 | MuPDF 实际字形框、GROBID 布局 token、Docling provenance | 字符有无遗漏；不可见内容是否进入正文；图中文字是否重复 |
| 2 | 局部阅读顺序 | 分区树 / 区域邻接关系与中间对象阻断 | 2/3 栏、通栏标题后分栏、侧注、跨栏图表上下正文的顺序 |
| 3 | 段落与连续性 | 局部行距/缩进/行尾空白 + 独立 continuation 关系 | 同栏换段、跨栏续段、跨页续段、换章、列表、脚注各自的合并准确率 |
| 4 | 图与图注 | 完整图注候选、正文障碍、多候选冲突分配 | 多行/双语/上置图注、并排图、共享图注、图内文字、无图注图片 |
| 5 | 表格 | 矢量边线拓扑 + 双轴文字网络 | 有框/无框、三线表、合并格、空单元格、跨页重复表头；原字归属 |
| 6 | 可选结构增强 | 清晰的区域输入/结构输出接口 | 将来外部模型可选；核心离线转换无模型也有保守回退 |

## 减少 PDF 相关依赖的边界

1. 算法参考无需成为生产依赖；不要同时叠加 pdfminer、MuPDF、Xpdf、PDFium 来覆盖各功能。当前依赖是否能合并，须以锁文件、调用路径、WASM 体积和格式覆盖实测决定。
2. 共享一次解析所得的字形、路径、图片、结构标记与字体证据；段落/图注/表格模块应消耗同一个中间表示。先查重复解析和重复解码，再谈替换成熟底层实现。
3. 字体、压缩、图像编码支持是兼容性成本。减少一项依赖必须同时保留对应格式的正反例，不能通过静默丢字/丢图达成。
4. 默认先使用矢量证据和几何规则。扫描件与复杂无框表格超出可靠能力时，保留原区域并发出明确诊断，模型识别保持可选入口。
5. 验收采用带人工关系标注的小型独立集合：字符保全、阅读顺序对、段落连接边、图注配对、单元格归属分别计分；转换成功率和两端一致仅证明运行结果，不证明语义正确。

本轮只新增本调研文档；未复制第三方实现代码，未更改生产依赖或重新生成转换产物。
