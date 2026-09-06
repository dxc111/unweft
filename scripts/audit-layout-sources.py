"""Audit source ownership across refactors, including text retained inside figures."""
import argparse
import collections
import json
from pathlib import Path
import subprocess

parser = argparse.ArgumentParser()
parser.add_argument('--baseline', required=True)
parser.add_argument('--candidate', required=True)
parser.add_argument('--inventory', default='output/downloads-rust-acceptance/inventory.json')
parser.add_argument('--binary', default='crates/unweft/target/release/unweft')
parser.add_argument('--output', required=True)
args = parser.parse_args()
out = Path(args.output)
out.mkdir(parents=True, exist_ok=True)
inventory = {r['id']: r for r in json.loads(Path(args.inventory).read_text())}


def key(source):
    return source['page'], tuple(source['object']), source['operation'], source['character']


def sources(document):
    counts = collections.Counter()
    for block in document['blocks']:
        lines = block['lines'] + block['caption'] + block.get('visual_text', [])
        if block.get('table'):
            lines += [line for row in block['table']['rows'] for cell in row for line in cell['lines']]
        for line in lines:
            for span in line['spans']:
                counts.update(key(s) for s in span['sources'])
    return counts


rows = []
for path in sorted(Path(args.candidate).glob('*.html.json')):
    baseline = Path(args.baseline) / path.name
    if not baseline.exists():
        continue
    name = path.name[:2]
    before = sources(json.loads(baseline.read_text()))
    after = sources(json.loads(path.read_text()))
    removed = before - after
    missing, whitespace, unresolved = [], 0, []
    if removed:
        evidence = out / f'{name}-evidence.json'
        subprocess.run([args.binary, inventory[name]['source'], str(evidence)], check=True, capture_output=True)
        raw = json.loads(evidence.read_text())['pages']
        for source in removed:
            page, _, _, index = source
            glyph = raw[page]['glyphs'][index] if index < len(raw[page]['glyphs']) else None
            if glyph is None or key(glyph['source']) != source:
                unresolved.append(source)
                continue
            text = glyph['replacement'] if glyph['replacement'] is not None else glyph['text']
            if text.strip() and not glyph['suppressed']:
                missing.append(source)
            else:
                whitespace += removed[source]
    row = dict(id=name, missingNonWhitespace=missing, unresolved=unresolved,
               removedWhitespace=whitespace, addedSources=sum((after-before).values()),
               duplicatedSources=sum(n-1 for n in after.values() if n>1))
    rows.append(row)
    print(name, 'missing:', len(missing), 'unresolved:', len(unresolved),
          'duplicates:', row['duplicatedSources'], flush=True)
report = dict(rows=rows, passed=bool(rows) and all(not r['missingNonWhitespace'] and not r['unresolved']
              and not r['duplicatedSources'] for r in rows))
(out / 'audit.json').write_text(json.dumps(report, indent=2)+'\n')
raise SystemExit(0 if report['passed'] else 1)
