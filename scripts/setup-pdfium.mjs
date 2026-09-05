import { createHash } from 'node:crypto';
import { mkdir, readFile, writeFile, copyFile, rm, mkdtemp } from 'node:fs/promises';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { fileURLToPath } from 'node:url';
import { execFileSync } from 'node:child_process';

const version = '7902';
const url = `https://github.com/paulocoutinhox/pdfium-lib/releases/download/${version}/wasm.tgz`;
const sha256 = '153871da7e958a9440c84648eb45ddd9ad603efda9fcd8f021766dba5a9157a2';
const destination = fileURLToPath(new URL('../web/vendor/', import.meta.url));
const temp = await mkdtemp(join(tmpdir(), 'unweft-pdfium-'));
try {
  const archive = join(temp, 'wasm.tgz');
  if (process.env.PDFIUM_ARCHIVE) {
    await copyFile(process.env.PDFIUM_ARCHIVE, archive);
  } else {
    const response = await fetch(url);
    if (!response.ok) throw new Error(`PDFium download failed: ${response.status}`);
    await writeFile(archive, new Uint8Array(await response.arrayBuffer()));
  }
  const actual = createHash('sha256').update(await readFile(archive)).digest('hex');
  if (actual !== sha256) throw new Error(`PDFium checksum mismatch: ${actual}`);
  execFileSync('tar', ['-xzf', archive, '-C', temp, 'release/node/pdfium.js', 'release/node/pdfium.wasm']);
  await mkdir(destination, { recursive: true });
  for (const file of ['pdfium.js', 'pdfium.wasm']) {
    await copyFile(join(temp, 'release/node', file), join(destination, file));
  }
  await writeFile(join(destination, 'build.json'), JSON.stringify({ version, url, sha256 }, null, 2));
  console.log(`PDFium ${version} verified and installed in web/vendor`);
} finally {
  await rm(temp, { recursive: true, force: true });
}
