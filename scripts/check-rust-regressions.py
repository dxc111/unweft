"""Content gates for the local Downloads corpus; run after building the Rust CLI."""
import argparse
import base64
import html
import io
import json
import pathlib
import re
import subprocess
from PIL import Image

parser = argparse.ArgumentParser()
parser.add_argument('--ids', default='28,14,24,08,04,23,25,21,03')
parser.add_argument('--binary', default='crates/unweft/target/release/unweft')
parser.add_argument('--output', default='output/rust-fixes/regressions')
parser.add_argument('--input-dir', help='Check existing native results without reconverting')
args = parser.parse_args()
out = pathlib.Path(args.output)
out.mkdir(parents=True, exist_ok=True)
inventory = {x['id']: x for x in json.loads(pathlib.Path('output/downloads-rust-acceptance/inventory.json').read_text())}
failed = []
for key in args.ids.split(','):
    target = pathlib.Path(args.input_dir or out) / f'{key}.html'
    if not args.input_dir:
        subprocess.run([args.binary, inventory[key]['source'], str(target)], check=True, capture_output=True)
    source = target.read_text()
    text = html.unescape(re.sub('<[^>]+>', '', source))
    checks = {}
    result = json.loads(pathlib.Path(str(target)+'.json').read_text())
    blocks = result['blocks']
    def content(block):
        return ''.join(s['text'] for s in block['content'])
    paragraphs = [b for b in blocks if b['kind']=='paragraph']
    single = sum(len(content(b).strip())==1 for b in paragraphs)
    tables = [b for b in blocks if b['kind']=='table']
    if key == '03':
        checks['drop_cap_paragraph_continues'] = any(content(b).startswith('THE surface') and 'electromagnetic waves' in content(b) for b in paragraphs)
        checks['abstract_stays_in_its_column'] = any(content(b).startswith('Abstract') and 'planar SPP waveguide' not in content(b) for b in paragraphs)
    if key == '04':
        checks['ocr_fragments_reduced'] = len(paragraphs)<120 and single<10
    if key == '06':
        checks['no_standalone_footnote_star'] = not any(content(b).strip()=='*' for b in blocks)
    if key == '08':
        checks['sidebar_separate_from_body'] = any(b['kind']=='margin' and 'arXiv:' in content(b) for b in blocks) and not any('arXiv:' in content(b) for b in blocks if b['kind']!='margin')
        checks['abstract_starts_in_order'] = any(content(b).startswith('Abstract. Machine learning (ML)') for b in paragraphs)
    if key == '23':
        checks['ocr_fragments_reduced'] = len(paragraphs)<800 and single<20
        checks['abstract_is_paragraph'] = any(content(b).startswith('摘要') and len(content(b))>200 for b in paragraphs)
        checks['ocr_delimiters_normalized'] = not any(c in text for c in '\ue5d2\ue5cf\ue5e5\ue5ce')
    if key == '25':
        comparison = next((b['table'] for b in tables if b['page']==7),None)
        checks['comparison_rows_and_columns'] = bool(comparison and comparison['columns']==2 and len(comparison['rows'])==5)
        if comparison:
            cells = comparison['rows'][1]
            cell_text = lambda c: ''.join(s['text'] for l in c['lines'] for s in l['spans'])
            checks['knowledge_cells_associated'] = len(cells)==2 and 'limited' in cell_text(cells[0]) and 'extended' in cell_text(cells[1])
    if key == '21':
        checks['semantic_list_items'] = '<li data-page="3"' in source
        checks['decorative_header_is_collapsed'] = any(b['page']==2 and b['kind']=='reference' and b['rect']['top']<100 and b['rect']['bottom']-b['rect']['top']<70 for b in blocks)
    if key == '28':
        figures = re.findall(r'<figure data-page="10">(.*?)</figure>', source, re.S)
        pixels = []
        for figure in figures:
            png = base64.b64decode(re.search(r'base64,([^\"]+)', figure)[1])
            image = Image.open(io.BytesIO(png)).convert('RGB')
            if image.width > 200 and image.height > 100:
                pixels.append(image.getextrema() != ((255, 255),) * 3)
        checks['page10_crystal_image_visible'] = bool(pixels) and all(pixels)
        checks['crystal_table_and_subscripts'] = any(b['page']==9 for b in tables) and '<sub style=' in source
    if key == '14':
        checks['unmapped_font_uses_original_outlines'] = 'class="pdf-glyph"' in source and '%&' not in text and '风险投资' in text
    if key == '24':
        checks['no_replacement_characters'] = '\ufffd' not in text
        checks['two_comparison_tables'] = sum(b['page']==2 for b in tables)==2
        checks['multiline_headers_share_cells'] = sorted(len(b['table']['rows']) for b in tables if b['page']==2)==[5,7]
        checks['complete_figure_caption'] = any('and reasoning' in ''.join(s['text'] for s in b['caption_content']) for b in blocks if b['page']==2 and b['kind']=='figure')
    row = {'id': key, 'checks': checks}
    (out / f'{key}-checks.json').write_text(json.dumps(row, indent=2) + '\n')
    print(json.dumps(row), flush=True)
    failed.extend(f'{key}: {name}' for name, passed in checks.items() if not passed)
if failed:
    raise SystemExit('FAIL ' + ', '.join(failed))
