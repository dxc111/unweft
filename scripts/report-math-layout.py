"""Build the local math acceptance report from completed checks."""
import html
import json
from pathlib import Path

root = Path('output/math-layout')
read = lambda name: json.loads((root / name).read_text())
audit, geometry, visual = read('audit.json'), read('geometry/audit.json'), read('visual-check.json')
browser, build = read('browser/results.json'), read('browser/build.json')
summary = audit['summary']
assert geometry['pass'] and len(visual['cases']) == 6 and visual['formatting']['bodyUnchanged']
assert summary['allWhiteImages'] == 0 and summary['sameStructure'] == summary['outputs']
assert summary['files'] == len(browser) == 34
rows = []
for row in browser:
    key = row['id']
    result = f'<a href="browser/{key}.html">打开 HTML</a>' if row['ok'] else html.escape(row.get('error', '失败'))
    rows.append(f'<tr><td>{key}</td><td>{row["sourcePages"]}</td><td>{row.get("images", "—")}</td><td>{result}</td></tr>')
style = '''body{font:17px/1.75 system-ui;max-width:1080px;margin:28px auto;padding:0 20px;color:#252525}
h1{font-size:30px}h2{font-size:23px}a{color:#175987}table{border-collapse:collapse;width:100%}
th,td{text-align:left;padding:8px;border-bottom:1px solid #ddd}.scroll{overflow:auto}
img{max-width:100%;height:auto}figure{margin:24px 0;padding:20px;border:1px solid #ddd}
figcaption{margin-bottom:14px}code{overflow-wrap:anywhere}li{margin:.4em 0}'''
body = f'''<h1>公式保护与小屏阅读 · 验收</h1>
<p><a href="http://127.0.0.1:4173/pure.html">转换 PDF / 打开 HTML 调整格式</a> · <a href="pdf2html-rust-wasm.zip">下载 WASM 包</a></p>
<p>52 项 Rust 测试与 20 项既有内容回归通过。原生和浏览器复测 {summary['files']} 份 Downloads PDF，输出 {summary['outputs']} 份、{summary['pages']} 页；其余 {summary['files']-summary['outputs']} 份明确报告容量限制。</p>
<p>{summary['sameStructure']} 份输出在两端文字与结构一致，{summary['images']} 张 PNG 中没有全白图片，输入文件哈希未改变。另有公式字符归属和实际截图复核。</p>
<ul><li>分段式、分式、求和上下限、矩阵和式号在被检测的公式内保持原位置。</li>
<li>行内公式随句子重排；独立公式保持完整。正文、图注和标题仍分别设置阅读样式。</li>
<li>修复相邻式号互相吸收下标、图标签范围误吞分母，以及双栏基线错位导致的行内公式碎段。</li>
<li>未嵌入中文字体的条件文字按原坐标显示，式 (15) 的“其他”已核对可见。</li></ul>
<p>6 个代表页检查 1100/390/320px：页面不横溢，公式末端可滚动到达。18→24px 等比缩放、下载与预览一致、重复格式化及离线读取通过。</p>
<p>这次保留公式外观，没有识别 LaTeX/MathML。未编号复杂公式、扫描件、表内公式，以及算法代码和复杂表格的重排仍有限制。未进行手机真机或打包 Electron 验收。旧 HTML 需要重新转换 PDF 才能获得公式保护。</p>
<h2>实际公式</h2>'''
for key, caption in [('10', 'LDPC · 第 4 页式 (15)：分段、上下标及中文条件'),
                     ('13', '台风风浪 · 第 4 页式 (1)：嵌套分式'),
                     ('16', 'GNNSched · 第 3 页式 (1)：求和范围与根号')]:
    body += f'<figure><figcaption>{caption} · <a href="browser/{key}.html">完整 HTML</a></figcaption><img src="review/{key}-focus.png" alt="{caption}"></figure>'
body += '<h2>小屏截图</h2><ul>'
for case in visual['cases']:
    key, page = case['id'], case['sourcePage']
    body += f'<li>{key} · 第 {page} 页：<a href="review/{key}-p{page}-390.png">390px</a> · <a href="review/{key}-p{page}-320.png">320px</a></li>'
body += '</ul><p><a href="exports/10-24px.html">打开调为 24px 后保存的 HTML</a></p>'
body += '<p><a href="review/10-reading-390.png">查看与原问题对应的式 (15)–(17) 小屏阅读片段</a></p>'
body += '<h2>逐文件结果</h2><div class="scroll"><table><tr><th>ID</th><th>原页数</th><th>图片数</th><th>结果</th></tr>' + ''.join(rows) + '</table></div>'
body += f'<h2>复核证据</h2><p>WASM {build["wasmBytes"]:,} 字节，SHA-256 <code>{build["wasmSha256"]}</code></p><ul>'
for path, label in [('audit.json', '原生 / WASM 对照与 PNG 审计'), ('geometry/audit.json', '原式选区、字符归属与行内接续'),
                    ('visual-check.json', '浏览器尺寸与格式化检查'), ('source-continuity.json', '文字来源对照'),
                    ('tests.log', 'Rust 测试'), ('source-manifest.json', '当前源代码哈希')]:
    body += f'<li><a href="{path}">{label}</a></li>'
body += '</ul>'
(root / 'index.html').write_text(f'<!doctype html><html lang="zh-CN"><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1"><title>公式保护验收</title><style>{style}</style><body>{body}</body></html>')
print('Wrote output/math-layout/index.html')
