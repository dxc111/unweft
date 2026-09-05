/** One conversion per Worker; disposing it releases both WASM heaps. */
export function convertPdf(bytes, { password, signal, onProgress } = {}) {
  return new Promise((resolve, reject) => {
    if (!(bytes instanceof Uint8Array)) { reject(new TypeError('Expected Uint8Array PDF bytes.')); return; }
    if (bytes.byteLength > 64 * 1024 * 1024) { reject(new Error('PDF exceeds the 64 MiB input limit.')); return; }
    if (signal?.aborted) { reject(new DOMException('Conversion cancelled.', 'AbortError')); return; }
    const worker = new Worker(new URL('./worker.js', import.meta.url));
    const finish = (callback, value) => {
      signal?.removeEventListener('abort', cancel);
      worker.terminate();
      callback(value);
    };
    const cancel = () => finish(reject, new DOMException('Conversion cancelled.', 'AbortError'));
    signal?.addEventListener('abort', cancel, { once: true });
    worker.onerror = event => finish(reject, new Error(event.message || 'Conversion Worker failed.'));
    worker.onmessage = ({ data }) => {
      if (data.type === 'progress') {
        try { onProgress?.({ page: data.page, total: data.total }); }
        catch (error) { finish(reject, error); }
      } else if (data.type === 'result') { finish(resolve, data.result); }
      else if (data.type === 'error') { finish(reject, new Error(data.message)); }
    };
    // Keep ownership of the caller's buffer; transfer an exact independent copy.
    const copy = bytes.slice();
    worker.postMessage({ bytes: copy.buffer, password }, [copy.buffer]);
  });
}
