"""将已构建的独立 WASM 接入资源打包。"""
from pathlib import Path
import hashlib
import json
import zipfile

root = Path(__file__).resolve().parents[1]
output = root / 'output/unweft'
output.mkdir(parents=True, exist_ok=True)
files = [root / 'web' / name for name in ['pure-converter.js', 'pure-converter.d.ts', 'pure-worker.js']]
files += [p for p in (root / 'web/pure-pkg').iterdir() if p.suffix in ['.js', '.wasm', '.ts'] or p.name == 'THIRD_PARTY_NOTICES.txt']
manifest = {str(p.relative_to(root / 'web')): hashlib.sha256(p.read_bytes()).hexdigest() for p in files}
with zipfile.ZipFile(output / 'unweft-wasm.zip', 'w', zipfile.ZIP_DEFLATED) as archive:
    for path in files:
        archive.write(path, str(path.relative_to(root / 'web')))
    archive.writestr('manifest.json', json.dumps(manifest, indent=2)+'\n')
    archive.writestr('README.md', '''# Unweft

解开页面，舒展文脉。
基于 Rust 和 WebAssembly，在本地将 PDF 转换为可重排的 HTML。

通过应用的本地资源源站提供这些文件，并保留相对路径。
Worker 必须能够加载 JavaScript 模块和 application/wasm 资源。

```js
import { convertPdf, formatHtml } from './pure-converter.js';
async function convertFile(file) {
  const result = await convertPdf(new Uint8Array(await file.arrayBuffer()));
  return formatHtml(result.html, { fontSize: 20, lineHeight: 1.8, hideRunning: true });
}
```

这是实验性的语义转换器，使用时请检查警告和诊断信息。
默认阅读格式：正文 18px、行距 1.8、图注 15px，以及 h1–h6 标题样式。
可选参数：fontSize 12–28px、lineHeight 1.2–2.4、captionFontSize 10–24px、
headingScale 0.75–1.5、contentWidth 320–1200px、normalizeBodyFont 和 hideRunning。
formatHtml 仅接受带 rust-reading-v1 标记的转换输出；
它替换阅读 CSS，同时保留正文、图片和原始字形。
此接口不用于清洗任意 HTML。设置 hideRunning:false 可恢复显示
已识别的页眉页脚。保存的 HTML 可离线阅读。
检测到的公式完整渲染为高清 PNG，包括未嵌入字体的中文条件。
默认在 28px 正文字号下达到 3 倍像素密度，mathPixelRatio 可设 1–6。
离线回退使用随 WASM 分发的 Noto Sans CJK，来源和许可见第三方声明。
公式内容统一缩放，并在自身区域内滚动。
不识别 LaTeX/MathML；旧 HTML 需要重新转换 PDF，才能获得公式保护。
复杂段落重建、字体和插图仍需人工检查。
不提供 OCR。不设固定页数或全文字形/图片数量上限。
limits 集中配置输入、PNG、HTML 与像素预算，字段见 pure-converter.d.ts。
默认输入 128 MiB、PNG 256 MiB、HTML 512 MiB；单图与解压保护仍生效。
formatHtml 的第三个参数也接受 { limits }。资源预算不是峰值内存保证。
每次转换独立创建并终止 Worker，不回退到 PDFium，也不调用远程服务。
''')
print(output / 'unweft-wasm.zip')
