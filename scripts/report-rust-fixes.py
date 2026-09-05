"""Build the local, evidence-linked repair report after native/WASM acceptance."""
from pathlib import Path
import json
import html

root = Path('output/rust-fixes')
read = lambda p: json.loads((root/p).read_text())
audit = read('audit.json')
results = read('browser/results.json')
reviews = read('review-notes.json')
build = read('browser/build.json')
checks = [read(str(p.relative_to(root))) for p in sorted((root/'checks').glob('*-checks.json'))]
passed = sum(v for row in checks for v in row['checks'].values())
total = sum(len(row['checks']) for row in checks)
metrics = {r['id']:r for r in audit['rows']}
escape = html.escape
rows = []
for row in results:
    key = row['id']
    m = metrics[key]
    target = f'<a href="browser/{key}.html" target="_blank">打开 HTML</a>' if row['ok'] else escape(row.get('error',row.get('harnessError','失败')))
    rows.append(f'<tr><td>{key}</td><td>{row["sourcePages"]}</td><td>{"已输出" if row["ok"] else "受限"}</td><td>{m.get("paragraphs","—")}</td><td>{m.get("singleCharacterParagraphs","—")}</td><td>{m.get("tables","—")}</td><td>{m.get("images","—")}</td><td>{target}</td></tr>')
cards = []
for r in reviews:
    key, page = r['id'],r['page']
    source = f'../downloads-rust-acceptance/source/{key}-p{page}{"-quartz" if key in ["06","14"] else ""}.png'
    before = f'../downloads-rust-acceptance/review/{key}-p{page}-top.png'
    after = f'review/{key}-p{page}-top.png'
    cards.append(f'<article id="case-{key}"><h3>{key} · 第 {page} 页</h3><p>{escape(r["finding"])}</p><div class="compare">'+''.join(
        f'<a href="{url}" target="_blank"><span>{label}</span><img loading="lazy" src="{url}" alt="{key} {label}"></a>'
        for label,url in [('原 PDF',source),('修复前',before),('当前 WASM',after)])+f'</div><p><a href="browser/{key}.html" target="_blank">完整 HTML</a> · <a href="review/{key}-p{page}.png" target="_blank">完整页截图</a></p></article>')
s = audit['summary']
style = 'body{font:15px/1.7 system-ui;max-width:1500px;margin:32px auto;padding:0 24px;color:#222}a{color:#145c94}h1{font-size:28px}table{border-collapse:collapse;width:100%}td,th{padding:8px;border-bottom:1px solid #ddd;text-align:left}th{background:#f4f5f6}.scroll{overflow:auto}.compare{display:grid;grid-template-columns:repeat(3,1fr);gap:20px}.compare img{display:block;width:100%;max-height:620px;object-fit:contain;object-position:top;border:1px solid #ddd}article{border-top:1px solid #ccc;margin-top:28px;padding-top:16px}code{overflow-wrap:anywhere}@media(max-width:750px){.compare{grid-template-columns:1fr}}'
intro = f'''<h1>纯 Rust WASM · 缺陷修复验收</h1>
<p><strong>重点缺陷回归 {passed}/{total} 通过；全量内容尚未逐页人工验收。</strong></p>
<p>34 份 PDF，共 1,942 页。原生和真实浏览器输出 {s['outputs']} 份 HTML、{s['pages']} 页；其余 5 份仍触发原型资源限制。30 项 Rust 测试及 Clippy 通过。</p>
<p>{s['images']} 张 PNG 完成像素检查，全白图 {s['allWhiteImages']} 张。28 号原先 102 张全白图的问题已修复。{s['sameStructure']} 份原生/WASM HTML 去除 PNG 数据后相同，{s['exactHtml']} 份整文件字节相同。</p>
<p>重要边界：无可靠 Unicode 的字体以原始轮廓显示，不能保证搜索复制；没有新增 OCR 引擎，源 OCR 错字仍保留；复杂合并单元格、公式和图中标签仍需核对。iOS/Android 真机与打包 Electron 未验收。</p>
<p>已知剩余缺陷：04 局部碎段与错序；08 跨行标题和作者信息分组；21 部分图中标签重复；28 分组表头与跨行类别。下方逐页记录区分已修复与尚未关闭的内容。</p>
<p>人工对照覆盖下列 10 个代表页。08/24/25 现在是缺陷回归样本，不再视为未见样本。旧验收记录保留在 <a href="../downloads-rust-acceptance/index.html">修复前报告</a>。</p>'''
links = '<ul>'+''.join(f'<li><a href="{p}">{label}</a></li>' for p,label in [
    ('browser/results.json','34 份浏览器结果'),('audit.json','输入哈希、原生对照和 PNG 像素检查'),
    ('integration-check.json','重复、取消恢复、输入完整、离线与窄屏'),('mobile-tables.json','390px 表格检查'),
    ('browser/retries.json','26/31 测试超时与延长时间后的实际结果'),('source-manifest.json','源代码 SHA-256'),
    ('../pure-rust-migration/pdf2html-rust-wasm.zip','可引入的 WASM 包')])+'</ul>'
(root/'index.html').write_text(f'<!doctype html><html lang="zh-CN"><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1"><title>纯 Rust 修复验收</title><style>{style}</style><body>{intro}<h2>逐文件运行</h2><div class="scroll"><table><thead><tr><th>ID</th><th>原页数</th><th>运行</th><th>段落</th><th>单字段落</th><th>表格</th><th>PNG</th><th>结果</th></tr></thead><tbody>{"".join(rows)}</tbody></table></div><h2>原页、修复前和当前结果</h2>{"".join(cards)}<h2>可复核证据</h2><p>WASM：{build["wasmBytes"]:,} 字节，SHA-256：<code>{build["wasmSha256"]}</code></p>{links}</body></html>')
md = ['# 纯 Rust 缺陷修复与验收','', '日期：2026-09-05。按“图片/编码 → 阅读顺序/段落 → 表格/图注/样式”实施；未提交代码。', '',
      '当前结果：[可视化报告](../output/rust-fixes/index.html)；报告含原页、修复前和真实 WASM 输出的对照。', '',
      '## 修改与回归', '',
      '- 渲染读取与提取相同的已解密、已解析对象，修复 28 号生产者加密流在两个解析入口中表现不一致造成的全白图。',
      '- 字体增加 Type1 内建编码、Adobe Dingbats、嵌入 TrueType cmap 和原始轮廓回退。ToUnicode 仍优先；不按上下文猜字。14/24 中不可恢复的 Unicode 用 SVG 字形及诊断明确标记。',
      '- 旋转文字独立排序；隐藏 OCR 层使用行级度量，识别重复的布局标记并保留原始字符。正文按可读字号重排，修复首字下沉接续、脚注标记、极小空格与上下标。',
      '- 依据表格线、行和列边界输出 table 单元格；修复多行表头、24 号完整图注、25 号对照单元格，以及重复装饰标题和项目列表。',
      '- 算法、字体数据/许可证、测试、格式化分步修改。新增诊断探针已移至 output/rust-fixes/probe-sources，不进入发布库。', '',
      f'- 30 项 Rust 测试通过；Clippy 全目标、fmt 检查通过；内容回归门槛 {passed}/{total} 通过。',
      f'- 34 份输入逐一原生及 WASM 运行：{s["outputs"]} 份输出、{s["pages"]} 页。26/31 仍超过 24 MiB PNG；32/33/34 仍超过 200 页。',
      f'- {s["images"]} 张 PNG 完成像素检查，{s["allWhiteImages"]} 张全白；{s["sameStructure"]} 份 HTML 去除 PNG 数据后与原生完全一致。输入文件哈希不变。',
      '- 最新交互与窄屏结果见 output/rust-fixes/integration-check.json；这不是手机或打包应用验收。', '',
      '- 26/31 初次受 120 秒测试超时中断；同一 WASM 延长至 300 秒重试后，均实际触发 24 MiB PNG 限制。原始与重试结果保存在 output/rust-fixes/browser/retries.json。', '',
      '## 代表页', '', *[f'- **{r["id"]} / 第 {r["page"]} 页**：{r["finding"]}' for r in reviews], '',
      '## 验收边界', '',
      '原始 OCR 中的错字、漏字、作者上标和特殊符号不能由排版算法保证纠正。没有加入 OCR 模型或远程服务。原始证据及可展开页面参考保留。', '',
      '轮廓回退恢复显示，不等于 Unicode 恢复。复杂无框表格、合并单元格、公式语义和其他页仍需人工核验。08/24/25 已用于本轮修复回归，不再作为独立留出集。', '',
      '已知未关闭项：04 局部碎段与错序；08 跨行标题及作者信息分组；21 部分图中标签重复；28 分组表头与跨行类别。内容回归门槛通过不代表这些剩余缺陷通过验收。', '',
      '## 构建与复现', '',f'WASM：{build["wasmBytes"]:,} 字节；SHA-256 `{build["wasmSha256"]}`。', '',
      '```sh','npm run build:rust','python3 scripts/validate-rust-corpus.py --inventory output/downloads-rust-acceptance/inventory.json --output output/rust-fixes/native',
      "RUST_BROWSER_TIMEOUT_MS=300000 node scripts/validate-rust-browser.mjs output/downloads-rust-acceptance/inventory.json '' output/rust-fixes/browser",
      'python3 scripts/check-rust-regressions.py --input-dir output/rust-fixes/native --output output/rust-fixes/checks',
      'python3 scripts/audit-rust-results.py','python3 scripts/package-rust.py','```','',
      '浏览器脚本需本机 4173 服务与 PLAYWRIGHT_CLI 环境变量；Python 图片审计需 Pillow。WASM 包位于 output/pure-rust-migration/pdf2html-rust-wasm.zip，含许可证与逐文件哈希。']
Path('docs/pure-rust-fixes.md').write_text('\n'.join(md)+'\n')
print('Wrote repair report and docs/pure-rust-fixes.md')
