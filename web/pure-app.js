import { convertPdf, formatHtml } from './pure-converter.js';

const $ = id => document.getElementById(id);
let controller;
let formatting;
let downloadUrl;
let baseHtml;
let revision = 0;
function readingOptions() {
  return { fontSize: Number($('font-size').value), lineHeight: Number($('line-height').value),
    captionFontSize: Number($('caption-size').value), headingScale: Number($('heading-scale').value),
    normalizeBodyFont: $('normalize-font').checked, hideRunning: $('hide-running').checked };
}
function publish(html) {
  $('preview').srcdoc = html;
  $('preview').hidden = false;
  if (downloadUrl) URL.revokeObjectURL(downloadUrl);
  downloadUrl = URL.createObjectURL(new Blob([html], { type: 'text/html;charset=utf-8' }));
  $('download').href = downloadUrl;
  $('download').hidden = false;
  $('reading').hidden = false;
}
async function reformat(source, current) {
  if (current !== revision) return;
  formatting?.abort();
  const active = formatting = new AbortController();
  try { return await formatHtml(source, readingOptions(), { signal: active.signal }); }
  finally { if (formatting === active) formatting = undefined; }
}
async function run(input) {
  if (controller) return;
  controller = new AbortController();
  revision++;
  formatting?.abort();
  baseHtml = undefined;
  $('reading').disabled = $('html-file').disabled = true;
  $('convert').disabled = $('sample').disabled = true;
  $('cancel').hidden = false;
  $('download').hidden = $('preview').hidden = true;
  $('warnings').replaceChildren();
  $('progress').hidden = false;
  $('progress').removeAttribute('value');
  $('status').textContent = 'Loading local conversion engine…';
  try {
    const bytes = await input;
    const result = await convertPdf(bytes, {
      password: $('password').value, signal: controller.signal,
      reading: readingOptions(),
      onProgress: ({ page, total, stage }) => {
        $('progress').max = total;
        $('progress').value = page;
        $('status').textContent = `${stage}: ${page} / ${total}…`;
      },
    });
    baseHtml = result.html;
    publish(result.html);
    for (const warning of result.warnings) {
      const item = document.createElement('li'); item.textContent = warning; $('warnings').append(item);
    }
    $('status').textContent = `Converted ${result.pages} pages · ${result.paragraphs} paragraphs · ${result.images} images`;
  } catch (error) {
    $('status').textContent = error.name === 'AbortError' ? 'Conversion cancelled.' : `Conversion failed: ${error.message}`;
  } finally {
    controller = undefined;
    $('convert').disabled = $('sample').disabled = false;
    $('cancel').hidden = $('progress').hidden = true;
    $('reading').disabled = $('html-file').disabled = false;
  }
}
$('form').addEventListener('submit', async event => {
  event.preventDefault();
  const file = $('file').files[0];
  if (file) await run(file.arrayBuffer().then(buffer => new Uint8Array(buffer)));
});
$('sample').addEventListener('click', () => {
  run(fetch('./sample.pdf').then(async response => {
    if (!response.ok) throw new Error('Run npm run fixture to generate the sample PDF.');
    return new Uint8Array(await response.arrayBuffer());
  }));
});
$('cancel').addEventListener('click', () => controller?.abort());
$('reading').addEventListener('change', async () => {
  if (!baseHtml || controller) return;
  const current = ++revision;
  $('download').hidden = true;
  $('status').textContent = '正在更新阅读格式…';
  try {
    const html = await reformat(baseHtml, current);
    if (current !== revision) return;
    publish(html);
    $('status').textContent = '阅读格式已更新，可下载当前 HTML。';
  } catch (error) {
    if (current !== revision) return;
    $('download').hidden = !downloadUrl;
    $('status').textContent = `格式化失败：${error.message}`;
  }
});
$('html-file').addEventListener('change', async () => {
  const file = $('html-file').files[0];
  if (!file || controller) return;
  const current = ++revision;
  formatting?.abort();
  $('status').textContent = '正在载入 HTML…';
  try {
    const source = await file.text();
    const html = await reformat(source, current);
    if (current !== revision) return;
    baseHtml = source;
    publish(html);
    $('warnings').replaceChildren();
    $('status').textContent = '已载入 HTML，可继续调整阅读格式。';
  } catch (error) {
    if (current === revision) $('status').textContent = `无法格式化：${error.message}`;
  }
});
