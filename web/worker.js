/* Classic Worker: the pinned Emscripten build and wasm-bindgen use global factories. */
importScripts('./vendor/pdfium.js', './pkg/unweft_pdfium.js');

const ready = (async () => {
  const pdfium = await PDFiumModule({
    locateFile: name => new URL(`./vendor/${name}`, self.location.href).href,
  });
  const rust = await wasm_bindgen({ module_or_path: new URL('./pkg/unweft_pdfium_bg.wasm', self.location.href) });
  if (!wasm_bindgen.initialize_pdfium_render(pdfium, rust, false)) {
    throw new Error('Could not initialize the PDFium WASM bridge.');
  }
})();

self.onmessage = async ({ data }) => {
  try {
    await ready;
    const result = wasm_bindgen.convert_pdf(new Uint8Array(data.bytes), data.password || undefined,
      (page, total) => self.postMessage({ type: 'progress', page, total }));
    self.postMessage({ type: 'result', result });
  } catch (error) {
    self.postMessage({ type: 'error', message: error?.message ?? String(error) });
  }
};

ready.catch(error => self.postMessage({ type: 'error', message: error?.message ?? String(error) }));
