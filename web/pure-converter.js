/** A dedicated Worker owns one pure Rust WASM heap per conversion. */
export function convertPdf(bytes, { password, reading, signal, onProgress } = {}) {
  if (!(bytes instanceof Uint8Array)) return Promise.reject(new TypeError('Expected Uint8Array PDF bytes.'));
  if (bytes.byteLength > 64 * 1024 * 1024) return Promise.reject(new Error('PDF exceeds the 64 MiB input limit.'));
  if (signal?.aborted) return Promise.reject(new DOMException('Conversion cancelled.', 'AbortError'));
  let copy;
  try { copy = bytes.slice().buffer; }
  catch (error) { return Promise.reject(error); }
  return request({ bytes: copy, password, reading }, { signal, onProgress });
}

/** Apply reading styles to converter-produced HTML without reopening the PDF. */
export function formatHtml(html, options = {}) {
  if (typeof html !== 'string') return Promise.reject(new TypeError('Expected converted HTML text.'));
  if (html.length > 48 * 1024 * 1024) return Promise.reject(new Error('HTML exceeds 48 MiB.'));
  return request({ type: 'format', html, options });
}

function request(payload, { signal, onProgress } = {}) {
  return new Promise((resolve, reject) => {
    if (signal?.aborted) { reject(new DOMException('Conversion cancelled.', 'AbortError')); return; }
    const worker = new Worker(new URL('./pure-worker.js', import.meta.url), { type: 'module' });
    let settled = false;
    const finish = (callback, value) => {
      if (settled) return;
      settled = true;
      signal?.removeEventListener('abort', cancel);
      worker.terminate();
      callback(value);
    };
    const cancel = () => finish(reject, new DOMException('Conversion cancelled.', 'AbortError'));
    signal?.addEventListener('abort', cancel, { once: true });
    worker.onerror = event => finish(reject, new Error(event.message || 'Conversion Worker failed.'));
    worker.onmessageerror = () => finish(reject, new Error('Invalid conversion Worker message.'));
    worker.onmessage = ({ data }) => {
      if (data.type === 'progress') {
        try { onProgress?.({ page: data.page, total: data.total, stage: data.stage }); }
        catch (error) { finish(reject, error); }
      } else if (data.type === 'result') finish(resolve, data.result);
      else if (data.type === 'error') finish(reject, new Error(data.message));
    };
    try {
      worker.postMessage(payload, payload.bytes ? [payload.bytes] : []);
    } catch (error) { finish(reject, error); }
  });
}
