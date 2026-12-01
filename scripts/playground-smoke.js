async (page) => {
  const assert = (value, message) => { if (!value) throw new Error(message); };
  const origin = await page.evaluate(() => location.origin);
  const errors = [], requests = [];
  const onError = error => errors.push(error.message);
  const onRequest = request => requests.push({ url: request.url(), method: request.method() });
  page.on('pageerror', onError);
  page.on('request', onRequest);
  const complete = () => page.waitForFunction(() => document.getElementById('status').dataset.state === 'complete');
  try {
    await page.setViewportSize({ width: 1440, height: 960 });
    await page.goto(`${origin}/playground.html`);
    await complete();
    assert((await page.locator('#source-meta').innerText()).startsWith('2 页'), 'Default sample did not convert');
    assert(await page.locator('#original').isVisible(), 'Original PDF preview missing');
    assert(await page.locator('#preview').getAttribute('sandbox') === '', 'Preview sandbox missing');
    const initialHtml = await page.locator('#preview').getAttribute('srcdoc');
    assert(initialHtml.includes('Content comes first') && initialHtml.includes('<figure'), 'Text or image missing');

    await page.getByRole('tab', { name: 'HTML', exact: true }).click();
    assert(await page.locator('#code').inputValue() === initialHtml, 'Source differs from preview');
    await page.getByRole('tab', { name: 'HTML', exact: true }).press('ArrowRight');
    assert(await page.locator('#report-panel').isVisible(), 'Keyboard tabs failed');
    await page.getByRole('tab', { name: /诊断/ }).press('Home');
    await page.locator('.settings summary').click();
    await page.getByRole('combobox', { name: '正文字号', exact: true }).selectOption('24');
    await page.waitForFunction(() => document.getElementById('code').value.includes('--reading-font:24.00px'));
    await complete();
    await page.locator('.settings summary').click();
    const matches = await page.evaluate(async () => {
      const html = await (await fetch(document.getElementById('download').href)).text();
      return html === document.getElementById('preview').srcdoc && html === document.getElementById('code').value;
    });
    assert(matches, 'Formatted download, preview and source differ');
    const pendingDownload = page.waitForEvent('download');
    await page.getByRole('link', { name: '下载 HTML' }).click();
    const download = await pendingDownload;
    assert(download.suggestedFilename() === 'sample.html', 'Wrong download filename');
    await download.saveAs('output/playwright/playground-sample.html');

    for (const sample of ['unicode.pdf', 'rotated.pdf', 'backgrounds.pdf']) {
      await page.locator(`[data-sample="${sample}"]`).click();
      await complete();
      assert(await page.locator('#file-info').innerText() === sample, `Wrong active sample: ${sample}`);
      if (sample === 'unicode.pdf') assert((await page.frameLocator('#preview').locator('main').innerText()).includes('中文段落跨行继续。'), 'Chinese text missing');
    }
    await page.evaluate(() => {
      const transfer = new DataTransfer();
      transfer.items.add(new File(['not a PDF'], 'broken.pdf', { type: 'application/pdf' }));
      const input = document.getElementById('file'); input.files = transfer.files;
      input.dispatchEvent(new Event('change', { bubbles: true }));
    });
    await page.waitForFunction(() => document.getElementById('status').textContent.startsWith('转换失败'));
    assert(await page.locator('#download').isHidden() && await page.locator('#code').inputValue() === '', 'Failed conversion retained stale output');
    await page.locator('#file').setInputFiles('web/sample.pdf');
    await complete();
    assert(await page.locator('h1').innerText() === 'sample.pdf', 'Local upload failed');
    await page.evaluate(async () => {
      const transfer = new DataTransfer();
      transfer.items.add(new File([await (await fetch('sample.pdf')).arrayBuffer()], 'dropped.pdf', { type: 'application/pdf' }));
      document.dispatchEvent(new DragEvent('drop', { dataTransfer: transfer, bubbles: true, cancelable: true }));
    });
    await complete();
    assert(await page.locator('h1').innerText() === 'dropped.pdf', 'File drop failed');

    await page.route('**/unicode.pdf', () => {});
    try {
      await page.locator('[data-sample="unicode.pdf"]').click();
      await page.getByRole('button', { name: '取消', exact: true }).click();
      await page.waitForFunction(() => document.getElementById('status').textContent.startsWith('已取消'));
      assert(await page.locator('#run').isEnabled() && await page.locator('#download').isHidden(), 'Cancellation did not reset controls');
      await page.locator('[data-sample="unicode.pdf"]').click();
      await page.locator('[data-sample="sample.pdf"]').click();
      await complete();
      assert(await page.locator('h1').innerText() === '图文排版', 'Superseded sample overwrote current document');
    } finally { await page.unroute('**/unicode.pdf'); }
    await page.getByRole('button', { name: '接入项目', exact: true }).click();
    assert(await page.getByRole('dialog').isVisible(), 'Integration dialog failed');
    await page.getByRole('button', { name: '关闭接入说明' }).click();

    for (const width of [768, 390, 320]) {
      await page.setViewportSize({ width, height: 844 });
      assert(await page.evaluate(() => document.documentElement.scrollWidth <= innerWidth), `Page overflows at ${width}px`);
      assert(await page.locator('.result-panel').isVisible() && await page.locator('.source-panel').isHidden(), 'Mobile default view failed');
      await page.getByRole('button', { name: '原文', exact: true }).click();
      assert(await page.locator('.source-panel').isVisible(), 'Mobile source switch failed');
      await page.getByRole('button', { name: '结果', exact: true }).click();
      await page.locator('.settings summary').click();
      const bounds = await page.locator('#reading').boundingBox();
      assert(bounds.x >= 0 && bounds.x + bounds.width <= width, 'Reading settings overflow');
      await page.locator('.settings summary').click();
    }
    assert(errors.length === 0, `Uncaught errors: ${errors.join(', ')}`);
    assert(requests.every(({ url, method }) => method === 'GET' && (!url.startsWith('http') || url.startsWith(origin + '/'))), 'Unexpected upload or external request');
    await page.goto(`${origin}/playground.html`);
    await complete();
    await page.setViewportSize({ width: 390, height: 844 });
    await page.screenshot({ path: 'output/playwright/playground-mobile.png' });
    await page.setViewportSize({ width: 1440, height: 960 });
    await page.screenshot({ path: 'output/playwright/playground-desktop.png' });
    return { passed: true, samples: 4, upload: true, drop: true, download: true, formatting: true,
      cancellation: true, supersession: true, keyboardTabs: true, responsiveWidths: [768, 390, 320], errors };
  } finally {
    page.off('pageerror', onError);
    page.off('request', onRequest);
  }
}
