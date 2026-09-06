import init, { RustConversion, format_reading_html } from './pure-pkg/unweft.js';

self.onmessage = async ({ data }) => {
  let conversion;
  let stage = 'initialize', currentPage = 0, total = 0;
  try {
    self.postMessage({ type: 'progress', stage: 'initialize', page: 0, total: 0 });
    const wasm = await init();
    if (data.type === 'format') {
      self.postMessage({ type: 'result', result: format_reading_html(data.html, data.options, data.limits) });
      return;
    }
    conversion = new RustConversion(new Uint8Array(data.bytes), data.password, data.limits, data.mathPixelRatio);
    total = conversion.pages();
    stage = 'extract-and-reconstruct';
    for (let page = 0; page < total; page++) {
      currentPage = page + 1;
      self.postMessage({ type: 'progress', stage: 'extract-and-reconstruct', page, total });
      conversion.step();
    }
    stage = 'output';
    self.postMessage({ type: 'progress', stage: 'output', page: total, total });
    const result = conversion.finish();
    if (data.reading) result.html = format_reading_html(result.html, data.reading, data.limits);
    result.wasmMemoryBytes = wasm.memory.buffer.byteLength;
    self.postMessage({ type: 'result', result });
  } catch (error) {
    self.postMessage({ type: 'error', message: `${error?.message || String(error)} (${stage}, page ${currentPage}/${total})` });
  }
  // The caller terminates this one-request Worker on result/error/cancellation.
  // A WASM trap may leave its borrow flag set; calling free then masks that error.
};
