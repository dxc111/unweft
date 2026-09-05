"""Regenerate pinned, redistributable PDF encoding/metric data from Cargo sources."""
import json
import pathlib
import re

root = pathlib.Path(__file__).resolve().parents[1]
registry = next((pathlib.Path.home() / '.cargo/registry/src').glob('index.crates.io-*'))
hayro = registry / 'hayro-interpret-0.7.0/src/font/generated'
lopdf = registry / 'lopdf-0.44.0/src/encodings'
glyphs = {}
for name, value in re.findall(r'"([^"]+)" => "([^"]*)",', (hayro / 'glyph_names.rs').read_text()):
    glyphs[name] = re.sub(r'\\u\{([0-9A-Fa-f]+)\}', lambda m: chr(int(m[1], 16)), value)
encodings = {}
for name, body in re.findall(r'pub const (\w+): CodedCharacterSet = \[(.*?)\];', (lopdf / 'mappings.rs').read_text(), re.S):
    entries = re.findall(r'None|Some\(Glyph::(\w+)\)', body)
    assert len(entries) == 256, (name, len(entries))
    encodings[name] = entries
metrics = {}
for name, body in re.findall(r'pub\(crate\) static (\w+):.*?phf_map! \{(.*?)\};', (hayro / 'metrics.rs').read_text(), re.S):
    metrics[name] = {glyph: float(width) for glyph, width in re.findall(r'"([^"]+)" => ([\d.]+)_f32', body)}
target = root / 'crates/unweft/data'
target.mkdir(exist_ok=True)
for name, data in [('glyphs', glyphs), ('encodings', encodings), ('metrics', metrics)]:
    (target / f'{name}.json').write_text(json.dumps(data, ensure_ascii=False, separators=(',', ':')) + '\n')
