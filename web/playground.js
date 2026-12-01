import { convertPdf, formatHtml } from './pure-converter.js';

const $ = id => document.getElementById(id);
const samples = [...document.querySelectorAll('[data-sample]')];
const tabs = [...document.querySelectorAll('[role="tab"]')];
let source = { name: 'sample.pdf', title: '图文排版', url: 'sample.pdf' };
let controller, pdfUrl, downloadUrl;
let baseHtml = '', outputHtml = '';

function status(message, state = 'pending') {
  $('status').textContent = message;
  $('status').dataset.state = state;
}
function readingOptions() {
  return { fontSize: Number($('font-size').value), lineHeight: Number($('line-height').value),
    captionFontSize: Number($('caption-size').value), contentWidth: Number($('content-width').value),
    hideRunning: $('hide-running').checked };
}
function busy(value) {
  $('run').disabled = value;
  $('reading').disabled = value || !baseHtml;
  $('cancel').hidden = $('progress').hidden = !value;
  $('download').hidden = value || !outputHtml;
  $('workspace').setAttribute('aria-busy', String(value));
}
function publish(html) {
  outputHtml = html;
  $('preview').srcdoc = html;
  $('preview').hidden = false;
  $('result-empty').hidden = true;
  $('code').value = html;
  if (downloadUrl) URL.revokeObjectURL(downloadUrl);
  downloadUrl = URL.createObjectURL(new Blob([html], { type: 'text/html;charset=utf-8' }));
  $('download').href = downloadUrl;
  $('download').download = source.name.replace(/\.pdf$/i, '') + '.html';
}
function resetOutput() {
  baseHtml = outputHtml = '';
  $('preview').hidden = true;
  $('preview').removeAttribute('srcdoc');
  $('result-empty').hidden = false;
  $('code').value = '';
  $('warnings').replaceChildren();
  $('report').textContent = '转换后显示诊断信息。';
  $('warning-count').textContent = '0';
  $('metrics').textContent = '等待转换';
  if (downloadUrl) URL.revokeObjectURL(downloadUrl);
  downloadUrl = undefined;
  $('download').removeAttribute('href');
}
async function run(formatOnly = false) {
  controller?.abort();
  const active = controller = new AbortController();
  const started = performance.now();
  if (!formatOnly) {
    resetOutput();
    $('document-title').textContent = source.title;
    $('file-info').textContent = source.name;
    $('original').hidden = $('open-pdf').hidden = true;
    $('original').removeAttribute('data');
    $('open-pdf').removeAttribute('href');
    $('source-empty').hidden = false;
    $('source-meta').textContent = '正在读取 PDF…';
    if (pdfUrl) URL.revokeObjectURL(pdfUrl);
    pdfUrl = undefined;
    for (const button of samples) button.setAttribute('aria-pressed', String(button.dataset.sample === source.url));
  }
  busy(true);
  $('progress').removeAttribute('value');
  status(formatOnly ? '正在更新阅读格式…' : '正在加载本地转换引擎…');
  try {
    if (formatOnly) {
      const html = await formatHtml(baseHtml, readingOptions(), { signal: active.signal });
      if (controller !== active) return;
      publish(html);
      status('阅读格式已更新，下载包含当前格式。', 'complete');
      return;
    }
    let blob = source.file;
    if (!blob) {
      const response = await fetch(source.url, { signal: active.signal });
      if (!response.ok) throw new Error('示例 PDF 加载失败，请重试或打开本地文件。');
      blob = await response.blob();
    }
    const bytes = new Uint8Array(await blob.arrayBuffer());
    if (controller !== active || active.signal.aborted) throw new DOMException('Cancelled', 'AbortError');
    pdfUrl = URL.createObjectURL(new Blob([bytes], { type: 'application/pdf' }));
    $('original').data = pdfUrl + '#toolbar=0&navpanes=0&view=FitH';
    $('open-pdf').href = pdfUrl;
    $('original').hidden = $('open-pdf').hidden = false;
    $('source-empty').hidden = true;
    const size = bytes.byteLength < 1048576 ? `${(bytes.byteLength / 1024).toFixed(1)} KB` : `${(bytes.byteLength / 1048576).toFixed(1)} MB`;
    $('source-meta').textContent = size;
    const result = await convertPdf(bytes, {
      password: $('password').value, reading: readingOptions(), signal: active.signal,
      onProgress: ({ page, total, stage }) => {
        if (controller !== active) return;
        if (total) { $('progress').max = total; $('progress').value = page; }
        status(stage === 'initialize' ? '正在初始化本地引擎…' : stage === 'output' ? '正在生成 HTML…' : `正在转换：${page} / ${total} 页…`);
      },
    });
    if (controller !== active) return;
    baseHtml = result.html;
    publish(result.html);
    for (const warning of result.warnings) {
      const item = document.createElement('li'); item.textContent = warning; $('warnings').append(item);
    }
    $('warning-count').textContent = String(result.warnings.length);
    $('report').textContent = JSON.stringify({ pages: result.pages, paragraphs: result.paragraphs,
      images: result.images, diagnostics: result.diagnostics }, null, 2);
    $('source-meta').textContent = `${result.pages} 页 · ${size}`;
    $('metrics').textContent = `${result.paragraphs} 段落 · ${result.images} 图片 · ${((performance.now() - started) / 1000).toFixed(2)} 秒`;
    status(`已转换 ${result.pages} 页，可对照原文并下载 HTML。`, 'complete');
  } catch (error) {
    if (controller !== active) return;
    status(error.name === 'AbortError' ? '已取消，可重新转换。' : `${formatOnly ? '格式更新失败' : '转换失败'}：${error.message}`, 'error');
    if (!formatOnly) $('metrics').textContent = error.name === 'AbortError' ? '已取消' : '转换未完成';
    if (!formatOnly && !pdfUrl) $('source-meta').textContent = 'PDF 未载入';
  } finally {
    if (controller === active) { controller = undefined; busy(false); }
  }
}
function openFile(file) {
  if (!file) return;
  if (!/\.pdf$/i.test(file.name) && file.type !== 'application/pdf') {
    status('请选择 PDF 文件。', 'error'); return;
  }
  source = { name: file.name, title: file.name, file };
  $('password').value = '';
  void run();
}
for (const button of samples) button.addEventListener('click', () => {
  source = { name: button.dataset.sample, title: button.querySelector('strong').textContent, url: button.dataset.sample };
  $('password').value = '';
  void run();
});
$('upload').addEventListener('click', () => $('file').click());
$('file').addEventListener('change', () => { openFile($('file').files[0]); $('file').value = ''; });
$('run').addEventListener('click', () => void run());
$('cancel').addEventListener('click', () => controller?.abort());
$('reading').addEventListener('change', () => { if (baseHtml && !controller) void run(true); });
$('password').addEventListener('keydown', event => {
  if (event.key === 'Enter' && !controller) { event.preventDefault(); void run(); }
});
function selectTab(tab) {
  for (const button of tabs) {
    const selected = button === tab;
    button.setAttribute('aria-selected', String(selected)); button.tabIndex = selected ? 0 : -1;
    $(button.getAttribute('aria-controls')).hidden = !selected;
  }
}
for (const tab of tabs) {
  tab.addEventListener('click', () => selectTab(tab));
  tab.addEventListener('keydown', event => {
    if (!['ArrowLeft', 'ArrowRight', 'Home', 'End'].includes(event.key)) return;
    event.preventDefault();
    const index = event.key === 'Home' ? 0 : event.key === 'End' ? tabs.length - 1 :
      (tabs.indexOf(tab) + (event.key === 'ArrowRight' ? 1 : -1) + tabs.length) % tabs.length;
    selectTab(tabs[index]); tabs[index].focus();
  });
}
for (const button of document.querySelectorAll('button[data-view]')) button.addEventListener('click', () => {
  document.body.dataset.view = button.dataset.view;
  for (const item of document.querySelectorAll('button[data-view]')) item.setAttribute('aria-pressed', String(item === button));
});
$('integration').addEventListener('click', () => $('integration-dialog').showModal());
document.addEventListener('keydown', event => {
  if ((event.metaKey || event.ctrlKey) && event.key === 'Enter' && !$('integration-dialog').open) {
    event.preventDefault(); if (!controller) void run();
  }
});
for (const name of ['dragenter', 'dragover', 'drop']) document.addEventListener(name, event => {
  if (!event.dataTransfer.types.includes('Files')) return;
  event.preventDefault();
  document.body.classList.toggle('dragging', name !== 'drop');
  if (name === 'drop') openFile(event.dataTransfer.files[0]);
});
document.addEventListener('dragleave', event => { if (!event.relatedTarget) document.body.classList.remove('dragging'); });
void run();
