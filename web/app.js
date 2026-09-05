import { convertPdf } from './converter.js';

const $ = id => document.getElementById(id);
let controller;
let downloadUrl;
async function run(input) {
  if (controller) return;
  controller = new AbortController();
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
      onProgress: ({ page, total }) => {
        $('progress').max = total;
        $('progress').value = page;
        $('status').textContent = `Reading page ${page} of ${total}…`;
      },
    });
    $('preview').srcdoc = result.html;
    $('preview').hidden = false;
    if (downloadUrl) URL.revokeObjectURL(downloadUrl);
    downloadUrl = URL.createObjectURL(new Blob([result.html], { type: 'text/html;charset=utf-8' }));
    $('download').href = downloadUrl;
    $('download').hidden = false;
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
