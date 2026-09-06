# 当前实现、版面识别与依赖审查

日期：2026-09-05。基线：`c0e6714`，`main`；开始时 Git 工作区干净。审查对象为 `crates/unweft` 纯 Rust 核心及默认构建入口。本文是审查结果和后续建议，没有修改生产代码或依赖。

结论：现有源码测试通过，但尚不能把输出作为已可靠恢复的文档结构。优先修复内容归属和结构关系，再做局部版面算法改进；PDF 底层依赖应向一套解析器收敛，不宜为每种布局增加一个整库。

## 本轮验证

- 执行 `cargo test --manifest-path crates/unweft/Cargo.toml --locked --offline`：52 项通过（2 单元 + 50 集成）。没有重新构建生产 WASM，也没有把以前的浏览器结果算作当前版本的新验收。
- 使用当前 native 库进行 8 个独立、内存生成的 PDF 对照案例；复现代码、逐块结果与 HTML 位于本地忽略目录 [output/layout-review](../output/layout-review/)。运行方式：在仓库根目录执行 `python3 output/layout-review/run-probe.py`；需要本轮测试所使用的 debug rlib。
- 复核了生成图片区：短正文确实存在于裁图中，表格复合路径的裁图确实有 2 列 4 行。下述问题是语义关系/可重排内容退化，不能描述成所有像素或原字符都丢失。
- 本轮没有重新转换 Downloads 全语料，也没有安装并横向运行参考库。外部结论来自已核验的官方文档/源码，详见 [实现参考](layout-prior-art-review.md)。

## 确认的问题（按优先级）

### R1 · P1：加入图形会破坏已验证的段落顺序与边界

位置：[semantic.rs:234](../crates/unweft/src/semantic.rs#L234)。只要存在一个没有 `structure_key` 的图形/表格，便清空整页文本块的结构键，随后几何排序、合并段落。

复现：`tags-only` 输出独立的 `First paragraph.`、`Second paragraph.`；加入与正文不重叠的装饰图形后，`tags-with-graphic` 输出一个 `Second paragraph. First paragraph.` 段落。文本、结构树、ParentTree 与段落标记没有改变；装饰图形标记为 Artifact。产生 `structure-block-fallback` 诊断仍不能挽回错误的顺序和合并。

建议：保留已验证文本的结构约束与段落身份；未参与结构的图形仅按局部几何位置插入。结构树不完整时可以降低特定关系的可信度，不应顺带丢弃已经确认的段落分隔。验收增加“只添加装饰/图形不改变原有文本关系”的不变性检查。

### R2 · P1：贴近图片的短正文被当作图内标签，退出可重排正文

位置：[figures.rs:81](../crates/unweft/src/figures.rs#L81)，后续删除路径在 [semantic.rs:127](../crates/unweft/src/semantic.rs#L127)。只以“少于 40 字、距图片 5pt 内、位于图注上方”扩展图区，随后把图区中 95% 覆盖的文本全部标记为 claimed。

复现：`body-above-image` 中的 `Ordinary body paragraph.` 原本位于色块上方，最终仅留下带图注的 figure，该句成为 PNG 像素。它不再是 HTML 正文，无法随正文字号独立重排/复制；原提取层仍可保留字形，不等于可读结构正确。

建议：图区扩展必须受正文区域、行连续性和段落身份约束；文字关联保存为独立关系。只有确认是图内标注才从正文排除，不确定的短行应保留可读内容并报告歧义。可参考 PDFFigures2 的正文障碍和多候选区域。

### R3 · P2：同一表格的识别依赖绘制指令如何分组

位置：[graphics.rs:8](../crates/unweft/src/graphics.rs#L8)、[table_rules.rs:7](../crates/unweft/src/table_rules.rs#L7)。路径在提取阶段只留下整体包围盒；表格阶段只从高度不超过 1.5pt 的路径框寻找横线。

复现：`table-separate` 对边框、各横线/竖线分别执行描边，恢复 2 列 4 行。`table-compound` 保持相同线段和文本，将子路径放在一次描边中，输出变成 1 个 figure + 10 个 paragraph，丢掉单元格关系且文字与图重复。复合路径并非异常 PDF。

建议：保留线段、矩形边、笔画宽度及变换后的坐标；以边线吸附/合并、交点、闭合单元格恢复拓扑。列边界不应仅由文字片段数最多的一行推测。验收要求等价绘制表达得到相同结构，并加入虚线、合并格、空格、图表坐标轴反例。

### R4 · P2：有明确跨页段落身份时仍禁止续接

位置：[structure.rs:14](../crates/unweft/src/structure.rs#L14)、[semantic.rs:289](../crates/unweft/src/semantic.rs#L289)。结构层把每页 MCID 转成页内顺序号，没有保留父 StructElem 的文档级身份；`can_join` 对带键的块直接禁止跨页合并。

复现：`one-tag-two-pages` 的两页内容属于同一个 `/P` StructElem（两个带页引用的 MCR，ParentTree 可反查），仍输出两个段落，且没有连续性诊断。

建议：分别保存 `struct_element_id`、页面顺序和每页 MCID；同一逻辑段落可关联多个来源矩形。不同 StructElem 即使字号、宽度相似，也不能仅因页尾/页首靠近就合并。

### R5 · P2：上置图注无法关联，也无法获得图注样式

位置：[figures.rs:49](../crates/unweft/src/figures.rs#L49)。候选只允许图片底边在图注上方。

复现：`caption-below` 输出 figure/figcaption；同样的编号和内容移到图片上方后，`caption-above` 输出普通 paragraph + 无 caption 的 figure，没有指出配对未完成。

建议：上下候选独立生成，结合方向、间隔、对齐、正文阻断和其他图注共同分配；同页多图需解决候选冲突。多行和双语图注应在配对前建成候选块。未知图注保留正文是合理回退，但需显式保留候选身份。

## 能力覆盖与后续验收矩阵

“已有”描述当前代码与通过的测试，不代表覆盖所有排版。

| 能力 | 已有实现/证据 | 主要缺口或下一步 |
| --- | --- | --- |
| 文本/字体 | ToUnicode 优先、编码回退、字形来源、ActualText、缺字轮廓、隐藏 OCR 层；8 提取 + 3 字体测试 | 竖排被显式拒绝；RTL/复杂旋转仅有限处理；无自带 OCR；布局框与墨迹框的用途需要分清 |
| 行与段落 | 按基线/字号组行，空隙分片，局部宽度、缩进、大小写和标点判断连接 | 全页字号统计、先组行再分栏容易受局部版式影响；中文不能照用 ASCII lowercase 的续接规则 |
| 段落顺序 | 空白递归分区 + 几何排序，完整纯文本标签页可按结构排序 | R1 已复现；通栏图表、3 栏、混合窄侧注需单独人工标注顺序验收，不能笼统称只支持两栏或都已支持 |
| 连续性 | 页内再跨页，保护标题/图、编号项、空白页、缩进及重复页眉 | R4 已复现；单行块的“满行”由自身宽度推测，缺少稳定的栏宽证据；跨页合并需保留多个来源区域 |
| 图片 | 位图/矢量连通区域、原页渲染裁图，未分类叠字图保留文字并提示 | R2；相近而无关联的图形可能连通；图内字、正文、图注归属需分别计分 |
| 图注 | 中英文数字前缀、下置图注、部分多行续接、HTML figcaption | R5；正文扩展边界、双语、多图竞争、共享图注、图内子图标记尚缺独立验收 |
| 表格 | 横线候选、文字列推测、部分 multiline cell/colspan、空单元格补位 | R3；未建立边线拓扑/rowspan/表头语义/跨页表关系；无框表格不能只因两列文字对齐就判定 |
| 阅读格式 | 可逆正文大小、标题层级、图注样式、重复边缘文字隐藏、小屏公式/表格局部滚动 | 格式化保留现有结构，不会修复前面判错的归属或顺序；反复正文与真正页眉需分别评价 |

## 外部实现应借鉴什么

建议顺序为“稳定证据 → 局部区域 → 顺序 → 段落/关联 → 输出格式”，各阶段保留可核查的来源与决策关系，而非继续增加全页阈值。

| 对象 | 适合移植的机制 | 不应直接增加的运行依赖 |
| --- | --- | --- |
| 字符/行/段落 | [pdfminer.six](https://pdfminersix.readthedocs.io/en/latest/topic/converting_pdf_to_text.html) 的逐层聚合；[MuPDF](https://mupdf.readthedocs.io/en/1.28.2/reference/common/stext-options.html) 的准确框、分区和段落分离 | 为文本另叠加 Python 或 MuPDF C 引擎 |
| 阅读顺序/跨块续接 | [Docling 规则层](https://github.com/docling-project/docling/blob/main/docling/models/postprocessing/reading_order_rb.py) 的关系、阻断、独立合并映射与来源保留 | 把规则后处理误认为整套 Docling 都无模型 |
| 图片/图注 | [PDFFigures2](https://github.com/allenai/pdffigures2) 的完整图注、正文障碍、多方向候选；Docling 的冲突匹配 | 为图注引入 JVM/PDFBox 等另一条解析链 |
| 表格 | [pdfplumber](https://github.com/jsvine/pdfplumber/blob/stable/pdfplumber/table.py) 的边线拓扑；[Camelot](https://camelot-py.readthedocs.io/en/latest/user/how-it-works.html) 的双轴文字连接 | 直接引入 PDFium/OpenCV 或无条件开启模型 |
| 中间表示 | GROBID 的布局 token；MinerU 的块类型、来源和边界；详见配套参考文档 | 误把依赖上游模型结果的后处理当作独立识别器 |

上述是算法参考，不是准确率排名；MuPDF/Docling 的部分续段规则有 Latin 假设，中文必须独立设计和验证。

## PDF 依赖审查

### 当前实际依赖

- 纯 Rust crate 直接依赖 `lopdf 0.44.0`、`hayro 0.7.1`、`hayro-cmap 0.1.0`；Hayro 间接带入 `hayro-interpret 0.7.0`、`hayro-syntax 0.7.2`。详见 [Cargo.toml](../crates/unweft/Cargo.toml)。这些是两套 PDF 对象解析体系，不能把所有字体/压缩库都算成独立 PDF 引擎。
- [conversion.rs:78](../crates/unweft/src/conversion.rs#L78) 在首次出现图片/公式时，将 lopdf 已解密对象重新序列化，再交给 Hayro 解析；两种文档对象长期共存。此路径有明确的“保持解密/修复后的输入一致”理由，不能直接改为重开原字节。
- `content.rs` 已使用 Hayro 的 `UntypedIter` 读内容指令，再转成 lopdf 对象；本项目还维护字体/图形/文字解释状态机。这是值得收敛的重复工作。
- WASM 平台、锁文件固定、排除 dev 边后的 normal/build 依赖闭包为 **129 个包（不含根包）**，包括编译期宏，并非 129 个都进入最终 WASM。按当前图静态移除 lopdf 分支，有 **32 个仅从该分支可达的包（含 lopdf）**；这只是候选收敛范围，不能据此预测字节节省。
- `hayro-cmap`、`image`、`read-fonts`、`skrifa` 与 Hayro 已共享相同版本。改用 re-export 删除 manifest 中一行并不会让对应包退出依赖闭包；去掉 PNG 编码入口也不等于可以删除 Hayro 所需的解码支持。
- 根包 `unweft-pdfium` 是独立的旧原型，未进入纯 Rust crate 的上述依赖图。但 [package.json:8](../package.json#L8) 的默认 setup/build/test 仍指向旧路径；纯 Rust 需要 build:rust/test:rust。建议把纯 Rust 入口变为默认，旧原型显式隔离，避免接入时误带 PDFium。

### 建议的最小化路线

1. **近期不加 PDF 整库。** 在现有证据层补齐路径线段、稳定结构身份和关联关系，修复 R1–R5。算法改进本身不需要新解析器。
2. **随后单独评估将 PDF 对象读取统一到 hayro-syntax。** 已有 API 支持带密码加载；可先保留现有提取规则，把 lopdf 的对象访问、解密与中间转换迁走。通过内容/图片一致性和预算检查后才删 lopdf，避免一次同时改解析器和语义规则。
3. **解释器合并是另一阶段。** 已锁定版本的 [Hayro Device](https://docs.rs/hayro-interpret/0.7.0/hayro_interpret/trait.Device.html) 提供路径、字形、图片、裁剪、透明组及 MCID 回调；[Glyph::as_unicode](https://docs.rs/hayro-interpret/0.7.0/hayro_interpret/font/enum.Glyph.html) 可提供文字，但官方标明仍有实验性。当前回调未提供完整 ActualText 字典、原操作位置/对象来源，部分原字符码字段也是私有的，不能当作当前提取器的无损替代。
4. **保留必要字体/CMap/图片支持。** 先用同一组输入测功能、WASM/gzip 大小、解析时间和峰值内存，再决定 features 和缓存；本轮没有做减包构建或新内存基准。

复查命令：`cargo tree --manifest-path crates/unweft/Cargo.toml --target wasm32-unknown-unknown --locked --offline --duplicates`；依赖闭包统计来自带 `--filter-platform wasm32-unknown-unknown` 的 cargo metadata，按 normal/build 边遍历。

## 建议的后续验收与变更顺序

1. 将上述失败案例固化为行为测试，每一类修复单独 review，避免把算法变更与依赖迁移放一起。
2. 用独立人工标注的小集合覆盖 2/3 栏、通栏图、侧注、中英续段、上置/双语图注、合并格/无框表、跨页表。分别计算字符保全、阅读顺序对、段落连接边、图注配对、单元格文字归属。
3. 再用 Downloads 语料回归，比较正确关系与错误关系的增减；生成 HTML、两端相同和截图像原文分别是不同证据。
4. 完成解析器收敛前后的同输入对照后，再决定删库。每个步骤遵守项目通常不超过 200 行、关注点分离的要求；提交另需用户同意。

当前变更只有审查/参考文档和忽略目录中的复现材料；没有修复、提交或推送生产代码。
