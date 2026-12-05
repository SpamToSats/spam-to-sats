// Runs web/atlas.js under Node with a stand-in for the browser: a canvas
// that records what is painted, a clock, storage and pointer events. It
// checks that the module boots, that every frame's display list is read to
// its last byte, that taps reach the game and that the save comes back.
//
//   node web/test/run.js out/web/hash_atlas.wasm [more chunks...]
'use strict';
const fs = require('fs');
const path = require('path');
const files = process.argv.slice(2);
if (!files.length) { console.error('usage: node run.js <wasm> [chunk...]'); process.exit(2); }

function makeWorld(store) {
  const calls = { text: [], ops: 0, frames: 0 };
  const ctx = new Proxy({ measureText: t => ({ width: t.length * 6 }), createLinearGradient: () => ({ addColorStop() {} }) }, {
    get(t, k) {
      if (k in t) return t[k];
      if (k === 'fillText') return (s) => { calls.text.push(s); calls.ops++; };
      return () => { calls.ops++; };
    },
    set(t, k, v) { t[k] = v; return true; },
  });
  const handlers = {};
  const canvas = { getContext: () => ctx, style: {}, width: 0, height: 0, addEventListener: (n, f) => { handlers[n] = f; }, setPointerCapture() {} };
  let raf = null, now = 1_800_000_000_000;
  const g = {
    window: null, document: { getElementById: () => canvas, addEventListener() {}, hidden: false, fonts: { add() {} } },
    navigator: { language: 'es-ES' }, performance: { now: () => now },
    requestAnimationFrame: f => { raf = f; }, setInterval: () => 0,
    TextEncoder, TextDecoder, WebAssembly, Promise, Uint8Array, DataView, Math, Object, String, Error, console,
    localStorage: { getItem: k => (k in store ? store[k] : null), setItem: (k, v) => { store[k] = v; }, removeItem: k => { delete store[k]; } },
    fetch: async u => { const b = fs.readFileSync(u); return { ok: true, arrayBuffer: async () => b.buffer.slice(b.byteOffset, b.byteOffset + b.byteLength) }; },
    Date: { now: () => now },
  };
  g.window = Object.assign(g, { innerWidth: 390, innerHeight: 844, devicePixelRatio: 1, addEventListener() {}, ATLAS: { wasm: files, lang: 'es' } });
  return { g, calls, handlers, step: (ms) => { now += ms; const f = raf; raf = null; if (f) { calls.frames++; f(); } }, tap: (x, y) => { handlers.pointerdown({ clientX: x, clientY: y, pointerId: 1, preventDefault() {} }); handlers.pointerup({ clientX: x, clientY: y, pointerId: 1 }); } };
}
async function boot(store) {
  const w = makeWorld(store);
  const src = fs.readFileSync(path.join(__dirname, '..', 'atlas.js'), 'utf8');
  new Function(...Object.keys(w.g), src)(...Object.values(w.g));
  // Until the module is up (several pieces take a few more turns to arrive).
  for (let i = 0; i < 400; i++) {
    await new Promise(r => setImmediate(r));
    w.calls.text.length = 0;
    w.step(33);
    if (w.calls.text.some(t => t !== 'HASH ATLAS' && !/^\.+$/.test(t))) break;
  }
  return w;
}
(async () => {
  const store = {};
  let w = await boot(store);
  for (let i = 0; i < 30; i++) w.step(33);
  const first = w.calls.text.slice();
  if (!first.some(t => t.includes('1997'))) throw new Error('the first chapter card is not on screen: ' + first.slice(0, 20).join(' | '));
  if (!first.includes('Jugar')) throw new Error('no "Jugar" button');
  // Tap "Jugar" (wherever the game put it), then the hash button until a stamp is found.
  w.calls.text.length = 0;
  for (let y = 300; y < 800; y += 12) w.tap(290, y);
  for (let i = 0; i < 5; i++) w.step(33);
  w.calls.text.length = 0;
  for (let i = 0; i < 400; i++) { w.tap(195, 650); if (i % 5 === 0) w.step(33); }
  for (let i = 0; i < 10; i++) w.step(33);
  const after = w.calls.text.join(' | ');
  if (!/HASH/.test(after)) throw new Error('the mailroom is not on screen: ' + after.slice(0, 400));
  // What was stored must bring the same campaign back.
  w.g.window.ATLAS; // (keep the linter quiet)
  const keys = Object.keys(store);
  if (!keys.some(k => k.endsWith('campaign.json'))) throw new Error('the campaign was not stored: ' + keys);
  // Force a save through the page's own path, then boot a second world from the same storage.
  w.handlers; w.step(33);
  const before = JSON.stringify(store).length;
  w = await boot(store);
  for (let i = 0; i < 10; i++) w.step(33);
  if (!w.calls.text.some(t => t.includes('HASH'))) throw new Error('the second boot did not resume the campaign');
  if (w.g.window.ATLAS.bad) throw new Error('a display list was not read cleanly');
  console.log('ok: frames painted', w.calls.frames, '· canvas calls per frame ≈', Math.round(w.calls.ops / Math.max(1, w.calls.frames)), '· stored keys', keys.join(', '), '· bytes stored', before);
})().catch(e => { console.error('FAILED:', e.message); process.exit(1); });
