// Runs the wasm game on a worker thread so that the game's blocking code
// (frame_delay, vsync waits, ...) can stay a 1:1 translation of the original.
'use strict';

const SCREEN_W = 640, SCREEN_H = 400;
const VSYNC_HZ = 56.423; // PC-98 vertical refresh
const VSYNC_MS = 1000 / VSYNC_HZ;

let ctx = null;
let memory = null;
let keyBytes = null;
let keyEvents = null;
let sleepCell = null;
let assetsBase = 'assets/';

let vsyncStart = 0;
let vsyncTick = 0;

class ExecSignal extends Error {
  constructor(exe) {
    super('exec ' + exe);
    this.exe = exe;
  }
}

const resdata = new Map(); // id -> Uint8Array (resident data, survives exec)
const textDecoder = new TextDecoder('utf-8');
const fileCache = new Map(); // lowercased name -> Uint8Array | null
const savedFiles = new Map(); // files the game wrote (score, config), lowercased name -> Uint8Array

function readString(ptr, len) {
  return textDecoder.decode(new Uint8Array(memory.buffer, ptr, len));
}

function loadFile(name) {
  const key = name.toLowerCase();
  if (savedFiles.has(key)) return savedFiles.get(key);
  if (fileCache.has(key)) return fileCache.get(key);
  let data = null;
  try {
    // Synchronous XHR is allowed in workers; the dev server resolves names
    // case-insensitively inside assets/.
    const xhr = new XMLHttpRequest();
    xhr.open('GET', assetsBase + encodeURIComponent(name), false);
    xhr.responseType = 'arraybuffer';
    xhr.send();
    if (xhr.status === 200) data = new Uint8Array(xhr.response);
  } catch (e) {
    data = null;
  }
  fileCache.set(key, data);
  return data;
}

const imports = {
  env: {
    host_present(ptr, w, h) {
      const px = new Uint8ClampedArray(memory.buffer, ptr, w * h * 4);
      ctx.putImageData(new ImageData(px, w, h), 0, 0);
    },

    // Blocks until the next vsync tick (56.423 Hz), without drifting.
    host_wait_vsync() {
      const now = performance.now();
      if (vsyncTick === 0) vsyncStart = now;
      vsyncTick++;
      let target = vsyncStart + vsyncTick * VSYNC_MS;
      if (target < now - 3 * VSYNC_MS) {
        // We fell behind (tab was hidden, ...): resynchronize instead of
        // running a burst of catch-up frames.
        vsyncStart = now;
        vsyncTick = 0;
        return;
      }
      const wait = target - now;
      if (wait > 0) Atomics.wait(sleepCell, 0, 0, wait);
    },

    // Plain sleep (DOS delay()); does not present a frame.
    host_sleep(ms) {
      if (ms > 0) Atomics.wait(sleepCell, 0, 0, ms);
    },

    // DOS exec(): ends this executable and starts another one. The exception
    // unwinds out of the wasm code; the main thread starts the next worker.
    host_exec(namePtr, nameLen) {
      const exe = readString(namePtr, nameLen);
      postMessage({ type: 'exec', exe });
      throw new ExecSignal(exe);
    },

    host_resdata_get(idPtr, idLen, dst, cap) {
      const d = resdata.get(readString(idPtr, idLen));
      if (!d) return -1;
      if (cap > 0) new Uint8Array(memory.buffer, dst, Math.min(cap, d.length)).set(d.subarray(0, cap));
      return d.length;
    },

    host_resdata_set(idPtr, idLen, src, len) {
      const id = readString(idPtr, idLen);
      if (len < 0) {
        resdata.delete(id);
        postMessage({ type: 'resdata', id, bytes: null });
      } else {
        const bytes = new Uint8Array(memory.buffer, src, len).slice();
        resdata.set(id, bytes);
        postMessage({ type: 'resdata', id, bytes });
      }
    },

    host_key_events() {
      return Atomics.load(keyEvents, 0) >>> 0;
    },

    host_file_save(namePtr, nameLen, src, len) {
      const name = readString(namePtr, nameLen);
      const bytes = new Uint8Array(memory.buffer, src, len).slice();
      savedFiles.set(name.toLowerCase(), bytes);
      postMessage({ type: 'savefile', name, bytes });
    },

    host_key_group(group) {
      return group < 16 ? Atomics.load(keyBytes, group) : 0;
    },

    host_log(ptr, len) {
      postMessage({ type: 'log', text: readString(ptr, len) });
    },

    host_file_size(namePtr, nameLen) {
      const d = loadFile(readString(namePtr, nameLen));
      return d ? d.length : -1;
    },

    host_file_read(namePtr, nameLen, offset, dst, len) {
      const d = loadFile(readString(namePtr, nameLen));
      if (!d || offset >= d.length) return 0;
      const n = Math.min(len, d.length - offset);
      new Uint8Array(memory.buffer, dst, n).set(d.subarray(offset, offset + n));
      return n;
    },
  },
};

onmessage = async (e) => {
  const { canvas, sab, wasmUrl, entry } = e.data;
  assetsBase = e.data.assetsBase || assetsBase;
  for (const [id, bytes] of e.data.resdata || []) resdata.set(id, bytes);
  try {
    keyBytes = new Uint8Array(sab, 0, 16);
    sleepCell = new Int32Array(sab, 16, 1);
    keyEvents = new Int32Array(sab, 20, 1);
    for (const [name, bytes] of e.data.savedFiles || []) savedFiles.set(name.toLowerCase(), bytes);
    canvas.width = SCREEN_W;
    canvas.height = SCREEN_H;
    ctx = canvas.getContext('2d', { alpha: false });

    const resp = await fetch(wasmUrl);
    const bytes = await resp.arrayBuffer();
    const { instance } = await WebAssembly.instantiate(bytes, imports);
    memory = instance.exports.memory;

    if (typeof instance.exports[entry] !== 'function') {
      postMessage({ type: 'error', text: `"${entry}" is not ported yet (no such export in the wasm module)` });
      return;
    }
    postMessage({ type: 'started' });
    instance.exports[entry](); // blocks until the "executable" exits
    postMessage({ type: 'exited' });
  } catch (err) {
    if (err instanceof ExecSignal) return; // the main thread takes over
    postMessage({ type: 'error', text: String(err && err.stack || err) });
  }
};
