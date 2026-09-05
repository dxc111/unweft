"""Compare reading-format output with the prior corpus without printing PDF contents."""
import collections
import hashlib
import json
from pathlib import Path

root = Path('output/reading-format')
previous = Path('output/rust-fixes/native')
results = json.loads((root/'native/results.json').read_text())
rows = []

def sources(document):
    result = collections.Counter()
    for block in document['blocks']:
        lines = block['lines'] + block['caption']
        if block.get('table'):
            lines += [line for row in block['table']['rows'] for cell in row for line in cell['lines']]
        for line in lines:
            for span in line['spans']:
                for source in span['sources']:
                    result[(source['page'], tuple(source['object']), source['operation'], source['character'])] += 1
    return result

for row in results:
    key = row['id']
    item = {'id': key, 'ok': row['exitCode'] == 0}
    if item['ok']:
        old = json.loads((previous/f'{key}.html.json').read_text())
        new = json.loads((root/f'native/{key}.html.json').read_text())
        running = [b for b in new['blocks'] if b.get('running')]
        item.update(sourceGlyphsPreserved=sources(old)==sources(new), imagesPreserved=old['images']==new['images'],
                    previousParagraphs=old['paragraphs'], paragraphs=new['paragraphs'],
                    previousContinued=sum(b['end_page']>b['page'] for b in old['blocks']),
                    continued=sum(b['end_page']>b['page'] for b in new['blocks']),
                    running=len(running), headers=sum(b['running']=='header' for b in running),
                    footers=sum(b['running']=='footer' for b in running),
                    headingLevels=dict(collections.Counter(b['heading_level'] for b in new['blocks'] if b['kind']=='heading')))
        assert item['sourceGlyphsPreserved'] and item['imagesPreserved'], key
    else:
        item['error'] = row['error'].strip()
    rows.append(item)
inventory = json.loads(Path('output/downloads-rust-acceptance/inventory.json').read_text())
unchanged = all(hashlib.sha256(Path(r['source']).read_bytes()).hexdigest()==r['sha256'] for r in inventory)
assert unchanged
report = {'inputsUnchanged': unchanged, 'files': len(rows), 'outputs':sum(r['ok'] for r in rows),
          'runningBlocks':sum(r.get('running',0) for r in rows), 'rows': rows}
(root/'continuity-audit.json').write_text(json.dumps(report,indent=2)+'\n')
print(json.dumps({k:v for k,v in report.items() if k!='rows'},indent=2))
