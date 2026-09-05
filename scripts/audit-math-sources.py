"""Compare source ownership with the reading-format baseline without printing PDF text."""
import collections
import json
import subprocess
from pathlib import Path

root = Path('output/math-layout')
inventory = {x['id']: x for x in json.loads(Path('output/downloads-rust-acceptance/inventory.json').read_text())}


def counts(document):
    result = collections.Counter()
    for block in document['blocks']:
        lines = block['lines'] + block['caption']
        if block.get('table'):
            lines += [l for row in block['table']['rows'] for cell in row for l in cell['lines']]
        for line in lines:
            for span in line['spans']:
                for source in span['sources']:
                    result[(source['page'], tuple(source['object']), source['operation'], source['character'])] += 1
    return result


rows = []
for path in sorted((root / 'native').glob('*.html.json')):
    old = Path('output/reading-format/native') / path.name
    if not old.exists():
        continue
    key = path.stem[:2]
    a, b = counts(json.loads(old.read_text())), counts(json.loads(path.read_text()))
    removed = a - b
    nonwhite = []
    if removed:
        evidence_path = root / f'geometry/{key}-evidence.json'
        if not evidence_path.exists():
            subprocess.run(['crates/unweft/target/debug/examples/math_probe', inventory[key]['source'],
                            str(root / f'geometry/{key}.json'), str(evidence_path)], check=True)
        raw = json.loads(evidence_path.read_text())['pages']
        for source in removed:
            glyph = raw[source[0]]['glyphs'][source[3]]
            if (glyph.get('replacement') or glyph['text']).strip():
                nonwhite.append([source[0], source[3]])
    row = {'id': key, 'removedWhitespace': sum(removed.values()) - len(nonwhite),
           'missingNonWhitespace': nonwhite, 'addedSources': sum((b - a).values()),
           'duplicatedSources': sum(v - 1 for v in b.values() if v > 1)}
    rows.append(row)
report = {'rows': rows, 'pass': all(not r['missingNonWhitespace'] and not r['duplicatedSources'] for r in rows)}
(root / 'source-continuity.json').write_text(json.dumps(report, indent=2) + '\n')
print(len(rows), 'documents; non-whitespace source preservation:', report['pass'])
raise SystemExit(0 if report['pass'] else 1)
