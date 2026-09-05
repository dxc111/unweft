import { writeFile } from 'node:fs/promises';

// Small deterministic PDF, written directly to test the actual PDFium extraction path.
const objects = [];
const add = body => { objects.push(Buffer.isBuffer(body) ? body : Buffer.from(body)); return objects.length; };
const stream = bytes => {
  bytes = Buffer.from(bytes);
  return Buffer.concat([Buffer.from(`<< /Length ${bytes.length} >>\nstream\n`), bytes, Buffer.from('\nendstream')]);
};
add('<< /Type /Catalog /Pages 2 0 R >>');
add('<< /Type /Pages /Kids [3 0 R 4 0 R] /Count 2 >>');
const resources = '<< /Font << /F1 5 0 R /F2 6 0 R /F3 7 0 R >> /XObject << /Im1 8 0 R >> >>';
add(`<< /Type /Page /Parent 2 0 R /MediaBox [0 0 612 792] /Resources ${resources} /Contents 9 0 R >>`);
add(`<< /Type /Page /Parent 2 0 R /MediaBox [0 0 612 792] /Resources ${resources} /Contents 10 0 R >>`);
for (const font of ['Helvetica', 'Helvetica-Bold', 'Helvetica-Oblique']) {
  add(`<< /Type /Font /Subtype /Type1 /BaseFont /${font} /Encoding /WinAnsiEncoding >>`);
}
add(Buffer.concat([Buffer.from('<< /Type /XObject /Subtype /Image /Width 2 /Height 2 /ColorSpace /DeviceRGB /BitsPerComponent 8 /Length 12 >>\nstream\n'),
  Buffer.from([30, 150, 110, 230, 180, 40, 60, 100, 200, 230, 80, 90]), Buffer.from('\nendstream')]));
const line = (text, x, y, font = 'F1', size = 12) => `BT /${font} ${size} Tf ${x} ${y} Td (${text.replace(/[()\\]/g, '\\$&')}) Tj ET\n`;
add(stream(
  line('PDF2HTML SAMPLE', 50, 778, 'F1', 8) + line('Content comes first', 50, 740, 'F2', 22) +
  'BT /F1 12 Tf 50 695 Td (This paragraph keeps ) Tj /F2 12 Tf (bold) Tj /F1 12 Tf ( and ) Tj /F3 12 Tf (italic) Tj /F1 12 Tf ( text) Tj ET\n' +
  line('and joins this wrapped line.', 50, 679) +
  'q 160 0 0 96 50 500 cm /Im1 Do Q\n' + line('Figure 1. Four colors from an embedded image.', 50, 480, 'F1', 10) +
  '0.75 0.1 0.2 rg\n' + line('Colored text stays readable.', 50, 430) + '0 0 0 rg\n' +
  line('Literal <script> & text must stay escaped.', 50, 400) +
  line('This paragraph continues across the page', 50, 55) + line('1', 300, 18, 'F1', 8)
));
add(stream(
  line('PDF2HTML SAMPLE', 50, 778, 'F1', 8) + line('boundary without becoming a new paragraph.', 50, 742) +
  line('Reading order across two columns', 50, 660, 'F2', 20) +
  line('Left column starts here', 50, 610) + line('and finishes before the right.', 50, 594) +
  line('Right column starts here', 330, 610) + line('and keeps its own paragraph.', 330, 594) +
  'q 0.2 0.55 0.8 rg 50 400 160 70 re f Q\n' + line('Figure 2. A vector rectangle.', 50, 382, 'F1', 10) +
  line('2', 300, 18, 'F1', 8)
));
async function writePdf(name, bodies) {
  const chunks = [Buffer.from('%PDF-1.7\n')];
  const offsets = [0];
  let length = chunks[0].length;
  bodies.forEach((object, i) => {
    offsets.push(length);
    const bytes = Buffer.concat([Buffer.from(`${i + 1} 0 obj\n`), Buffer.from(object), Buffer.from('\nendobj\n')]);
    chunks.push(bytes); length += bytes.length;
  });
  chunks.push(Buffer.from(`xref\n0 ${bodies.length + 1}\n0000000000 65535 f \n` +
    offsets.slice(1).map(offset => `${String(offset).padStart(10, '0')} 00000 n \n`).join('') +
    `trailer\n<< /Size ${bodies.length + 1} /Root 1 0 R >>\nstartxref\n${length}\n%%EOF\n`));
  await writeFile(new URL(`../web/${name}`, import.meta.url), Buffer.concat(chunks));
}
await writePdf('sample.pdf', objects);
console.log('Generated web/sample.pdf: text, styles, raster/vector images, captions, columns and page continuation.');

const unicodeHex = text => [...text].map(char => char.charCodeAt(0).toString(16).padStart(4, '0')).join('');
await writePdf('unicode.pdf', [
  '<< /Type /Catalog /Pages 2 0 R >>',
  '<< /Type /Pages /Kids [3 0 R] /Count 1 >>',
  '<< /Type /Page /Parent 2 0 R /MediaBox [0 0 612 792] /Resources << /Font << /F1 4 0 R >> >> /Contents 7 0 R >>',
  '<< /Type /Font /Subtype /Type0 /BaseFont /STSong-Light /Encoding /UniGB-UCS2-H /DescendantFonts [5 0 R] /ToUnicode 8 0 R >>',
  '<< /Type /Font /Subtype /CIDFontType0 /BaseFont /STSong-Light /CIDSystemInfo << /Registry (Adobe) /Ordering (GB1) /Supplement 4 >> /FontDescriptor 6 0 R /DW 1000 >>',
  '<< /Type /FontDescriptor /FontName /STSong-Light /Flags 6 /FontBBox [-25 -254 1000 880] /Ascent 880 /Descent -120 /CapHeight 737 /StemV 58 >>',
  stream(`BT /F1 14 Tf 50 700 Td <${unicodeHex('中文段落')}> Tj 0 -20 Td <${unicodeHex('跨行继续。')}> Tj ET`),
  stream('/CIDInit /ProcSet findresource begin 12 dict begin begincmap /CIDSystemInfo << /Registry (Adobe) /Ordering (UCS) /Supplement 0 >> def /CMapName /Identity-UCS def /CMapType 2 def 1 begincodespacerange <0000> <FFFF> endcodespacerange 1 beginbfrange <0000> <FFFF> <0000> endbfrange endcmap CMapName currentdict /CMap defineresource pop end end'),
]);
const rotated = objects.map((body, index) => index === 2 ? Buffer.from(body.toString().replace('/MediaBox', '/Rotate 90 /MediaBox')) : body);
await writePdf('rotated.pdf', rotated);
console.log('Generated unicode.pdf and rotated.pdf for text-decoding and coordinate regression checks.');

const backgrounds = objects.map((body, index) => {
  if (index === 8) return stream('q 0.9 g 40 655 450 70 re f Q\n' +
    line('Body on a vector panel', 50, 700) + line('continues visibly.', 50, 684));
  if (index === 9) return stream('q 612 0 0 792 0 0 cm /Im1 Do Q\n' +
    line('Body on a raster background', 50, 700) + line('also continues visibly.', 50, 684));
  return body;
});
await writePdf('backgrounds.pdf', backgrounds);
console.log('Generated backgrounds.pdf to verify visible body text over vector and raster backgrounds.');
