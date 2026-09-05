import init, { RustConversion, format_reading_html } from './pure-pkg/unweft.js';

self.onmessage = async ({ data }) => {
  let conversion;
  try {
    self.postMessage({ type: 'progress', stage: 'initialize', page: 0, total: 0 });
    const wasm = await init();
    if (data.type === 'format') {
      self.postMessage({ type: 'result', result: format_reading_html(data.html, data.options) });
      return;
    }
    conversion = new RustConversion(new Uint8Array(data.bytes), data.password);
    const total = conversion.pages();
    for (let page = 0; page < total; page++) {
      self.postMessage({ type: 'progress', stage: 'extract-and-reconstruct', page, total });
      conversion.step();
    }
    self.postMessage({ type: 'progress', stage: 'output', page: total, total });
    const result = conversion.finish();
    if (data.reading) result.html = format_reading_html(result.html, data.reading);
    result.wasmMemoryBytes = wasm.memory.buffer.byteLength;
    self.postMessage({ type: 'result', result });
  } catch (error) {
    self.postMessage({ type: 'error', message: error?.message || String(error) });
  } finally { conversion?.free(); }
};
