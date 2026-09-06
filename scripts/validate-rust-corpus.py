"""Run the native pure Rust converter against a local, explicitly supplied inventory."""
import argparse
import hashlib
import json
import pathlib
import subprocess
import shutil
import time
import re

parser = argparse.ArgumentParser()
parser.add_argument('--inventory', default='output/downloads-test/inventory.json')
parser.add_argument('--output', default='output/pure-rust-migration/native')
parser.add_argument('--ids', default='')
parser.add_argument('--binary', default='crates/unweft/target/release/unweft')
parser.add_argument('--timeout', type=int, default=600)
parser.add_argument('--limits', help='Explicit ResourceLimits JSON for this run')
parser.add_argument('--measure-rss', action='store_true', help='Use macOS /usr/bin/time -l')
args = parser.parse_args()
output = pathlib.Path(args.output)
output.mkdir(parents=True, exist_ok=True)
results = []
binary=output / 'converter-snapshot'
shutil.copy2(args.binary,binary)
(output / 'build.json').write_text(json.dumps({'binarySha256':hashlib.sha256(binary.read_bytes()).hexdigest(),
    'sourceFiles':{str(p):hashlib.sha256(p.read_bytes()).hexdigest() for p in pathlib.Path('crates/unweft').rglob('*.rs') if 'target' not in p.parts}},indent=2)+'\n')
for item in json.loads(pathlib.Path(args.inventory).read_text()):
    if args.ids and item['id'] not in args.ids.split(','):
        continue
    started = time.monotonic()
    target = output / (item['id'] + '.html')
    row = {'id': item['id'], 'name': item['name'], 'sourcePages': item['pages'],
           'sha256': hashlib.sha256(pathlib.Path(item['source']).read_bytes()).hexdigest()}
    try:
        command = [str(binary.resolve()), item['source'], str(target)]
        if args.limits:
            command.append(args.limits)
        if args.measure_rss:
            command = ['/usr/bin/time', '-l', *command]
        process = subprocess.run(command, capture_output=True, text=True, timeout=args.timeout)
        row.update(exitCode=process.returncode, seconds=round(time.monotonic()-started, 3))
        if args.limits:
            row['limits'] = json.loads(pathlib.Path(args.limits).read_text())
        if args.measure_rss:
            match = re.search(r'(\d+)\s+maximum resident set size', process.stderr)
            row['peakRssBytes'] = int(match[1]) if match else None
        if process.returncode:
            row['error'] = process.stderr[-3000:]
        else:
            result = json.loads(pathlib.Path(str(target)+'.json').read_text())
            row.update({key: result[key] for key in ['pages', 'paragraphs', 'images', 'warnings', 'diagnostics']})
            row['htmlBytes'] = target.stat().st_size
            row['textCharacters'] = sum(len(span['text']) for block in result['blocks']
                                        for line in block['lines']+block['caption'] for span in line['spans'])
    except subprocess.TimeoutExpired:
        row.update(exitCode=None, seconds=round(time.monotonic()-started, 3), error=f'Native harness timeout: {args.timeout} s')
    results.append(row)
    (output / 'results.json').write_text(json.dumps(results, ensure_ascii=False, indent=2)+'\n')
    print(item['id'], row.get('exitCode'), row.get('seconds'), row.get('error', f"{row.get('pages')} pages / {row.get('images')} images").splitlines()[0], flush=True)
