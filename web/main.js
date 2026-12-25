// Main thread: canvas, keyboard, worker start. The game itself runs in worker.js.
'use strict';

// Shared memory layout (see worker.js):
//   bytes 0..15  : PC-98 key groups (bit mask of held keys per group)
//   bytes 16..19 : Int32 cell used only for Atomics.wait() sleeping
//   bytes 20..23 : Int32 counter of keystrokes (the BIOS keyboard buffer)
const sab = new SharedArrayBuffer(64);
const keyBytes = new Uint8Array(sab, 0, 16);
const keyEvents = new Int32Array(sab, 20, 1);

// KeyboardEvent.code -> [PC-98 key group, bit], see
// platform/x86real/pc98/keyboard.hpp in ReC98.
const KEYMAP = {
  Escape: [0, 0x01], Digit1: [0, 0x02], Digit2: [0, 0x04], Digit3: [0, 0x08],
  Digit4: [0, 0x10], Digit5: [0, 0x20], Digit6: [0, 0x40], Digit7: [0, 0x80],

  Digit8: [1, 0x01], Digit9: [1, 0x02], Digit0: [1, 0x04], Minus: [1, 0x08],
  Equal: [1, 0x10], IntlYen: [1, 0x20], Backspace: [1, 0x40], Tab: [1, 0x80],

  KeyQ: [2, 0x01], KeyW: [2, 0x02], KeyE: [2, 0x04], KeyR: [2, 0x08],
  KeyT: [2, 0x10], KeyY: [2, 0x20], KeyU: [2, 0x40], KeyI: [2, 0x80],

  KeyO: [3, 0x01], KeyP: [3, 0x02], BracketLeft: [3, 0x04], BracketRight: [3, 0x08],
  Enter: [3, 0x10], KeyA: [3, 0x20], KeyS: [3, 0x40], KeyD: [3, 0x80],

  KeyF: [4, 0x01], KeyG: [4, 0x02], KeyH: [4, 0x04], KeyJ: [4, 0x08],
  KeyK: [4, 0x10], KeyL: [4, 0x20], Semicolon: [4, 0x40], Quote: [4, 0x80],

  Backslash: [5, 0x01], KeyZ: [5, 0x02], KeyX: [5, 0x04], KeyC: [5, 0x08],
  KeyV: [5, 0x10], KeyB: [5, 0x20], KeyN: [5, 0x40], KeyM: [5, 0x80],

  Comma: [6, 0x01], Period: [6, 0x02], Slash: [6, 0x04], IntlRo: [6, 0x08],
  Space: [6, 0x10], Convert: [6, 0x20], PageUp: [6, 0x40], PageDown: [6, 0x80],

  Insert: [7, 0x01], Delete: [7, 0x02], ArrowUp: [7, 0x04], ArrowLeft: [7, 0x08],
  ArrowRight: [7, 0x10], ArrowDown: [7, 0x20], Home: [7, 0x40], End: [7, 0x80],

  NumpadSubtract: [8, 0x01], NumpadDivide: [8, 0x02], Numpad7: [8, 0x04], Numpad8: [8, 0x08],
  Numpad9: [8, 0x10], NumpadMultiply: [8, 0x20], Numpad4: [8, 0x40], Numpad5: [8, 0x80],

  Numpad6: [9, 0x01], NumpadAdd: [9, 0x02], Numpad1: [9, 0x04], Numpad2: [9, 0x08],
  Numpad3: [9, 0x10], NumpadEqual: [9, 0x20], Numpad0: [9, 0x40], NumpadComma: [9, 0x80],

  NumpadDecimal: [10, 0x01],

  Pause: [12, 0x01], PrintScreen: [12, 0x02], F1: [12, 0x04], F2: [12, 0x08],
  F3: [12, 0x10], F4: [12, 0x20], F5: [12, 0x40], F6: [12, 0x80],
  F7: [13, 0x01], F8: [13, 0x02], F9: [13, 0x04], F10: [13, 0x08],

  ShiftLeft: [14, 0x01], ShiftRight: [14, 0x01], CapsLock: [14, 0x02],
  AltLeft: [14, 0x08], ControlLeft: [14, 0x10], ControlRight: [14, 0x10],
};

// Keys the browser must keep for itself (reload, devtools, fullscreen).
const BROWSER_KEYS = new Set(['F5', 'F11', 'F12']);

const $ = (id) => document.getElementById(id);
const statusEl = $('status');
const logEl = $('log');
let running = false;

function log(line) {
  logEl.textContent += line + '\n';
  logEl.scrollTop = logEl.scrollHeight;
}

function onKey(down, e) {
  if (!running) return;
  const m = KEYMAP[e.code];
  if (!m || BROWSER_KEYS.has(e.code) || e.metaKey) return;
  e.preventDefault();
  // Modifier keys (group 14) don't produce keystrokes
  if (down && m[0] !== 14 && !e.repeat) Atomics.add(keyEvents, 0, 1);
  if (down) Atomics.or(keyBytes, m[0], m[1]);
  else Atomics.and(keyBytes, m[0], ~m[1] & 0xFF);
}
addEventListener('keydown', (e) => onKey(true, e));
addEventListener('keyup', (e) => onKey(false, e));
addEventListener('blur', () => { for (let i = 0; i < 16; i++) Atomics.store(keyBytes, i, 0); });

// Executables of the original game, and the wasm export that runs each one.
const ENTRIES = { zunsoft: 'zunsoft_main', op: 'op_main', reiiden: 'reiiden_main', fuuin: 'fuuin_main' };

const resdata = new Map(); // resident data that survives exec(), see worker.js

// Files written by the game (score files, configuration) persist in localStorage.
const FILE_PREFIX = 'th01file:';
const savedFiles = new Map();
const b64 = (bytes) => btoa(String.fromCharCode(...bytes));
const unb64 = (s) => Uint8Array.from(atob(s), (c) => c.charCodeAt(0));
try {
  for (let i = 0; i < localStorage.length; i++) {
    const k = localStorage.key(i);
    if (k.startsWith(FILE_PREFIX)) savedFiles.set(k.slice(FILE_PREFIX.length), unb64(localStorage.getItem(k)));
  }
} catch (e) { /* storage unavailable: files only live until reload */ }
let worker = null;

function startExe(entry) {
  if (worker) worker.terminate();
  // A canvas can only be transferred once: use a fresh one for every executable.
  const old = $('screen');
  const canvas = old.cloneNode(false);
  old.replaceWith(canvas);
  const offscreen = canvas.transferControlToOffscreen();

  worker = new Worker('worker.js');
  const me = worker;
  worker.onmessage = (e) => {
    if (me !== worker) return;
    const d = e.data;
    if (d.type === 'log') log(d.text);
    else if (d.type === 'started') statusEl.textContent = `Работает: ${entry}`;
    else if (d.type === 'savefile') {
      savedFiles.set(d.name, d.bytes);
      try { localStorage.setItem(FILE_PREFIX + d.name, b64(d.bytes)); } catch (e) { log('could not persist ' + d.name); }
    }
    else if (d.type === 'resdata') { if (d.bytes) resdata.set(d.id, d.bytes); else resdata.delete(d.id); }
    else if (d.type === 'exec' && d.exe === '') {
      running = false;
      statusEl.textContent = 'Программа завершена (exit). Перезагрузи страницу для повторного запуска.';
    }
    else if (d.type === 'exec') {
      const next = ENTRIES[d.exe.toLowerCase()];
      log(`exec ${d.exe}`);
      if (next) startExe(next);
      else { running = false; statusEl.textContent = `Неизвестная программа: ${d.exe}`; }
    }
    else if (d.type === 'exited') { running = false; statusEl.textContent = 'Завершено. Перезагрузи страницу для повторного запуска.'; }
    else if (d.type === 'error') { running = false; statusEl.textContent = 'Ошибка'; log('ERROR: ' + d.text); }
  };
  worker.onerror = (e) => { running = false; statusEl.textContent = 'Ошибка воркера'; log('WORKER ERROR: ' + e.message); };
  running = true;
  statusEl.textContent = 'Загрузка…';
  worker.postMessage({
    canvas: offscreen, sab, wasmUrl: 'th01_web.wasm', assetsBase: 'assets/', entry,
    resdata: [...resdata.entries()],
    savedFiles: [...savedFiles.entries()],
  }, [offscreen]);
}

$('start').onclick = () => {
  if (!crossOriginIsolated) {
    statusEl.textContent = 'Нет cross-origin isolation: запусти через tools/serve.py (нужны COOP/COEP).';
    return;
  }
  $('start').disabled = true;
  $('exe').disabled = true;
  startExe($('exe').value);
};

if (!crossOriginIsolated) {
  statusEl.textContent = 'Нет cross-origin isolation: запусти через tools/serve.py';
}
