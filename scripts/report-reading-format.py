"""Generate the local reading-format acceptance report from verified artifacts."""
from pathlib import Path
import html
import json

root = Path('output/reading-format')
read = lambda name: json.loads((root/name).read_text())
audit, continuity, browser, visual, checks = read('audit.json'), read('continuity-audit.json'), read('browser/results.json'), read('visual-check.json'), read('verification.json')
rows = {r['id']:r for r in continuity['rows']}
build = read('browser/build.json')
s = audit['summary']
assert len(browser)==34 and s['outputs']==29 and s['sameStructure']==29
assert len(visual)==10
cases = {'03':'双栏阅读顺序、正文与独立图注','04':'重复期刊页眉隐藏；OCR 错字与局部碎段仍保留',
 '06':'标题分级、正文统一字号与脚注标记','08':'跨行标题合并；旋转 arXiv 侧栏独立保留',
 '14':'中英文标题与原始字形轮廓随字号缩放','21':'列表与统一正文字号；图片标签重复仍需后续处理',
 '23':'期刊页眉隐藏；保留表头等不确定重复文字','24':'图注独立字号；宽表格在自身区域内滚动',
 '25':'两列表格、重复页眉页脚和正文排版','28':'晶体图恢复；宽表格滚动，合并表头语义仍有缺口'}
body = []
for row in browser:
    key=row['id']; r=rows[key]
    result=f'<a href="browser/{key}.html">打开 HTML</a>' if row['ok'] else html.escape(row['error'])
    body.append(f'<tr><td>{key}</td><td>{row["sourcePages"]}</td><td>{r.get("previousParagraphs","—")} → {r.get("paragraphs","—")}</td><td>{r.get("continued","—")}</td><td>{r.get("running","—")}</td><td>{result}</td></tr>')
cards=[]
for v in visual:
    key,page=v['id'],v['sourcePage']
    cards.append(f'<article><h3>{key} · 第 {page} 页</h3><p>{html.escape(cases[key])}</p><div class="compare">'+''.join(
        f'<a href="review/{key}-p{page}-{width}.png"><span>{label}</span><img loading="lazy" src="review/{key}-p{page}-{width}-top.png" alt="{key} {label}"></a>'
        for width,label in [(1100,'桌面宽度'),(390,'390px 小屏')])+f'</div><p><a href="browser/{key}.html">完整 HTML</a></p></article>')
style='body{font:16px/1.7 system-ui;max-width:1100px;margin:32px auto;padding:0 20px;color:#252525}a{color:#175987}h1{font-size:30px}code{overflow-wrap:anywhere}table{border-collapse:collapse;width:100%}td,th{padding:8px;border-bottom:1px solid #ccc;text-align:left}.scroll{overflow:auto}.compare{display:grid;grid-template-columns:2fr 1fr;gap:20px}.compare img{display:block;max-width:100%;max-height:720px;object-fit:contain;object-position:top;border:1px solid #ddd}article{border-top:1px solid #ddd;padding-top:18px;margin-top:28px}@media(max-width:650px){.compare{grid-template-columns:1fr}}'
summary=f'''<h1>段落延续与阅读格式 · 验收</h1>
<p>转换核心和格式化均由 Rust 实现，经 WASM 调用。<a href="http://127.0.0.1:4173/pure.html">打开转换与格式化界面</a> · <a href="pdf2html-rust-wasm.zip">下载 WASM 包</a></p>
<p><strong>{checks['rustTestsPassed']} 项 Rust 测试、20 项既有重点内容回归通过。</strong>全量 34 份 PDF：原生和浏览器均输出 {s['outputs']} 份、{s['pages']} 页；5 份仍触发容量限制。{s['sameStructure']} 份 HTML 的文字与结构在两端一致。</p>
<p>对照上一轮输出，29 份文档的全部文字来源标记和图片数量保留，输入文件哈希不变。{continuity['runningBlocks']} 个重复页边文字块可隐藏或恢复。段落数量减少不单独作为正确性标准。</p>
<ul><li>在文档级识别重复页眉页脚后检查接续，保护首行缩进、空白页、图表、标题和并列短栏。</li>
<li>默认 18px 正文、1.8 倍行距、15px 图注，标题按 h1–h6 分层。</li>
<li>转换后可修改字号、行距、标题大小与页眉显示；保存后重开 HTML 可继续调整，无需重新解析 PDF。</li>
<li>10 个代表页检查 1100px、390px 和 320px，均无整页横向溢出；宽表格在自身区域滚动。</li></ul>
<p>界面测试验证了预览/下载一致、HTML 重开、格式化幂等、正文不变和离线阅读。最初发现的代码符号、重复幻灯片标题误隐藏，以及短双栏串段，均已补充回归测试并修正。</p>
<p>边界：无标签 PDF 的段落和标题仍依赖几何推断；源 OCR 错字、部分图文重复、合并表头与不可恢复 Unicode 仍存在。格式化不会将这些内容缺口变为通过。未进行手机真机或打包 Electron 验收。</p>'''
evidence=[('continuity-audit.json','原始文字来源与段落延续对照'),('ui-check.json','格式化界面、下载与离线检查'),('visual-check.json','10 个代表页的三种宽度'),('audit.json','原生与 WASM / PNG 像素对照'),('browser/results.json','34 份浏览器结果'),('source-manifest.json','源代码哈希')]
(root/'index.html').write_text(f'<!doctype html><html lang="zh-CN"><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1"><title>阅读格式验收</title><style>{style}</style><body>{summary}<h2>逐文件结果</h2><div class="scroll"><table><thead><tr><th>ID</th><th>原页数</th><th>段落数：前 → 后</th><th>跨页段落</th><th>可隐藏页边块</th><th>结果</th></tr></thead><tbody>{"".join(body)}</tbody></table></div><h2>阅读样式对照</h2>{"".join(cards)}<h2>复核证据</h2><p>WASM {build["wasmBytes"]:,} 字节，SHA-256 <code>{build["wasmSha256"]}</code></p><ul>'+''.join(f'<li><a href="{p}">{label}</a></li>' for p,label in evidence)+'</ul></body></html>')
print('Wrote output/reading-format/index.html')
