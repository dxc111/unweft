"""Audit downloaded WASM HTML against native output and unchanged local inputs."""
import argparse
import base64
import hashlib
import io
import json
import pathlib
import re
from PIL import Image, ImageChops

parser = argparse.ArgumentParser()
parser.add_argument('--root', default='output/rust-fixes')
args = parser.parse_args()
root = pathlib.Path(args.root)
inventory = json.loads(pathlib.Path('output/downloads-rust-acceptance/inventory.json').read_text())
browser = json.loads((root/'browser/results.json').read_text())
native = {r['id']: r for r in json.loads((root/'native/results.json').read_text())}
png = re.compile(r'data:image/png;base64,([^"\s]+)')
rows = []
for row in browser:
    key = row['id']
    item = {'id': key, 'sameOutcome': row['ok']==(native[key]['exitCode']==0)}
    if not row['ok']:
        item['sameFailure'] = native[key].get('error','').strip() in row.get('error','') and 'AbortError' not in row.get('error','')
    if row['ok']:
        a = (root/f'native/{key}.html').read_text()
        b = (root/f'browser/{key}.html').read_text()
        item.update(exactHtml=a==b, sameStructure=png.sub('PNG', a)==png.sub('PNG', b),
                    downloadHashMatches=hashlib.sha256(b.encode()).hexdigest()==row['htmlSha256'])
        ap, bp = png.findall(a), png.findall(b)
        item.update(images=len(bp), allWhite=[], changedPixels=[])
        for i, data in enumerate(bp):
            image = Image.open(io.BytesIO(base64.b64decode(data))).convert('RGBA')
            white = Image.new('RGBA', image.size, 'white')
            rgb = Image.alpha_composite(white, image).convert('RGB')
            if rgb.getextrema()==((255,255),)*3:
                item['allWhite'].append(i)
            other = Image.open(io.BytesIO(base64.b64decode(ap[i]))).convert('RGBA')
            if other.size!=image.size:
                item['changedPixels'].append({'index': i, 'sizeMismatch': True})
            elif ap[i]!=data:
                extrema = ImageChops.difference(other, image).getextrema()
                item['changedPixels'].append({'index': i, 'maxChannelDifference': max(x[1] for x in extrema)})
        result = json.loads((root/f'native/{key}.html.json').read_text())
        blocks = result['blocks']
        paragraphs = [''.join(s['text'] for s in block['content']) for block in blocks if block['kind']=='paragraph']
        item.update(paragraphs=len(paragraphs), singleCharacterParagraphs=sum(len(p.strip())==1 for p in paragraphs),
                    tables=sum(block['kind']=='table' for block in blocks), glyphOutlines=b.count('class="pdf-glyph"'))
    rows.append(item)
unchanged = all(hashlib.sha256(pathlib.Path(r['source']).read_bytes()).hexdigest()==r['sha256'] for r in inventory)
report = {'inputsUnchanged': unchanged, 'rows': rows,
          'summary': {'files': len(rows), 'outputs': sum(r['ok'] for r in browser),
                      'pages': sum(r.get('pages',0) for r in browser),
                      'images': sum(r.get('images',0) for r in rows),
                      'allWhiteImages': sum(len(r.get('allWhite',[])) for r in rows),
                      'exactHtml': sum(r.get('exactHtml',False) for r in rows),
                      'sameStructure': sum(r.get('sameStructure',False) for r in rows)}}
(root/'audit.json').write_text(json.dumps(report,indent=2)+'\n')
print(json.dumps({'inputsUnchanged':unchanged, **report['summary']},indent=2))
assert unchanged and all(r['sameOutcome'] for r in rows)
assert all(r.get('sameFailure',True) for r in rows)
assert all(r.get('sameStructure',True) and r.get('downloadHashMatches',True) for r in rows)
