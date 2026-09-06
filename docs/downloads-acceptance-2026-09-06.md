# Downloads PDF 验收 · 2026-09-06

结论：**全量运行已完成，整体阅读质量未通过**。本轮未修改转换核心和依赖。

## 范围与运行

递归扫描 Downloads：34 份 PDF、1,942 页；输入哈希与上一轮一致。重建当前 native / WASM 后重新运行全部文件。

- 两端均为 29 份成功、553 页；26/31 超过 24 MiB PNG，32/33/34 超过 200 页，5 份未完成转换。
- 29 份文字和 HTML 结构一致，25 份逐字节一致；1,304 张 PNG 可解码，无全白图片。
- 16/18/25/30 的 20 张 PNG 存在最多 2/255 通道差异，尺寸一致。
- 本轮 20 项旧内容检查通过（此前 19 项加 06 脚注检查），但没有拦住下列内容问题。
- 来源 ID 对比无新增丢失或重复；它不能检测图片像素与正文重复。
- 16 个代表页在 1100/390px 共 32 个场景无整页横向溢出。
- 样本 10 的按钮转换、24px 正文字号、17px 图注、恢复页眉页脚、下载、离线重开通过；正文与公式结构不变。

[完整报告](../output/downloads-acceptance-2026-09-06/index.html) · [机器可读结果](../output/downloads-acceptance-2026-09-06/summary.json)

## 待修复问题

- **P1 · 图中文字重复与单位误作图片（24 / 18 / 29）**：24 的原图可读，但图区中的 19 个段落再次以 SVG 字形进入正文；18 的星号、图例、轴标签重复进入阅读流；29 的 320m²/g 额外输出为独立图片。
- **P1 · 字符与符号映射错误（04 / 22 / 23 / 18）**：04 标题 120 转写为 12。；22 项目符号、乘号和脚注符号异常；23 作者及上标错写；18 全篇文本层还有 10 个 U+FFFD。
- **P2 · 多级表头与双语图注归属（28）**：晶格常数被放入 b 列，没有覆盖 a、b、c；中英图注分离，部分化学式下标退化。
- **P2 · 段落连续性与标题角色（25 / 03 / 06 / 09 / 23）**：25 的比较表正确，但同一句表前说明和表后正文仍被拆段；多个样本的作者、机构与标题角色混淆。
- **P2 · 页眉页脚识别不完整（06 / 09 / 30）**：部分首页页码、期号、罗马页码仍留在正文中。可逆隐藏功能正常，但识别结果不完全。

样本 24 原图可读；图区中的 19 个段落再次以 SVG 字形输出，造成重复、叠字和错序。这更正了此前“插图局部叠字”的狭窄描述，不能归因于 PNG 渲染本身。

## 代表页人工检查

- **03 / 第 1 页 / 部分通过**：标题、摘要和首字下沉正文已连续重排，双栏主要顺序正确；作者机构仍合并成一个段落，节标题样式识别不完整。
- **04 / 第 1 页 / 未通过**：原页标题为“120例…”，HTML 为“12。例…”；页面开头仍有零碎单行，部分作者文字不在正常阅读流中。段落计数下降不能证明文字正确。
- **06 / 第 1 页 / 部分通过**：中文标题、摘要和主要正文可读，脚注星号未独立成段；首页页码仍显示，作者被赋予标题式样。
- **08 / 第 1 页 / 部分通过**：旋转 arXiv 边注未混入正文，摘要次序正确；行尾断词 Anal-ysis 仍保留，作者与机构边界混合。
- **09 / 第 1 页 / 部分通过**：章节与中文正文可读；首页页码、期号仍进入阅读流，作者样式与章节标题混淆。本次没有验收后续古文字图形页面。
- **10 / 第 4 页 / 检查区域通过**：第 4 页公式 13–17 保持分段条件、上下标和编号，公式 15 与前后中文连续可读；390px 无整页横向溢出。结论仅覆盖该公式区域，不等于整份算法伪代码通过。
- **14 / 第 1 页 / 部分通过**：IPO、M&A 与数字以字形轮廓恢复显示，主要正文可读；机构合段、关键词边界和混合字体样式仍不理想。
- **21 / 第 3 页 / 部分通过**：项目列表、正文重排和标题重复折叠改善；部分小标题仍与正文合段。此处检查列表区域，未逐页检查产品插图。
- **22 / 第 2 页 / 未通过**：双栏主要文本可重排，但项目符号、乘号、引号和脚注字符误映射。Poppler 参考缺少中文，已用 Quartz 补充，确认属于输出内容异常。
- **23 / 第 1 页 / 未通过**：中文摘要已恢复为连续段落；作者姓名附近上标仍错写，作者被当成标题，英文标题和机构仍有不合理断段。
- **24 / 第 3 页 / 未通过**：原图与完整图注均可读，两个比较表恢复；图内 19 个段落又以 SVG 字形输出，出现大量重复、叠字和错序。并非原图本身渲染模糊。
- **25 / 第 8 页 / 部分通过**：Models/Agents 两列五行及主要单元格归属正确；表前“consider the following chart”和表后“restaurant patrons”仍被拆成独立段落。
- **28 / 第 10 页 / 未通过**：晶体图可见，表格主要数据行可读；“晶格常数”落入 b 列而未覆盖 a/b/c，多行表头结构错误。中英图注分离，部分化学式下标退化。
- **29 / 第 12 页 / 未通过**：第 12 页英文主要段落可读，但正文中的“320m²/g”被额外当成独立图片重复输出；页内结构仍有内容重复。
- **30 / 第 10 页 / 部分通过**：第 10 页正文与加粗小节可读；罗马页码 IV 仍保留。跨页接续尚未逐句标注验收，不能由页内重排推定。
- **18 / 第 3 页 / 未通过**：Figure 2 已保留原图，但星号、轴标签和图例又进入图注或阅读流，存在重复；全篇文本层还有 10 个 U+FFFD，部分英文单词间距丢失。

06/10/14/22 的 Poppler 参考缺字，以 Quartz 补充。原页、桌面和窄屏截图在报告中逐项链接。仅对上述区域作出检查结论，其余页面不视作人工通过。

## 全量结果

| ID | 文件 | 原页数 | 运行 | 代表页检查 |
| --- | --- | ---: | --- | --- |
| 01 | sample-01-single-page.pdf | 1 | 已转换 | 未人工逐页验收 |
| 02 | sample-02-readme-doc.pdf | 1 | 已转换 | 未人工逐页验收 |
| 03 | sample-03-two-col-paper.pdf | 1 | 已转换 | 部分通过 |
| 04 | sample-04-clinical-cjk-2p.pdf | 2 | 已转换 | 未通过 |
| 05 | sample-05-gpu-numerical-5p.pdf | 5 | 已转换 | 未人工逐页验收 |
| 06 | sample-06-humanities-footnotes-7p.pdf | 7 | 已转换 | 部分通过 |
| 07 | sample-07-systems-whitepaper-7p.pdf | 7 | 已转换 | 未人工逐页验收 |
| 08 | sample-08-arxiv-2401.01802.pdf | 7 | 已转换 | 部分通过 |
| 09 | sample-09-classical-cjk-7p.pdf | 7 | 已转换 | 部分通过 |
| 10 | sample-10-math-equations-8p.pdf | 8 | 已转换 | 检查区域通过 |
| 11 | sample-11-cultural-figures-8p.pdf | 8 | 已转换 | 未人工逐页验收 |
| 12 | sample-12-hardware-diagrams-8p.pdf | 8 | 已转换 | 未人工逐页验收 |
| 13 | sample-13-multi-col-charts-8p.pdf | 8 | 已转换 | 未人工逐页验收 |
| 14 | sample-14-finance-cff-10p.pdf | 10 | 已转换 | 部分通过 |
| 15 | sample-15-law-journal-10p.pdf | 10 | 已转换 | 未人工逐页验收 |
| 16 | sample-16-systems-paper-11p.pdf | 11 | 已转换 | 未人工逐页验收 |
| 17 | sample-17-law-review-11p.pdf | 11 | 已转换 | 未人工逐页验收 |
| 18 | sample-18-latex-main-12p.pdf | 12 | 已转换 | 未通过 |
| 19 | sample-19-report-13p.pdf | 13 | 已转换 | 未人工逐页验收 |
| 20 | 论我国人工智能领域包容审慎监管的法治维度_黄锫.pdf | 16 | 已转换 | 未人工逐页验收 |
| 21 | sample-21-product-manual-16p.pdf | 16 | 已转换 | 部分通过 |
| 22 | sample-22-social-science-17p.pdf | 17 | 已转换 | 未通过 |
| 23 | sample-23-economics-survey-17p.pdf | 17 | 已转换 | 未通过 |
| 24 | sample-24-arxiv-2303.11366.pdf | 18 | 已转换 | 未通过 |
| 25 | sample-25-agents-whitepaper-42p.pdf | 42 | 已转换 | 部分通过 |
| 26 | sample-26-thesis-49p.pdf | 49 | 未转换 | 容量受限 |
| 27 | sample-27-lecture-slides-50p.pdf | 50 | 已转换 | 未人工逐页验收 |
| 28 | sample-28-chemistry-tables-62p.pdf | 62 | 已转换 | 未通过 |
| 29 | sample-29-materials-thesis-77p.pdf | 77 | 已转换 | 未通过 |
| 30 | sample-30-dissertation-101p.pdf | 101 | 已转换 | 部分通过 |
| 31 | sample-31-guidebook-104p.pdf | 104 | 未转换 | 容量受限 |
| 32 | sample-32-monograph-227p.pdf | 227 | 未转换 | 容量受限 |
| 33 | sample-33-technical-book-305p.pdf | 305 | 未转换 | 容量受限 |
| 34 | sample-34-scanned-textbook-704p.pdf | 704 | 未转换 | 容量受限 |

## 可复核构建与边界

WASM 为 6,852,003 字节，SHA-256：`3a7e87a3268424b1db8e4d5cefb5b4ce88455d1afa187bb758bff46aea971b46`。

成功转换中位数 11.29 秒、最慢 59.13 秒；完成时 WASM 线性内存 3.875–208.312 MiB。这是本机并行验收期间的单次记录，不是性能基准或进程峰值。

本次生产源码哈希不变，原生 29 份输出与上一轮最终结果逐字节一致。浏览器为 macOS Headless Chrome 152；没有 iOS/Android 真机或打包 Electron 验收，没有将全部 553 页标记为人工通过。

```sh
cargo build --manifest-path crates/unweft/Cargo.toml --locked --offline --release --bin unweft
CARGO_NET_OFFLINE=true npm run build
python3 scripts/validate-rust-corpus.py --inventory output/downloads-acceptance-2026-09-06/inventory.json --output output/downloads-acceptance-2026-09-06/native
node scripts/validate-rust-browser.mjs output/downloads-acceptance-2026-09-06/inventory.json '' output/downloads-acceptance-2026-09-06/browser
```

浏览器脚本需要本地 4173 服务，以及指向已安装 Playwright CLI 的 `PLAYWRIGHT_CLI` 和独立 `PLAYWRIGHT_SESSION`。本轮没有提交或推送代码。
