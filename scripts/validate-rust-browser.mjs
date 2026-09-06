import { readFile, writeFile, mkdir } from 'node:fs/promises';
import { spawn } from 'node:child_process';
import { resolve } from 'node:path';
import { createHash } from 'node:crypto';

const output = resolve(process.argv[4] || 'output/pure-rust-migration/browser');
await mkdir(output, { recursive: true });
const inventory = JSON.parse(await readFile(process.argv[2] || 'output/downloads-test/inventory.json', 'utf8'));
const selected = process.argv[3] ? process.argv[3].split(',') : undefined;
const cli = process.env.PLAYWRIGHT_CLI;
if (!cli) throw new Error('Set PLAYWRIGHT_CLI to the installed @playwright/cli/playwright-cli.js path.');
const conversionTimeout = Number(process.env.RUST_BROWSER_TIMEOUT_MS || 120000);
if (!Number.isInteger(conversionTimeout) || conversionTimeout < 1000 || conversionTimeout > 1800000) throw new Error('Invalid RUST_BROWSER_TIMEOUT_MS');
const session = process.env.PLAYWRIGHT_SESSION;
const url = process.env.RUST_BROWSER_URL || 'http://127.0.0.1:4173/pure.html';
const limits = process.env.RUST_LIMITS_FILE ? JSON.parse(await readFile(process.env.RUST_LIMITS_FILE, 'utf8')) : undefined;
function command(args) {
  return new Promise((resolve, reject) => {
    if (session) args = [`-s=${session}`, ...args];
    const child = spawn(process.execPath, [cli, ...args], { stdio: ['ignore', 'pipe', 'pipe'] });
    let stdout = '', stderr = '';
    child.stdout.on('data', chunk => stdout += chunk);
    child.stderr.on('data', chunk => stderr += chunk);
    const timer = setTimeout(() => child.kill('SIGTERM'), conversionTimeout + 30000);
    child.on('close', code => {
      clearTimeout(timer);
      if (code) reject(new Error(stderr || stdout || `CLI exit ${code}`)); else resolve(stdout.trim());
    });
    child.on('error', reject);
  });
}
await command(['open', url]);
const wasm = await readFile(process.env.RUST_WASM_FILE || 'web/pure-pkg/unweft_bg.wasm');
await writeFile(`${output}/build.json`, JSON.stringify({ wasmSha256: createHash('sha256').update(wasm).digest('hex'), wasmBytes: wasm.length }));
const results = [];
for (const item of inventory) {
  if (selected && !selected.includes(item.id)) continue;
  const script = `async page => {
    await page.locator('#file').setInputFiles(${JSON.stringify(item.source)});
    const result = await page.evaluate(async () => {
      const {convertPdf} = await import('./pure-converter.js');
      const bytes = new Uint8Array(await document.querySelector('#file').files[0].arrayBuffer());
      const started=performance.now();
      const controller=new AbortController();
      let progress;
      const timer=setTimeout(()=>controller.abort(),${conversionTimeout});
      try {
        const result=await convertPdf(bytes,{signal:controller.signal,limits:${JSON.stringify(limits)},onProgress:p=>{progress=p}});
        window.__acceptanceHtml = result.html;
        const doc=new DOMParser().parseFromString(result.html,'text/html');
        const text=doc.body.textContent;
        const broken=[...text].filter(c=>c==='\uFFFD').length;
        for (const image of doc.images) {
          const bitmap=await createImageBitmap(await(await fetch(image.src)).blob());
          if (!bitmap.width || !bitmap.height) throw new Error('Empty PNG');bitmap.close();
        }
        const htmlSha256 = [...new Uint8Array(await crypto.subtle.digest('SHA-256', new TextEncoder().encode(result.html)))].map(b=>b.toString(16).padStart(2,'0')).join('');
        return {ok:true,seconds:(performance.now()-started)/1000,pages:result.pages,htmlSha256,
          browser:navigator.userAgent,
          paragraphs:result.paragraphs,images:result.images,wasmMemoryBytes:result.wasmMemoryBytes,
          htmlBytes:new TextEncoder().encode(result.html).length,characters:text.length,replacementCharacters:broken,
          captions:[...doc.querySelectorAll('figcaption')].map(p=>p.textContent),
          warnings:result.warnings,diagnostics:result.diagnostics,
          callerBufferBytes:bytes.length};
      } catch(error) {return {ok:false,error:String(error),progress,seconds:(performance.now()-started)/1000};}
      finally {clearTimeout(timer);}
    });
    if (result.ok) {
      const downloadPending = page.waitForEvent('download');
      await page.evaluate(() => {
        const url = URL.createObjectURL(new Blob([window.__acceptanceHtml], {type:'text/html'}));
        const anchor = document.createElement('a'); anchor.href = url; anchor.download = 'converted.html'; anchor.click();
        delete window.__acceptanceHtml;
        setTimeout(() => URL.revokeObjectURL(url), 1000);
      });
      await (await downloadPending).saveAs(${JSON.stringify(`${output}/${item.id}.html`)});
    }
    return result;
  }`;
  const filename = `${output}/${item.id}-run.js`;
  await writeFile(filename, script);
  let result;
  try { result = JSON.parse(await command(['--raw', 'run-code', '--filename', filename])); }
  catch (error) { result = { ok: false, harnessError: String(error) }; }
  results.push({ id: item.id, sourcePages: item.pages, limits, ...result });
  await writeFile(`${output}/results.json`, JSON.stringify(results, null, 2));
  console.log(item.id, result.ok, result.seconds?.toFixed(2), result.error || `${result.pages} pages / ${result.images} images`);
}
