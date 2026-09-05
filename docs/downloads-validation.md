# 下载目录真实 PDF 测试

测试日期：2026-09-04。结论：**当前原型未满足文字、图片和段落连续性的核心要求。**

递归发现并测试 `local-corpus` 下全部 34 份 PDF，共 1,942 页；原文件保持原样。测试使用当前已构建的 Rust + PDFium WASM、真实 Chromium 和公开 JS 接口，未修改转换器实现。

| 运行结果 | 文件数 |
| --- | ---: |
| 生成 HTML | 26 |
| 内存视图错误 | 2 |
| PDFium 格式错误 | 1 |
| 图片输出预算超限 | 2 |
| 超过 200 页限制 | 3 |

26 份生成结果覆盖 472 页。**生成 HTML 仅表示转换返回结果，不代表内容或阅读质量通过。** 所有输出 PNG 均能解码，但抽查已发现原图遗漏，因此不能用解码成功率表示图片完整率。

## 已确认的问题

- **图片遗漏与串栏**：03 的原始页面有清晰图像，但 HTML 图片数为 0；摘要的左栏文本与右栏正文交错。
- **中文可选文字不足**：04 的汉字主要保留在图片中；14 的可选文字相对独立基线严重不足。截图上能看见中文，不等于已提取出文字。
- **段落连续性失败**：06 的 7 页产生 1,375 个正文段，标点与正文被拆开；23 的 17 页产生 4,315 段。
- **英文空格显示过窄（诊断后更正）**：21 的 DOM 文本实际保留空格，但这些空格被设置成 1pt，视觉上词语几乎贴在一起。原先“空格被删除”的判断不准确。
- **运行兼容性**：11 和 16 均重复出现 `Cannot perform %TypedArray%.prototype.set on a detached or out-of-bounds ArrayBuffer`；28 重复出现 `PdfiumLibraryInternalError(FormatError)`。

后续只读诊断已确认字体度量、图片切片过滤、分行/分栏及 Rust 内存视图问题，详见[原因分析与对照实验](downloads-root-causes.md)。转换器实现仍保持测试时版本。

## 逐文件记录

“文本计数覆盖”是 NFKC 归一化后字母、数字和汉字的多重集合交集 / 基线计数，默认使用 pypdf，04 使用 PDFKit。它忽略顺序、空格和标点；100% 也可能串栏或断段，不能作为正确率。

| ID | 文件 | 页数 | 结果 | 段落 | 图片 / 图注 | 文本计数覆盖 | HTML |
| --- | --- | ---: | --- | ---: | --- | --- | --- |
| 01 | sample-01-single-page.pdf | 1 | 生成 HTML | 5 | 0 / 0 | 100.0% | [打开](../output/downloads-test/01.html) |
| 02 | sample-02-readme-doc.pdf | 1 | 生成 HTML | 7 | 0 / 0 | 100.0% | [打开](../output/downloads-test/02.html) |
| 03 | sample-03-two-col-paper.pdf | 1 | 生成 HTML | 46 | 0 / 0 | 100.0% | [打开](../output/downloads-test/03.html) |
| 04 | sample-04-clinical-cjk-2p.pdf | 2 | 生成 HTML | 370 | 22 / 0 | 18.0% | [打开](../output/downloads-test/04.html) |
| 05 | sample-05-gpu-numerical-5p.pdf | 5 | 生成 HTML | 244 | 9 / 4 | 100.0% | [打开](../output/downloads-test/05.html) |
| 06 | sample-06-humanities-footnotes-7p.pdf | 7 | 生成 HTML | 1375 | 0 / 0 | 94.3% | [打开](../output/downloads-test/06.html) |
| 07 | sample-07-systems-whitepaper-7p.pdf | 7 | 生成 HTML | 138 | 18 / 0 | 100.0% | [打开](../output/downloads-test/07.html) |
| 08 | sample-08-arxiv-2401.01802.pdf | 7 | 生成 HTML | 123 | 3 / 3 | 100.0% | [打开](../output/downloads-test/08.html) |
| 09 | sample-09-classical-cjk-7p.pdf | 7 | 生成 HTML | 1006 | 34 / 0 | 100.0% | [打开](../output/downloads-test/09.html) |
| 10 | sample-10-math-equations-8p.pdf | 8 | 生成 HTML | 1168 | 5 / 0 | 98.1% | [打开](../output/downloads-test/10.html) |
| 11 | sample-11-cultural-figures-8p.pdf | 8 | 内存视图错误 | — | — / — | — | — |
| 12 | sample-12-hardware-diagrams-8p.pdf | 8 | 生成 HTML | 645 | 12 / 9 | 100.0% | [打开](../output/downloads-test/12.html) |
| 13 | sample-13-multi-col-charts-8p.pdf | 8 | 生成 HTML | 561 | 7 / 5 | 100.0% | [打开](../output/downloads-test/13.html) |
| 14 | sample-14-finance-cff-10p.pdf | 10 | 生成 HTML | 299 | 110 / 0 | 7.2% | [打开](../output/downloads-test/14.html) |
| 15 | sample-15-law-journal-10p.pdf | 10 | 生成 HTML | 458 | 91 / 0 | 100.0% | [打开](../output/downloads-test/15.html) |
| 16 | sample-16-systems-paper-11p.pdf | 11 | 内存视图错误 | — | — / — | — | — |
| 17 | sample-17-law-review-11p.pdf | 11 | 生成 HTML | 456 | 100 / 0 | 100.0% | [打开](../output/downloads-test/17.html) |
| 18 | sample-18-latex-main-12p.pdf | 12 | 生成 HTML | 912 | 173 / 5 | 99.9% | [打开](../output/downloads-test/18.html) |
| 19 | sample-19-report-13p.pdf | 13 | 生成 HTML | 91 | 13 / 0 | 100.0% | [打开](../output/downloads-test/19.html) |
| 20 | 论我国人工智能领域包容审慎监管的法治维度_黄锫.pdf | 16 | 生成 HTML | 1937 | 92 / 0 | 100.0% | [打开](../output/downloads-test/20.html) |
| 21 | sample-21-product-manual-16p.pdf | 16 | 生成 HTML | 599 | 128 / 0 | 100.0% | [打开](../output/downloads-test/21.html) |
| 22 | sample-22-social-science-17p.pdf | 17 | 生成 HTML | 1155 | 170 / 0 | — | [打开](../output/downloads-test/22.html) |
| 23 | sample-23-economics-survey-17p.pdf | 17 | 生成 HTML | 4315 | 17 / 0 | 100.0% | [打开](../output/downloads-test/23.html) |
| 24 | sample-24-arxiv-2303.11366.pdf | 18 | 生成 HTML | 561 | 37 / 5 | 100.0% | [打开](../output/downloads-test/24.html) |
| 25 | sample-25-agents-whitepaper-42p.pdf | 42 | 生成 HTML | 398 | 28 / 14 | 100.0% | [打开](../output/downloads-test/25.html) |
| 26 | sample-26-thesis-49p.pdf | 49 | 图片预算超限 | — | — / — | — | — |
| 27 | sample-27-lecture-slides-50p.pdf | 50 | 生成 HTML | 125 | 47 / 0 | 100.0% | [打开](../output/downloads-test/27.html) |
| 28 | sample-28-chemistry-tables-62p.pdf | 62 | 格式错误 | — | — / — | — | — |
| 29 | sample-29-materials-thesis-77p.pdf | 77 | 生成 HTML | 1308 | 88 / 28 | 100.0% | [打开](../output/downloads-test/29.html) |
| 30 | sample-30-dissertation-101p.pdf | 101 | 生成 HTML | 2836 | 54 / 47 | 100.0% | [打开](../output/downloads-test/30.html) |
| 31 | sample-31-guidebook-104p.pdf | 104 | 图片预算超限 | — | — / — | — | — |
| 32 | sample-32-monograph-227p.pdf | 227 | 页数超限 | — | — / — | — | — |
| 33 | sample-33-technical-book-305p.pdf | 305 | 页数超限 | — | — / — | — | — |
| 34 | sample-34-scanned-textbook-704p.pdf | 704 | 页数超限 | — | — / — | — | — |

## 视觉对照

[打开本地对照页](../output/downloads-test/index.html)，可进入每份 HTML，并查看 03、04、05、06、21、25 的原页和 HTML 截图。原页使用 macOS PDFKit 渲染。

初始 Poppler 渲染缺少 Adobe-GB1 语言映射，部分中文未显示；已换用 PDFKit 重新渲染，未把该环境问题归因于转换器。

## 可复现证据与限制

- `output/downloads-test/inventory.json`：原始绝对路径、页数、大小和加密状态。
- `NN.result.json`、`NN.html`、`NN.content.json`：每份运行指标、HTML 和提取文本。
- `summary.json`：逐文件结果、基线比较和抽查意见。
- `batch-01.js` 至 `batch-06.js`：Playwright CLI 的 `run-code --filename` 批处理函数；对应 `.log` 保存执行输出。
- `rerun/`：11、16、28 的复测结果，均重复原错误。
- `visual-check.js`：打开代表性导出 HTML 并截取浏览器视口。HTML 截图是相关内容附近的视口，不是固定分页排版。
- 成功转换的单次观测耗时为 1.62–5.76 秒，中位数约 2.54 秒；包含每个 Worker 的初始化，未进行受控性能基准或手机内存测试。
- 单次 HTML 最大约 27.53 MiB。数字包含内嵌 PNG 和样式，图片原始清晰度和完整性尚未全面验收。
- pypdf 对 04、22、28 报解析错误；04 补充 PDFKit 文本基线。其余基线也不是人工标注的标准答案。
- 没有逐页人工审阅 472 页输出；没有 Capacitor 真机或打包 Electron 验收。
- 本轮仅新增测试输出和报告，未修改转换器实现，也未提交或推送。

当前 Rust WASM SHA-256：`3e95d77f12e2b58d142c185c2eca48ff0a7f35aeca87ee5920e1810f256b64d0`。
