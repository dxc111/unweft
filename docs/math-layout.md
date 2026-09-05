# 公式保护与阅读排版

日期：2026-09-05。基于[公式处理调研](math-layout-research.md)实施，转换、检测和 HTML 输出均在 Rust 中完成，通过同一 WASM 模块使用。

## 本次实现

1. 带式号的独立公式作为完整区域输出，保留分段条件、分式、上下限、矩阵行列和式号的原位置。公式不再参与普通正文或标题的合并，也不按重复页眉隐藏。
2. 行内分式、求和/连乘及部分带字母上下标的表达式作为段落中的整体对象。沿用原页分栏，并在公式附近修复因双栏基线错位产生的句子碎段。普通数字上下标继续使用可选择的 `sup/sub`。
3. 提取嵌入字体的字形轮廓范围，按字体字符缓存，供公式裁剪使用；原始排版证据中的字体度量框仍保留。图组排除范围使用绘制区域，避免扩展图标签时误吞相邻公式的分母。
4. 原式由 Rust 渲染为 PNG。缺少嵌入中文字体时，已验证的中文字符由 Rust 输出为 SVG 定位文字，叠加到原式上；不下载字体。浏览器使用本机中文字形，因此字体外观可能与原件不同。
5. 公式整体随正文字号等比缩放，独立公式和较长行内对象在自身区域内横向滚动。`formatHtml` 只更换阅读样式，公式资源、比例、来源和段落结构保持不变，保存的 HTML 可离线阅读。

HTML 的 `.math-image` 可以是 `img` 或 `svg`；`data-math-page` 和 `data-math-rect` 保留原页及 PDF 坐标。JSON 数学片段保留原始字形/来源索引、基线和中文覆盖文字，便于追溯。`span.text` 是原始提取顺序，不是恢复后的 LaTeX。

## 可独立检查的变更

| 关注点 | 文件 |
|---|---|
| 字形范围与字体是否嵌入 | `glyph_outline.rs`、`font_outlines.rs`、`fonts.rs`、`text.rs`、`model.rs` |
| 独立公式与行内区域识别 | `math_display.rs`、`math_inline.rs` |
| 来源保留、段落锚点、列边界 | `math.rs`、`lines.rs`、`semantic.rs` |
| 图标签与公式区域隔离 | `figures.rs` |
| 原式资源及阅读样式 | `render.rs`、`math_html.rs`、`html.rs`、`reading.css`、`conversion.rs`、`document_layout.rs` |
| 合成回归与实际 PDF 归属检查 | `tests/math.rs`、`scripts/audit-math-geometry.py` |

以上 Rust 文件位于 `crates/unweft/src/`。修复前源码和 WASM 备份保存在 `output/math-layout/baseline/`，未提交代码。

## 验收方法

- 合成 PDF 覆盖分段式、嵌套分式、相邻式号、矩阵、行内分式、行内下标、中文条件，以及代码、编号、单位负例。
- 下载目录中的 LDPC、台风风浪、GNNSched 三篇论文分别验证分段式、嵌套分式和求和/根号；另用代码、列表及表格文档检查误判。
- 固定 9 个原 PDF 选区比对全部字符归属，检查公式与正文重复占用，并验证两个行内连乘表达式仍在同一段落。
- 分别运行原生 CLI 和真实浏览器 WASM，比对文字/结构、PNG 像素和原文件哈希；通过截图核对最终显示，不能只看 JSON 中存在字符。
- 浏览器检查 1100/390/320px，公式末端可滚动到达、页面不横溢、18→24px 等比缩放、下载与预览一致、重复格式化及离线打开。

最新机器结果和截图保存在 `output/math-layout/`；本地报告为 `output/math-layout/index.html`。

本轮结果：52 项 Rust 测试、Clippy 和 20 项既有内容回归通过。原生与真实浏览器均测试 34 份 PDF，成功 29 份、553 页；26/31 仍超过 24 MiB PNG 预算，32/33/34 仍超过 200 页限制。29 份输出的文字/结构一致，1,279 张 PNG 没有全白图。对照上一轮，非空白字符来源全部保留，没有重复来源。

三篇论文的 9 个原式选区及行内连乘句子通过归属检查；6 个代表页通过 1100/390/320px 浏览器检查。18→24px 等比缩放、下载与预览一致、格式化幂等和离线读取通过。截图中核对了式 (15) 的中文“其他”，不能仅凭 JSON 包含字符判定可见。

WASM 为 6,799,209 字节，SHA-256：`b57824f514204e3011bc1cda57e28138499c0a163c26c248507b890bfa173cb2`。模块包为 `output/math-layout/pdf2html-rust-wasm.zip`，包内清单与当前构建哈希一致。

```sh
cargo test --manifest-path crates/unweft/Cargo.toml --locked --offline
cargo clippy --manifest-path crates/unweft/Cargo.toml --locked --offline --all-targets -- -D warnings
cargo run --manifest-path crates/unweft/Cargo.toml --example math_probe -- INPUT.pdf layout.json evidence.json
python3 scripts/audit-math-geometry.py --root output/math-layout/geometry
```

## 当前边界

本次保护原式外观，没有从任意 PDF 识别 LaTeX/MathML。图片形式的公式不能像数学源码一样编辑、搜索内部符号或供屏幕阅读器完整朗读。未编号的复杂多行公式、扫描件和表格内部公式仍不能保证识别；复杂图表、算法代码及普通段落的既有重排缺口仍需独立处理。

有公式的页面提高渲染采样，但保留原来的 400 万像素画布、500 张图片、24 MiB PNG 和 48 MiB HTML 预算。超过限制仍明确失败，不通过扩大预算掩盖问题。

旧版 HTML 缺少公式区域坐标，需要重新转换 PDF 才能获得公式保护；仅再次格式化旧 HTML 无法恢复已拆散的公式。未进行手机真机或打包 Electron 验收。
