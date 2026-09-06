"""Regression gates for the approved Downloads corpus; never print PDF text."""
import argparse, base64, collections, hashlib, json, re, struct
from pathlib import Path
from html.parser import HTMLParser

parser = argparse.ArgumentParser()
parser.add_argument('--root', required=True)
args = parser.parse_args()
root = Path(args.root)
checks = {}

def document(key):
    return json.loads((root/'native'/f'{key}.html.json').read_text())
def text(block):
    return ''.join(s['text'] for s in block['content'])
def lines(block):
    return block['lines']+block['caption']+block.get('visual_text',[])+[l for row in (block.get('table') or {}).get('rows',[]) for c in row for l in c['lines']]

for key in ['03','06','09','23']:
    blocks=document(key)['blocks']
    checks[f'{key}-author-role']=any(b['kind']=='author' for b in blocks)
    if key!='06': checks[f'{key}-affiliation-role']=any(b['kind']=='affiliation' for b in blocks)
checks['09-prose-not-affiliation']=any(b['kind']=='paragraph' and text(b).startswith('清华大学于2008年') for b in document('09')['blocks'])
checks['08-verified-dehyphenation']=any('Physics Analysis' in text(b) for b in document('08')['blocks'])
for key in ['18','24']:
    blocks=document(key)['blocks']
    figures=[b for b in blocks if b['page']==2 and b['kind']=='figure' and b['caption']]
    assert len(figures)==1
    sources=lambda b: {(s['page'],tuple(s['object']),s['operation'],s['character']) for l in lines(b) for span in l['spans'] for s in span['sources']}
    owned=sources(figures[0]); other=set().union(*(sources(b) for b in blocks if b is not figures[0]))
    checks[f'{key}-unique-figure-sources']=not owned.intersection(other)
    r=figures[0]['rect']
    checks[f'{key}-no-body-inside-figure']=not any(b['page']==2 and b['kind'] in ['paragraph','heading'] and b['rect']['left']>=r['left']-.5 and b['rect']['right']<=r['right']+.5 and b['rect']['top']>=r['top']-.5 and b['rect']['bottom']<=r['bottom']+.5 for b in blocks)
checks['18-no-replacement-characters']=not any('\ufffd' in s['text'] for b in document('18')['blocks'] for l in lines(b) for s in l['spans'])
checks['29-unit-not-a-figure']=not any(b['page']==11 and b['kind']=='figure' for b in document('29')['blocks'])
blocks=document('25')['blocks']
checks['25-chart-continuation']=any('consider the following chart:' in text(b) for b in blocks)
checks['25-patrons-continuation']=any('restaurant patrons' in text(b) for b in blocks)
blocks=document('28')['blocks'];table=next(b for b in blocks if b['page']==9 and b['kind']=='table')
checks['28-shared-header']=any(c['column']==4 and c['columns']==3 and any('晶格常数' in ''.join(s['text'] for s in l['spans']) for l in c['lines']) for c in table['table']['rows'][0])
checks['28-category-rowspan']=any(c['rows']>=7 and any('过渡相' in ''.join(s['text'] for s in l['spans']) for l in c['lines']) for row in table['table']['rows'] for c in row)
checks['28-chemical-subscripts']=any(s['script']==-1 and s['text']=='2' for l in lines(table) for s in l['spans'])
checks['28-bilingual-table-caption']=all(token in ''.join(s['text'] for s in table['caption_content']) for token in ['表2-1','Table 2-1'])
checks['28-bilingual-figure-caption']=any(b['page']==9 and b['kind']=='figure' and all(token in ''.join(s['text'] for s in b['caption_content']) for token in ['图2-2','Fig. 2-2']) for b in blocks)
for key, number in [('06','26'),('09','58')]:
    checks[f'{key}-first-folio-hidden']=any(b['page']==0 and b['running']=='header' and number in text(b) for b in document(key)['blocks'])
checks['30-roman-folio-hidden']=any(b['running']=='footer' and text(b).strip()=='IV' for b in document('30')['blocks'])
blocks=[b for b in document('16')['blocks'] if b['page']<=2<=b['end_page']]
left=next((i for i,b in enumerate(blocks) if 'GNN符号' in text(b)), -1)
right=next((i for i,b in enumerate(blocks) if '2.2 GNN' in text(b)), -1)
checks['16-column-order']=0 <= left < right

class MathImages(HTMLParser):
    def __init__(self): super().__init__(); self.count=0; self.ok=True
    def handle_starttag(self,tag,attrs):
        a=dict(attrs)
        if a.get('class')!='math-image':return
        self.count+=1
        if tag!='img' or not a.get('src','').startswith('data:image/png;base64,'):self.ok=False;return
        png=base64.b64decode(a['src'].split(',',1)[1]); w,h=struct.unpack('>II',png[16:24])
        width,height=map(float,re.findall(r'(?:width|height):([0-9.]+)em',a['style']))
        self.ok &= w >= width*28*3-.1 and h >= height*28*3-.1
for key in ['10','13','16']:
    images=MathImages();images.feed((root/'native'/f'{key}.html').read_text())
    checks[f'{key}-complete-hd-png']=images.count>0 and images.ok
report={'checks':checks,'passed':all(checks.values())}
(root/'ordered-gates.json').write_text(json.dumps(report,indent=2)+'\n')
print('ordered gates:',sum(checks.values()),'/',len(checks),'failed:',[k for k,v in checks.items() if not v])
raise SystemExit(0 if report['passed'] else 1)
