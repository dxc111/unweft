# WASM 原型验证

本地验证日期：2026-09-04。本文记录源码、构建和 Chromium 浏览器证据，不代表已经确认与打包后的 Electron 或 Capacitor 真机兼容。

## 构建与源码检查

- `cargo test --offline --locked`：12 项通过，0 项失败。
- `cargo clippy --target wasm32-unknown-unknown --offline --locked -- -D warnings`：通过。
- `cargo fmt -- --check`：通过。
- 对 `web/app.js`、`web/converter.js`、`web/worker.js` 执行 `node --check`：通过。
- `wasm-pack build --target no-modules --out-dir web/pkg --release -- --locked --offline`：通过。
- 工具链：Rust 1.93.1、wasm-pack 0.12.1、Node.js 22.21.1。

| 产物 | 字节数 | SHA-256 |
| --- | ---: | --- |
| `web/pkg/pdf2html_core_bg.wasm` | 2,182,188 | `3e95d77f12e2b58d142c185c2eca48ff0a7f35aeca87ee5920e1810f256b64d0` |
| `web/vendor/pdfium.wasm` | 5,218,943 | `f3fe52ae7f150e912a8379ec4478cac9c11b4135dc56fdc039b0ff885f1c0981` |

两个未压缩的 WASM 文件合计约 7.06 MiB，不含 JavaScript 加载文件。Rust 模块在本地编译；PDFium 使用 README 所述的固定版本上游二进制，并已校验哈希。

## 真实浏览器验收

在 Chromium 中使用最终 WASM 文件，对本地应用执行了 `scripts/browser-smoke.js`。脚本通过 Playwright CLI 的 `run-code --filename` 调用，不属于 `@playwright/test` 测试套件。

| 输入 / 场景 | 结果 |
| --- | --- |
| 两页的 `sample.pdf` | 6 个正文段落、2 张 PNG 图片、2 条关联图注 |
| 带样式的折行文字 | 合并为一个段落，保留粗体、斜体和颜色 |
| 跨页接续 | 合并为一个段落，起始页为 1、结束页为 2 |
| 通栏标题下的双栏文字 | 左栏段落位于右栏段落之前 |
| 嵌入的栅格图片 | PNG 解码尺寸为 320 × 192；采样 RGBA 为 `[30,150,110,255]` |
| 矢量矩形 | PNG 解码尺寸为 320 × 140；采样 RGBA 为 `[51,140,204,255]` |
| `unicode.pdf` | PDFium 实际解码后输出单个段落：`中文段落跨行继续。` |
| `rotated.pdf` | 图像裁剪方向与旋转后的页面一致 |
| `backgrounds.pdf` | 矢量面板和整页栅格背景上的正文均保持可见、连续 |
| 重复的小字号页边文字 | 全部四行均保留在独立的页边内容区域 |
| PDF 文字中的字面量 `<script>` | 文字已转义，不产生可执行脚本元素 |
| 无效 PDF 字节 | 拒绝转换并返回错误 |
| 进度回调期间取消 | 以 `AbortError` 拒绝转换 |
| 调用方输入缓冲区 | 向 Worker 传递数据后仍然可用 |
| 重复转换 | HTML 输出完全一致 |
| 进度 | 共两次逐页提取事件，结束时为第 2 页/共 2 页 |
| 界面下载 | 保存到 `output/sample-converted.html` |

随后在 Chromium 离线时，通过 `file:` URL 直接打开下载的 HTML。六个段落和两张内嵌图片均正常加载，文档中没有脚本。截图：`output/playwright/converter.png`。

## 证据边界

- 合成样本仅覆盖选定行为，不代表真实 PDF 样本集的基准测试。
- 尚未在 iOS/Android 真机 WebView 或打包后的 Electron 中验证。
- 尚未测量移动端峰值内存或大文档性能。
- 图片来自渲染后的页面区域裁剪，不能无损恢复原始图片字节。
- 段落、标题和图注采用几何启发式规则。复杂表格、公式、子图、文字方向及无标签文档的阅读顺序仍未完整支持。
- 重叠文字在阅读流中保持可选择，也可能出现在渲染图片内。尚未实现按语义识别图表标签的分类器。
- 不提供 OCR；扫描页有视觉输出，但不会产生新识别的文字。
- 批注内容不单独导出，检测到批注时会报告。
- API 支持密码输入，但浏览器样本尚未覆盖加密文件。

本轮审查促成了页边内容保留、通栏阅读顺序修复、资源预算约束，以及移除仅按包含关系隐藏文字的逻辑。尚未初始化 Git 仓库，也未提交、推送或发布。
