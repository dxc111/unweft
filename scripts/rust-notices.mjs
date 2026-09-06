import { execFileSync } from 'node:child_process';
import { readFileSync, readdirSync, writeFileSync } from 'node:fs';
import { dirname, join } from 'node:path';

const metadata = JSON.parse(execFileSync('cargo', ['metadata', '--manifest-path', 'crates/unweft/Cargo.toml',
  '--locked', '--offline', '--format-version', '1', '--filter-platform', 'wasm32-unknown-unknown'], { encoding: 'utf8', maxBuffer: 8 * 1024 * 1024 }));
const resolved = new Set(metadata.resolve.nodes.map(node => node.id));
const notices = ['Unweft WASM 构建的第三方声明。以下许可证与版权条款保留原文。\n'];
for (const pkg of metadata.packages.filter(pkg => pkg.source && resolved.has(pkg.id))) {
  const root = dirname(pkg.manifest_path);
  notices.push(`\n${pkg.name} ${pkg.version} — ${pkg.license || '请参阅该依赖的声明文件'}\n${pkg.repository || ''}\n`);
  for (const entry of readdirSync(root, { recursive: true, withFileTypes: true })) {
    if (!entry.isFile() || !/^(LICENSE|LICENCE|COPYING|NOTICE)([._-].*)?$/i.test(entry.name)) continue;
    const path = join(entry.parentPath, entry.name);
    notices.push(`\n--- ${path.slice(root.length + 1)} ---\n${readFileSync(path, 'utf8')}\n`);
  }
}
for (const name of ['NOTICE.md', 'LICENSE-lopdf', 'LICENSE-FOXIT', 'LICENSE-hayro-MIT', 'LICENSE-NOTO', 'zapfdingbats.txt']) {
  notices.push(`\n--- 随包字体数据：${name} ---\n${readFileSync(`crates/unweft/data/${name}`, 'utf8')}\n`);
}
writeFileSync('web/pure-pkg/THIRD_PARTY_NOTICES.txt', notices.join(''));
