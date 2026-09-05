# 下载目录样本的纯 Rust WASM 验收

日期：2026-09-05。结论：**整体内容质量未通过**。本轮执行测试和验收，没有修改转换核心。

## 范围与产物

递归扫描 `local-corpus`：34 份 PDF、1,942 页，无新增或移除。输入逐份记录 SHA-256。构建与上次交付清单一致。

可视化报告：[打开报告](../output/downloads-rust-acceptance/index.html)。实际 WASM HTML、原生对照、原页 PNG、逐份结果和哈希均在 `output/downloads-rust-acceptance/`。

## 运行验收

- 原生和真实 WASM 均为 29 份输出、5 份容量限制；输出覆盖 553 页。
- 26/31：超过 24 MiB PNG 输出预算；32/33/34：超过 200 页。限制响应符合当前设计，但这些文件未完成转换。
- 29 份浏览器下载 HTML 的哈希与转换接口返回内容全部一致。
- 29 份文字及 HTML 结构与原生一致；25 份整文件字节相同。16/18/25/30 共 21 张 PNG 有 1–2/255 像素通道差异，尺寸一致。
- 全部 1,088 张 PNG 可解码；像素检查发现 28 号的 102 张全白。第 10 页晶体图已对照确认漏图。
- 11/16 两次重复输出一致，取消后重新转换一致，调用者输入保持不变；03 按钮/预览/下载、离线打开、390px 无横向溢出通过。
- 成功转换中位数 3.29 秒，最慢 15.85 秒；完成时线性内存 3.875–207.062 MiB。测量为本机单次运行，不是性能承诺或进程峰值。
- 环境：macOS 无界面 Chrome 152.0.0.0；iOS/Android 真机及打包 Electron 未验收。

## 内容验收与修复优先级

人工对照了 10 个代表页，包含此前留出样本 08/24/25；本轮不针对样本调整规则。计数不代表完整率，零替代字符也不能证明编码正确。

- **03 第 1 页，部分通过**：双栏主要阅读顺序、一个组合图、完整四行图注通过；首字放大正文和参考文献仍被拆段。
- **04 第 1 页，失败**：首页有 125 个段落，连续正文大量拆散，标题 120 显示为 1 2。；全篇 242 段，其中 40 个单字段落。
- **06 第 1 页，部分通过**：使用 Quartz 补充原页对照，中文标题、摘要和主要段落可读；脚注星号独立成段。未逐字验收全部 7 页。
- **08 第 1 页，失败**：左侧旋转 arXiv 标识拆成灰色字符混入标题、作者、摘要；摘要首行字符次序破坏。
- **14 第 1 页，失败**：Quartz 原页中 IPO、M&A、2004.1 可读，HTML 中变为符号串；同时连续正文拆段。零替代字符不能证明编码正确。
- **21 第 3 页，失败**：水龙头图和文字保留；横条标题以图片和正文重复，列表项拆段，原页文字字号直接带入后阅读偏小。
- **23 第 1 页，失败**：作者顺序打乱，中文摘要被误判为多段标题，许多英文字符和空格字号异常小；全篇 1727 段中 804 个单字段落。
- **24 第 3 页，失败**：Figure 1 图像保留，但图注被拆开；表格区域大量替代字符，行列关系丢失。全篇 1385 个 U+FFFD。
- **25 第 8 页，失败**：Models/Agents 比较表被按列串成普通段落，行对应关系丢失；表格原貌仅留在默认折叠的视觉参考中。
- **28 第 10 页，失败**：全篇 102/102 输出 PNG 均为全白；第 10 页原有晶体结构图对应 487×236 空白 PNG，已人工确认漏图。同时表格被按列拆段、化学式上下标退化。

优先处理：28 空白图、14/24 编码失真；然后处理 08 旋转文字隔离、04/23 行段与字号、24/25/28 表格及图注关系。03/06 仅代表页部分通过；没有把未人工检查的其余页面记为通过。

06/14 原 PDF 的 Poppler 渲染存在字体错误，使用 macOS Quartz 补充参考；没有向 WASM 加入本机字体。保留两类参考图和渲染脚本，以区分参考工具缺陷与转换缺陷。

## 全量清单

| ID | 文件 | 页数 | 运行 | 段落 | 图片 | U+FFFD | 质量 |
|---|---|---:|---|---:|---:|---:|---|
| 01 | sample-01-single-page.pdf | 1 | 已输出 | 6 | 0 | 0 | 未人工逐页验收 |
| 02 | sample-02-readme-doc.pdf | 1 | 已输出 | 9 | 0 | 0 | 未人工逐页验收 |
| 03 | sample-03-two-col-paper.pdf | 1 | 已输出 | 20 | 1 | 0 | 部分通过 |
| 04 | sample-04-clinical-cjk-2p.pdf | 2 | 已输出 | 242 | 16 | 0 | 失败 |
| 05 | sample-05-gpu-numerical-5p.pdf | 5 | 已输出 | 123 | 8 | 0 | 未人工逐页验收 |
| 06 | sample-06-humanities-footnotes-7p.pdf | 7 | 已输出 | 87 | 0 | 0 | 部分通过 |
| 07 | sample-07-systems-whitepaper-7p.pdf | 7 | 已输出 | 164 | 18 | 0 | 未人工逐页验收 |
| 08 | sample-08-arxiv-2401.01802.pdf | 7 | 已输出 | 74 | 3 | 0 | 失败 |
| 09 | sample-09-classical-cjk-7p.pdf | 7 | 已输出 | 141 | 24 | 0 | 未人工逐页验收 |
| 10 | sample-10-math-equations-8p.pdf | 8 | 已输出 | 530 | 6 | 0 | 未人工逐页验收 |
| 11 | sample-11-cultural-figures-8p.pdf | 8 | 已输出 | 510 | 48 | 0 | 未人工逐页验收 |
| 12 | sample-12-hardware-diagrams-8p.pdf | 8 | 已输出 | 378 | 12 | 0 | 未人工逐页验收 |
| 13 | sample-13-multi-col-charts-8p.pdf | 8 | 已输出 | 284 | 5 | 0 | 未人工逐页验收 |
| 14 | sample-14-finance-cff-10p.pdf | 10 | 已输出 | 556 | 80 | 0 | 失败 |
| 15 | sample-15-law-journal-10p.pdf | 10 | 已输出 | 718 | 61 | 0 | 未人工逐页验收 |
| 16 | sample-16-systems-paper-11p.pdf | 11 | 已输出 | 786 | 18 | 0 | 未人工逐页验收 |
| 17 | sample-17-law-review-11p.pdf | 11 | 已输出 | 115 | 67 | 0 | 未人工逐页验收 |
| 18 | sample-18-latex-main-12p.pdf | 12 | 已输出 | 601 | 61 | 10 | 未人工逐页验收 |
| 19 | sample-19-report-13p.pdf | 13 | 已输出 | 223 | 13 | 0 | 未人工逐页验收 |
| 20 | 论我国人工智能领域包容审慎监管的法治维度_黄锫.pdf | 16 | 已输出 | 545 | 40 | 0 | 未人工逐页验收 |
| 21 | sample-21-product-manual-16p.pdf | 16 | 已输出 | 481 | 120 | 0 | 失败 |
| 22 | sample-22-social-science-17p.pdf | 17 | 已输出 | 1232 | 120 | 0 | 未人工逐页验收 |
| 23 | sample-23-economics-survey-17p.pdf | 17 | 已输出 | 1727 | 17 | 0 | 失败 |
| 24 | sample-24-arxiv-2303.11366.pdf | 18 | 已输出 | 421 | 39 | 1385 | 失败 |
| 25 | sample-25-agents-whitepaper-42p.pdf | 42 | 已输出 | 472 | 28 | 0 | 失败 |
| 26 | sample-26-thesis-49p.pdf | 49 | 受限 | — | — | — | 容量限制 |
| 27 | sample-27-lecture-slides-50p.pdf | 50 | 已输出 | 100 | 44 | 0 | 未人工逐页验收 |
| 28 | sample-28-chemistry-tables-62p.pdf | 62 | 已输出 | 1011 | 102 | 0 | 失败 |
| 29 | sample-29-materials-thesis-77p.pdf | 77 | 已输出 | 1026 | 82 | 0 | 未人工逐页验收 |
| 30 | sample-30-dissertation-101p.pdf | 101 | 已输出 | 2594 | 55 | 0 | 未人工逐页验收 |
| 31 | sample-31-guidebook-104p.pdf | 104 | 受限 | — | — | — | 容量限制 |
| 32 | sample-32-monograph-227p.pdf | 227 | 受限 | — | — | — | 容量限制 |
| 33 | sample-33-technical-book-305p.pdf | 305 | 受限 | — | — | — | 容量限制 |
| 34 | sample-34-scanned-textbook-704p.pdf | 704 | 受限 | — | — | — | 容量限制 |

## 复现与构建边界

WASM：`6c9910b7fbc0ed64d1f73f919c0dea99f9bce068df51625780f30e61c73719fe`（6,419,154 字节）。

```sh
python3 scripts/validate-rust-corpus.py --inventory output/downloads-rust-acceptance/inventory.json --output output/downloads-rust-acceptance/native
# 先启动 npm run dev，并将 PLAYWRIGHT_CLI 指向本机已安装的 playwright-cli.js
node scripts/validate-rust-browser.mjs output/downloads-rust-acceptance/inventory.json '' output/downloads-rust-acceptance/browser
```

本轮仅补充浏览器测试脚本的独立输出目录、HTML 下载和哈希记录，以及验收文档/证据。转换核心、依赖和 WASM 未修改；没有提交代码。
