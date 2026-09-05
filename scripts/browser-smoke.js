async (page) => {
  await page.goto('http://127.0.0.1:4173');
  const result = await page.evaluate(async () => {
    const { convertPdf } = await import('./converter.js');
    const assert = (condition, message) => { if (!condition) throw new Error(message); };
    const bytes = new Uint8Array(await (await fetch('./sample.pdf')).arrayBuffer());
    const originalLength = bytes.byteLength;
    const progress = [];
    const converted = await convertPdf(bytes, { onProgress: event => progress.push(event) });
    assert(bytes.byteLength === originalLength, 'The caller buffer was detached.');
    assert(converted.pages === 2 && converted.images === 2, 'Unexpected page/image count.');
    assert(progress.length === 2 && progress[1].page === 2, 'Missing page progress.');
    const doc = new DOMParser().parseFromString(converted.html, 'text/html');
    const paragraphs = [...doc.querySelectorAll('article > p')];
    const texts = paragraphs.map(p => p.textContent);
    assert(texts.includes('This paragraph keeps bold and italic text and joins this wrapped line.'), 'Wrapped paragraph changed.');
    const crossPage = paragraphs.find(p => p.dataset.pageStart === '1' && p.dataset.pageEnd === '2');
    assert(crossPage?.textContent === 'This paragraph continues across the page boundary without becoming a new paragraph.', 'Cross-page continuation failed.');
    assert(texts.findIndex(t => t.startsWith('Left column')) < texts.findIndex(t => t.startsWith('Right column')), 'Column order failed.');
    assert([...doc.querySelectorAll('strong')].some(e => e.textContent === 'bold'), 'Bold style lost.');
    assert([...doc.querySelectorAll('em')].some(e => e.textContent === 'italic'), 'Italic style lost.');
    const colored = [...doc.querySelectorAll('span')].find(e => e.textContent.includes('Colored text'));
    assert(colored && !['rgb(0, 0, 0)', ''].includes(colored.style.color), 'Text color lost.');
    assert(doc.querySelectorAll('figcaption').length === 2, 'Caption associations missing.');
    assert(!doc.querySelector('script') && texts.includes('Literal <script> & text must stay escaped.'), 'HTML text escaping failed.');
    assert(doc.querySelector('.pdf-margins')?.textContent.includes('PDF2HTML SAMPLE'), 'Margin text was deleted.');
    const pixels = [];
    for (const image of doc.images) {
      const bitmap = await createImageBitmap(await (await fetch(image.src)).blob());
      const canvas = new OffscreenCanvas(bitmap.width, bitmap.height);
      const context = canvas.getContext('2d');
      context.drawImage(bitmap, 0, 0);
      pixels.push({ width: bitmap.width, height: bitmap.height,
        rgba: [...context.getImageData(2, 2, 1, 1).data] });
      bitmap.close();
    }
    assert(pixels[0].rgba[1] > pixels[0].rgba[0], 'Raster image colors are incorrect.');
    assert(pixels[1].rgba[2] > pixels[1].rgba[0], 'Vector image colors are incorrect.');
    const unicodeBytes = new Uint8Array(await (await fetch('./unicode.pdf')).arrayBuffer());
    const unicode = await convertPdf(unicodeBytes);
    const unicodeDoc = new DOMParser().parseFromString(unicode.html, 'text/html');
    assert(unicodeDoc.querySelector('article > p')?.textContent === '中文段落跨行继续。', 'Chinese PDF decoding or paragraph joining failed.');
    const rotatedBytes = new Uint8Array(await (await fetch('./rotated.pdf')).arrayBuffer());
    const rotated = await convertPdf(rotatedBytes);
    const rotatedDoc = new DOMParser().parseFromString(rotated.html, 'text/html');
    const rotatedBitmap = await createImageBitmap(await (await fetch(rotatedDoc.images[0].src)).blob());
    assert(rotatedBitmap.height > rotatedBitmap.width, 'Rotated image region was not mapped correctly.');
    rotatedBitmap.close();
    const backgroundBytes = new Uint8Array(await (await fetch('./backgrounds.pdf')).arrayBuffer());
    const backgrounds = await convertPdf(backgroundBytes);
    const backgroundDoc = new DOMParser().parseFromString(backgrounds.html, 'text/html');
    const visibleBodies = [...backgroundDoc.querySelectorAll('article > p')].map(p => p.textContent);
    assert(visibleBodies.includes('Body on a vector panel continues visibly.'), 'Vector panel hid or split body text.');
    assert(visibleBodies.includes('Body on a raster background also continues visibly.'), 'Raster background hid or split body text.');
    assert(!backgroundDoc.querySelector('details'), 'Background text was collapsed.');
    let invalidRejected = false;
    try { await convertPdf(new Uint8Array([1, 2, 3])); } catch (error) { invalidRejected = Boolean(error.message); }
    assert(invalidRejected, 'Invalid PDF was accepted.');
    const controller = new AbortController();
    let cancelled = false;
    try {
      await convertPdf(bytes, { signal: controller.signal, onProgress: () => controller.abort() });
    } catch (error) { cancelled = error.name === 'AbortError'; }
    assert(cancelled, 'In-flight cancellation failed.');
    const again = await convertPdf(bytes);
    assert(again.html === converted.html, 'Repeated conversion changed the output.');
    return { pages: converted.pages, paragraphs: converted.paragraphs, images: converted.images,
      captions: doc.querySelectorAll('figcaption').length, progress, pixels,
      chinese: unicodeDoc.querySelector('article > p').textContent,
      backgroundBodies: visibleBodies,
      invalidRejected, cancelled, repeatStable: true, warnings: converted.warnings };
  });
  await page.getByRole('button', { name: 'Try sample' }).click();
  await page.waitForFunction(() => document.getElementById('status').textContent.startsWith('Converted'), undefined, { timeout: 30000 });
  const downloadPromise = page.waitForEvent('download');
  await page.getByRole('link', { name: 'Download HTML' }).click();
  const download = await downloadPromise;
  await download.saveAs('output/sample-converted.html');
  await page.screenshot({ path: 'output/playwright/converter.png', fullPage: true });
  return result;
}
