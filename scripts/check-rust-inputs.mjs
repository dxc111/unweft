import assert from 'node:assert/strict';
import { convertPdf } from '../web/pure-converter.js';

// Validation must reject through the Promise contract before creating a Worker.
const bytes = new Uint8Array(10);
structuredClone(bytes.buffer, { transfer: [bytes.buffer] });
let promise;
assert.doesNotThrow(() => { promise = convertPdf(bytes); });
await assert.rejects(promise, TypeError);
const controller = new AbortController();
controller.abort();
await assert.rejects(convertPdf(new Uint8Array([1]), { signal: controller.signal }), { name: 'AbortError' });
console.log('Detached input and pre-aborted conversion: PASS');
