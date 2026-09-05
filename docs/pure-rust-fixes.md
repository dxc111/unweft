# 纯 Rust 缺陷修复与验收

日期：2026-09-05。按“图片/编码 → 阅读顺序/段落 → 表格/图注/样式”实施；未提交代码。

当前结果：[可视化报告](../output/rust-fixes/index.html)；报告含原页、修复前和真实 WASM 输出的对照。

## 修改与回归

- 渲染读取与提取相同的已解密、已解析对象，修复 28 号生产者加密流在两个解析入口中表现不一致造成的全白图。
- 字体增加 Type1 内建编码、Adobe Dingbats、嵌入 TrueType cmap 和原始轮廓回退。ToUnicode 仍优先；不按上下文猜字。14/24 中不可恢复的 Unicode 用 SVG 字形及诊断明确标记。
- 旋转文字独立排序；隐藏 OCR 层使用行级度量，识别重复的布局标记并保留原始字符。正文按可读字号重排，修复首字下沉接续、脚注标记、极小空格与上下标。
- 依据表格线、行和列边界输出 table 单元格；修复多行表头、24 号完整图注、25 号对照单元格，以及重复装饰标题和项目列表。
- 算法、字体数据/许可证、测试、格式化分步修改。新增诊断探针已移至 output/rust-fixes/probe-sources，不进入发布库。

- 30 项 Rust 测试通过；Clippy 全目标、fmt 检查通过；内容回归门槛 20/20 通过。
- 34 份输入逐一原生及 WASM 运行：29 份输出、553 页。26/31 仍超过 24 MiB PNG；32/33/34 仍超过 200 页。
- 1080 张 PNG 完成像素检查，0 张全白；29 份 HTML 去除 PNG 数据后与原生完全一致。输入文件哈希不变。
- 最新交互与窄屏结果见 output/rust-fixes/integration-check.json；这不是手机或打包应用验收。

- 26/31 初次受 120 秒测试超时中断；同一 WASM 延长至 300 秒重试后，均实际触发 24 MiB PNG 限制。原始与重试结果保存在 output/rust-fixes/browser/retries.json。

## 代表页

- **03 / 第 1 页**：首字下沉与下一行正文接续；分栏顺序保留。
- **04 / 第 1 页**：OCR 碎段和孤立字显著减少；仍有局部碎段、错序，以及源 OCR 层的漏字、错字。
- **06 / 第 1 页**：标题与脚注星号附着，长段落接续。
- **08 / 第 1 页**：arXiv 侧栏放入 aside，摘要不再被旋转文字穿插；跨行标题仍分块，作者与机构信息有合段。
- **14 / 第 1 页**：IPO、M&A、年份以原始字体轮廓显示；这些字形没有可靠 Unicode，无法保证搜索复制。
- **21 / 第 3 页**：重复标题条折叠为参考图；正文、列表和字号恢复可读。图中标签仍可能与正文重复。
- **23 / 第 1 页**：重复 OCR 分隔符归一化，作者顺序、中英文摘要和字号改善。来源中识错的作者标记、单词仍保留。
- **24 / 第 3 页**：图注完整；两张对比表的行列与勾叉恢复，图内文字由 PNG 保留。
- **25 / 第 8 页**：Models / Agents 两列、五行；长单元格内容保持对应。
- **28 / 第 10 页**：晶体图恢复；表格基本行列、数值和小字号化学式保留。分组表头被并入 b 列，跨行类别仍未合并，表格语义只部分恢复。

## 验收边界

原始 OCR 中的错字、漏字、作者上标和特殊符号不能由排版算法保证纠正。没有加入 OCR 模型或远程服务。原始证据及可展开页面参考保留。

轮廓回退恢复显示，不等于 Unicode 恢复。复杂无框表格、合并单元格、公式语义和其他页仍需人工核验。08/24/25 已用于本轮修复回归，不再作为独立留出集。

已知未关闭项：04 局部碎段与错序；08 跨行标题及作者信息分组；21 部分图中标签重复；28 分组表头与跨行类别。内容回归门槛通过不代表这些剩余缺陷通过验收。

## 构建与复现

WASM：6,665,269 字节；SHA-256 `094620eacecba5ff5aa9677ea1479a4d33781e492aec803dbecb35a58b65ea69`。

```sh
npm run build:rust
python3 scripts/validate-rust-corpus.py --inventory output/downloads-rust-acceptance/inventory.json --output output/rust-fixes/native
RUST_BROWSER_TIMEOUT_MS=300000 node scripts/validate-rust-browser.mjs output/downloads-rust-acceptance/inventory.json '' output/rust-fixes/browser
python3 scripts/check-rust-regressions.py --input-dir output/rust-fixes/native --output output/rust-fixes/checks
python3 scripts/audit-rust-results.py
python3 scripts/package-rust.py
```

浏览器脚本需本机 4173 服务与 PLAYWRIGHT_CLI 环境变量；Python 图片审计需 Pillow。WASM 包位于 output/pure-rust-migration/pdf2html-rust-wasm.zip，含许可证与逐文件哈希。
