> 2026-09-06 后续更新：容量、高清公式和结构修复的当前状态见 [顺序修复与验收](ordered-fixes.md)。下文保留早期构建和限制的历史记录。

# 纯 Rust WASM 实现与验收

后续 下载目录样本缺陷修复和最新构建验收见 [修复记录](pure-rust-fixes.md)。本文下方的测试数量、哈希和限制描述保留为最初实现批次的历史记录。

实现日期：2026-09-05。交付形式为 WASM 模块引入，目标环境按最新版浏览器/WebView设定。
本报告区分运行通过、内容质量和设备验收；生成 HTML 不等于全部验收通过。

## 交付与使用

- 核心：`crates/unweft`。对象读取 `lopdf 0.44.0`；内容流解析、图像与页面渲染 `hayro 0.7.1`；预定义 CMap `hayro-cmap 0.1.0`。
- 自研 Rust 文字状态解释、字宽/编码策略、原始证据、栏识别、图组、段落、保守图注关联与 HTML 序列化。
- 接口：`web/pure-converter.js`；声明：`web/pure-converter.d.ts`；独立演示：`web/pure.html`。
- 运行 `npm run build:rust` 和 `npm run dev`，访问 `/pure.html`。新链路无需执行 PDFium 初始化步骤。
- 打包 `pure-converter.js`、`pure-worker.js` 和 `pure-pkg/`；模块之间使用相对 URL。转换不请求远程字体或服务。
- `convertPdf(bytes, { password, signal, onProgress })` 返回 `html/pages/paragraphs/images/warnings/diagnostics/wasmMemoryBytes`。
- 进度区分初始化、逐页提取与重建、输出；取消终止 Worker。内存字段是完成时已分配的线性内存，不是浏览器进程峰值。

## 可审查的实现步骤

未初始化 Git，也未提交。新增模块与旧核心分离，通常以不超过 200 行的单一关注点步骤编写；格式化独立完成。
自动生成的编码表、锁文件和许可证数据独立存放，不与算法修改混合。

1. 固定旧源码/产物基线：`output/pure-rust-migration/baseline/manifest.json`。
2. 依赖、标准字体数据及许可：新 crate 清单与锁文件、`data/`、生成脚本。
3. 对象边界与内容流：`file_boundary`、`pdf_io`、`content`。
4. 字体/CMap/字宽：`font_cmap`、`fonts`、`font_widths`。
5. 文字状态、Form、图形和来源证据：`state`、`operations`、`extract`、`text`、`graphics`。
6. 行/栏/图组与语义：`lines`、`regions`、`figures`、`semantic`、`structure`。
7. 图片渲染、归一化、HTML、资源预算：`render`、`normalize`、`html`、`budgets`。
8. 逐页转换、WASM 包装、Worker 接口；原生与真实浏览器回归脚本。

## 正确性与资源边界

- 先保存字符码、Unicode 来源、基线、推进、样式及 PDF 对象来源；合段后保留来源行与输出文字片段。
- ToUnicode 优先；CID 使用已知 Adobe 字符集合映射。Identity-H 不视作 Unicode；不明确的编码保留替代字符并诊断。
- 标准字体度量由固定上游表生成；没有打包本机宋体。字体度量与真实字形边界并不等价。
- ActualText 保留原始字形证据。结构树仅在完整、无歧义覆盖页文字时用于排序；混合标签、图组或 Form 标签回退时明确诊断。
- 切片先聚合；复杂图组由纯 Rust CPU 渲染器输出 PNG。文本密集背景保留正文，并作为可展开的页面视觉参考输出。
- 相邻普通正文不会仅因靠近图注而被吸收。图注续行需要额外字号/对齐证据；不确定内容保留在正文并诊断。
- 跨页检查物理相邻页；空白页打断接续；页眉页码保留在 aside；句号不直接禁止合段；真实连字符不自动删除。
- 原型预算：64 MiB 输入、200 页、每流解压 16 MiB、每页 10 万字形、全篇 100 万字形、单图 3200 万像素、每页图片累计 6400 万像素、渲染画布约 400 万像素、128 图/页、500 图/文档、24 MiB PNG、48 MiB HTML。
- WASM 线性内存上限 512 MiB。此上限不等于手机可用内存保证，也不覆盖宿主 JS/图像解码/进程开销。

## 仍需独立验收的内容

竖排、ExtGState 指定字体、复杂标签/表格/公式语义、旋转文字阅读顺序、特殊字体内建编码仍有明确限制。
Hayro 的字体替代、混合/透明、挖空（knockout）等效果需要逐图检查；页面像素正确不能单独证明语义图组正确。
源 PDF 自带错误映射不会按上下文猜字修正；重叠视觉参考可能与正文重复。04 等历史文档仍需逐字/逐段核对。
扫描件无 OCR。iOS/Android 真机以及打包 Electron 尚未验证；本轮不把桌面浏览器结果当作这些证据。

## 可复现验证

```sh
npm run test:rust
cargo clippy --manifest-path crates/unweft/Cargo.toml --all-targets -- -D warnings
cargo build --manifest-path crates/unweft/Cargo.toml --release --locked
python3 scripts/validate-rust-corpus.py --output output/pure-rust-migration/final-native
```

浏览器冒烟：Playwright CLI 的 `run-code --filename scripts/browser-rust-smoke.js`。
全量浏览器脚本：配置 `PLAYWRIGHT_CLI` 为已安装 CLI 的 `playwright-cli.js` 路径，再运行
`node scripts/validate-rust-browser.mjs`。本机开发服务器须已启动。原 PDF 仅从本机读取。

代表页人工核对定义：`pure-rust-reviewed-cases.json`；08/24/25 留出文档不用于规则调参。
最终结果和构建哈希见 `output/pure-rust-migration/`；依赖审计记录 WASM 目标的实际解析图和构建脚本检查。

## 本轮结果

- Rust 测试 16 项通过；Clippy 全目标检查通过。
- 最终原生二进制对 34 份文件逐一运行：29 份输出 HTML，合计 553 页；26/31 超过 24 MiB PNG 输出预算，32–34 超过 200 页上限。
- 同一最终 WASM 在 macOS 无界面 Chrome 152.0.0.0 对 34 份文件逐一运行，成功/失败分类与原生逐项一致；所有输出 PNG 均在浏览器解码。成功文档完成时的 WASM 线性内存范围为 3.875–207.0625 MiB。
- 最终冒烟验证了输入所有权、样式/转义、PNG 解码、重复转换、三个进度阶段的取消、错误输入和独立 HTML 的离线图片显示。
- 03：原始 5,987 个切片保留后合为一个组合图，图中两面板、坐标轴与标签已人工对照；四行图注已关联，主要阅读锚点顺序通过。
- 03 的最终浏览器与原生 PNG 字节完全一致，图片 SHA-256 为 `5d5184ebf06b7e970d100cb0de419997c1ad4d2f3586680d0c32771a8b3a6b35`。
- 04/06/14 输出分别包含 2,686 / 8,570 / 8,725 个汉字，未出现 U+FFFD；这是提取证据，不是逐字正确率。04 与 14 仍有明显碎段，阶段 3 尚未整体通过。
- 11/16 的真实 WASM 转换、两次重复结果一致、处理中取消均已验证；完成时线性内存分别约 25.5 / 25.4 MiB，不等于进程峰值或手机安全阈值。
- 最终 WASM 为 6,419,154 字节；SHA-256：`6c9910b7fbc0ed64d1f73f919c0dea99f9bce068df51625780f30e61c73719fe`。
- 实际 WASM memory section 为初始 41 页、最大 8192 页（每页 64 KiB），核对上限为 512 MiB。
- `wasm32-unknown-unknown` 依赖图检查未发现 C/C++ 转换引擎、`cc`、`cmake` 或原生绑定库；上游构建脚本的外部命令用于 Rust 编译器探测和版本信息。锁文件记录各 registry 包校验值。
- 原生结果：`output/pure-rust-migration/validated-native/results.json`；浏览器结果及构建哈希：`output/pure-rust-migration/browser/results.json`、`build.json`；最终稳定性与图像复核：`final-acceptance.json`、`03-figure.png`。

可直接引入的打包产物：`output/pure-rust-migration/pdf2html-rust-wasm.zip`。
运行 `python3 scripts/package-rust.py` 可按当前构建重新打包。包内有逐文件 SHA-256 清单与第三方许可。
原型旧核心和两份旧 WASM 的 20 个相关文件哈希保持不变，固定基线的全部快照完整。
新入口没有 PDFium 回退；旧入口仍作为基线保留；默认 npm build/test 已切换到纯 Rust，尚未宣告完成生产替换或两端设备验收。
