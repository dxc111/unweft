async (page) => {
  await page.goto('http://127.0.0.1:4173/pure.html');
  const result = await page.evaluate(async () => {
    const { convertPdf } = await import('./pure-converter.js');
    const assert = (value, message) => { if (!value) throw new Error(message); };
    const bytes = new Uint8Array(await (await fetch('./sample.pdf')).arrayBuffer());
    const original = bytes.slice();
    const stages = [];
    const result = await convertPdf(bytes, { onProgress: event => stages.push(event.stage) });
    assert(bytes.length === original.length && bytes.every((b, i) => b === original[i]), 'Input ownership changed');
    assert(result.pages === 2 && result.images > 0, 'Missing pages or figures');
    assert(stages.includes('initialize') && stages.includes('output'), 'Missing stage progress');
    const document = new DOMParser().parseFromString(result.html, 'text/html');
    assert(!document.querySelector('script'), 'Unescaped script element');
    assert(document.body.textContent.includes('Literal <script> & text must stay escaped.'), 'Escaped text changed');
    assert(document.querySelector('strong') && document.querySelector('em'), 'Basic styles missing');
    for (const image of document.images) {
      const bitmap = await createImageBitmap(await (await fetch(image.src)).blob());
      assert(bitmap.width > 0 && bitmap.height > 0, 'Invalid PNG'); bitmap.close();
    }
    const repeat = await convertPdf(bytes);
    assert(repeat.html === result.html, 'Repeated conversion differs');
    for (const stage of ['initialize', 'extract-and-reconstruct', 'output']) {
      const controller = new AbortController();
      try {
        await convertPdf(bytes, { signal: controller.signal, onProgress: event => {
          if (event.stage === stage) controller.abort();
        } });
        throw new Error(`Cancellation failed at ${stage}`);
      } catch (error) { assert(error.name === 'AbortError', String(error)); }
    }
    try { await convertPdf(new Uint8Array([0, 1, 2])); throw new Error('Invalid PDF accepted'); }
    catch (error) { assert(error.message.includes('load:'), 'Missing load-stage error'); }
    return { pages: result.pages, images: result.images, paragraphs: result.paragraphs,
      wasmMemoryBytes: result.wasmMemoryBytes, warnings: result.warnings, stages };
  });
  const html = await page.evaluate(async () => {
    const { convertPdf } = await import('./pure-converter.js');
    return (await convertPdf(new Uint8Array(await (await fetch('./sample.pdf')).arrayBuffer()))).html;
  });
  await page.context().setOffline(true);
  try {
    await page.setContent(html);
    await page.waitForFunction(() => [...document.images].every(image => image.complete && image.naturalWidth > 0));
    result.offlineHtml = true;
  } finally {
    await page.context().setOffline(false);
    await page.goto('http://127.0.0.1:4173/pure.html');
  }
  return result;
}
