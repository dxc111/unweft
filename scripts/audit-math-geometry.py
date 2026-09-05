"""Audit formula ownership against extracted glyphs; never print document text."""
import argparse
import collections
import json
from pathlib import Path

parser = argparse.ArgumentParser()
parser.add_argument('--root', default='output/math-layout/geometry')
args = parser.parse_args()
root = Path(args.root)
results = []


def spans(blocks):
    for block in blocks:
        for line in block['lines'] + block['caption']:
            yield from line['spans']
        if block.get('table'):
            for row in block['table']['rows']:
                for cell in row:
                    for line in cell['lines']:
                        yield from line['spans']


for name in ['07', '10', '13', '16', '24', '25']:
    pages = json.loads((root / f'{name}.json').read_text())
    raw = json.loads((root / f'{name}-evidence.json').read_text())['pages']
    problems, formulas = [], []
    for page, blocks in enumerate(pages):
        occurrences = collections.Counter(i for span in spans(blocks) for i in span['glyphs'])
        for span in spans(blocks):
            if 'math' not in span:
                continue
            math = span['math']
            rect = math['rect']
            own = set(span['glyphs'])
            row = {'page': page + 1, 'display': math['display'], 'rect': rect,
                   'glyphCount': len(own), 'overlappingGlyphs': [], 'duplicatedGlyphs': []}
            for i, glyph in enumerate(raw[page]['glyphs']):
                text = glyph.get('replacement') or glyph['text']
                if glyph['invisible'] or glyph['suppressed'] or not text.strip():
                    continue
                if i in own:
                    if occurrences[i] != 1:
                        row['duplicatedGlyphs'].append(i)
                    continue
                ink = glyph.get('ink', glyph['rect'])
                dx = min(rect['right'], ink['right']) - max(rect['left'], ink['left'])
                dy = min(rect['bottom'], ink['bottom']) - max(rect['top'], ink['top'])
                if dx > math['size'] * .2 and dy > math['size'] * .2:
                    row['overlappingGlyphs'].append(i)
            if row['overlappingGlyphs'] or row['duplicatedGlyphs']:
                problems.append(row)
            formulas.append(row)
    result = {'id': name, 'formulas': len(formulas), 'display': sum(x['display'] for x in formulas),
              'problems': problems, 'regions': formulas}
    results.append(result)
    print(name, result['formulas'], 'formulas,', len(problems), 'ownership problems')

# These boxes were selected from the source PDFs, not from detected output.
# They cover cases, nested fractions, adjacent equations and summation limits.
cases = [
    ('10', 4, '13', (108, 675, 285, 710)),
    ('10', 4, '14', (104, 713, 285, 764)),
    ('10', 4, '15', (370, 62, 526, 96)),
    ('13', 4, '1', (150, 700, 289, 747)),
    ('13', 5, '6', (350, 122, 546, 140)),
    ('13', 5, '7', (380, 141, 546, 157)),
    ('13', 6, '14', (375, 294, 546, 325)),
    ('16', 3, '1', (77, 471, 289, 500)),
    ('16', 3, '3', (86, 638, 289, 664)),
]
gates = []
for name, page, label, (left, top, right, bottom) in cases:
    blocks = json.loads((root / f'{name}.json').read_text())[page - 1]
    raw = json.loads((root / f'{name}-evidence.json').read_text())['pages'][page - 1]
    expected = {i for i, g in enumerate(raw['glyphs']) if not g['invisible'] and not g['suppressed']
                and (g.get('replacement') or g['text']).strip()
                and left <= g['origin']['x'] <= right and top <= g['origin']['y'] <= bottom}
    found = [s for s in spans(blocks) if s.get('math', {}).get('display')
             and expected.intersection(s['glyphs'])]
    actual = set(found[0]['glyphs']) if len(found) == 1 else set()
    gates.append({'id': name, 'page': page, 'equation': label, 'pass': expected == actual,
                  'missing': sorted(expected - actual), 'extra': sorted(actual - expected)})
report = {'documents': results, 'sourceRegionGates': gates,
          'pass': not any(r['problems'] for r in results) and all(g['pass'] for g in gates)}
blocks = json.loads((root / '10.json').read_text())[3]
sentence = [b for b in blocks if b['kind'] == 'paragraph'
            and b['rect']['left'] > 300 and 95 < b['rect']['top'] < 133]
inline_ok = len(sentence) == 1 and sum('math' in s for s in spans(sentence)) >= 3
report['inlineSentenceGate'] = inline_ok
report['pass'] &= inline_ok
(root / 'audit.json').write_text(json.dumps(report, indent=2) + '\n')
print('source region gates:', sum(g['pass'] for g in gates), '/', len(gates))
raise SystemExit(0 if report['pass'] else 1)
