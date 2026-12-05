// Runs web/atlas.js under Node with a stand-in for the browser: a canvas
// that records what is painted, a clock, storage and pointer events. It
// checks that the module boots, that every frame's display list is read to
// its last byte, that taps reach the game and that the save comes back.
//
//   node web/test/run.js out/web/hash_atlas.wasm [more chunks...]
'use strict';
const fs = require('fs');
const path = require('path');
const assert = require('assert').strict;
const files = process.argv.slice(2);
if (!files.length) { console.error('usage: node run.js <wasm> [chunk...]'); process.exit(2); }

function makeWorld(store, options = {}) {
  const calls = { text: [], labels: [], alerts: [], ops: 0, frames: 0 };
  const ctx = new Proxy({ measureText: t => ({ width: t.length * 6 }), createLinearGradient: () => ({ addColorStop() {} }) }, {
    get(t, k) {
      if (k in t) return t[k];
      if (k === 'fillText') return (s, x, y) => { calls.text.push(s); calls.labels.push({ s, x, y }); calls.ops++; };
      return () => { calls.ops++; };
    },
    set(t, k, v) { t[k] = v; return true; },
  });
  const handlers = {};
  const canvas = { getContext: () => ctx, style: {}, width: 0, height: 0, addEventListener: (n, f) => { handlers[n] = f; }, setPointerCapture() {} };
  let raf = null, now = 1_800_000_000_000, ex = null;
  function element(tag) {
    return { tag, style: {}, children: [], textContent: '', value: '', attributes: {},
      setAttribute(k, v) { this.attributes[k] = v; },
      appendChild(e) { this.children.push(e); }, removeChild(e) { this.children.splice(this.children.indexOf(e), 1); },
      focus() {}, select() {}, click() { if (this.onclick) this.onclick(); },
    };
  }
  const body = element('body');
  const g = {
    window: null, document: { body, createElement: element, getElementById: () => canvas, addEventListener() {}, hidden: false, fonts: { add() {} } },
    navigator: { language: 'es-ES' }, performance: { now: () => now },
    requestAnimationFrame: f => { raf = f; }, setInterval: () => 0,
    TextEncoder, TextDecoder, Promise, Uint8Array, DataView, Math, Object, String, Error, console,
    WebAssembly: { instantiate: async (...args) => { const r = await WebAssembly.instantiate(...args); ex = r.instance.exports; return r; } },
    localStorage: {
      getItem: k => (k in store ? store[k] : null),
      setItem: (k, v) => { if (options.failWrite) throw new Error('QuotaExceededError'); store[k] = v; },
      removeItem: k => { if (options.failDelete) throw new Error('SecurityError'); delete store[k]; },
    },
    fetch: async u => { if (options.loadDelay) await new Promise(r => setTimeout(r, options.loadDelay)); const b = fs.readFileSync(u); return { ok: true, arrayBuffer: async () => b.buffer.slice(b.byteOffset, b.byteOffset + b.byteLength) }; },
    Date: { now: () => now },
  };
  g.window = Object.assign(g, { innerWidth: 390, innerHeight: 844, devicePixelRatio: 1, addEventListener() {}, alert: t => calls.alerts.push(t), ATLAS: { wasm: files, lang: 'es', textsave: true } });
  return { g, calls, handlers, options, get ex() { return ex; },
    step: (ms) => { now += ms; const f = raf; raf = null; if (f) { calls.frames++; f(); } },
    tap: (x, y) => { handlers.pointerdown({ clientX: x, clientY: y, pointerId: 1, preventDefault() {} }); handlers.pointerup({ clientX: x, clientY: y, pointerId: 1 }); },
    export: () => { const n = ex.ha_export(now); return JSON.parse(new TextDecoder().decode(new Uint8Array(ex.memory.buffer, ex.ha_out(), n))); },
    import: save => { const data = new TextEncoder().encode(JSON.stringify(save)), p = ex.ha_alloc(data.length); new Uint8Array(ex.memory.buffer, p, data.length).set(data); try { return ex.ha_import(p, data.length, now); } finally { ex.ha_free(p, data.length); } },
  };
}
async function boot(store, options) {
  const w = makeWorld(store, options);
  const src = fs.readFileSync(path.join(__dirname, '..', 'atlas.js'), 'utf8');
  new Function(...Object.keys(w.g), src)(...Object.values(w.g));
  let timer;
  try {
    w.started = await Promise.race([w.g.ATLAS.ready, new Promise((_, reject) => { timer = setTimeout(() => reject(new Error('startup timed out')), 10000); })]);
  } finally { clearTimeout(timer); }
  w.step(33);
  return w;
}
function screen(w) { w.calls.text.length = 0; w.calls.labels.length = 0; w.step(250); w.step(250); }
function tapLabel(w, text) {
  screen(w);
  const label = w.calls.labels.find(p => p.s === text);
  assert(label, 'control not found: ' + text);
  w.tap(label.x + 2, label.y - 5); screen(w);
}
function settings(w) {
  screen(w);
  if (w.calls.text.includes('Jugar')) tapLabel(w, 'Jugar');
  tapLabel(w, 'Más'); tapLabel(w, 'Ajustes');
}
(async () => {
  const store = {};
  let w = await boot(store, { loadDelay: 50 });
  assert.equal(w.started, true, 'the actual startup promise completed');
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
  const keys = Object.keys(store);
  if (!keys.some(k => k.endsWith('campaign.json'))) throw new Error('the campaign was not stored: ' + keys);
  // Force a save through the page's own path, then boot a second world from the same storage.
  w.ex.ha_flush(1_800_000_010_000);
  const before = JSON.stringify(store).length;
  w = await boot(store);
  for (let i = 0; i < 10; i++) w.step(33);
  if (!w.calls.text.some(t => t.includes('HASH'))) throw new Error('the second boot did not resume the campaign');
  if (w.g.window.ATLAS.bad) throw new Error('a display list was not read cleanly');
  settings(w);
  for (const label of ['Sonido de la sala (ventiladores)', 'Vibración al tocar', 'Mantener la pantalla encendida', 'Pantalla completa']) {
    assert(!w.calls.text.includes(label), 'unsupported web setting: ' + label);
  }
  assert(!w.calls.text.some(t => t.includes('ajustes de Android')), 'Android notification advice must not appear on the web');

  // A quota failure must reject an import and preserve both the active campaign and its durable copy.
  const previous = w.export();
  const durable = store['hashatlas:campaign.json'];
  w.options.failWrite = true;
  assert.equal(w.import({ ...previous, wallet: 123456789 }), 0, 'failed persistence must reject import');
  assert.equal(w.export().wallet, previous.wallet, 'active campaign rolled back');
  assert.equal(store['hashatlas:campaign.json'], durable, 'durable campaign unchanged');
  const notice = w.g.document.body.children.find(e => e.attributes.role === 'alert');
  assert(notice && notice.textContent.includes('No se pudo guardar'), 'visible storage warning');
  notice.children[0].click();
  let box = w.g.document.body.children.at(-1);
  assert.equal(JSON.parse(box.children[0].value).wallet, previous.wallet, 'export works despite quota failure');
  box.children[1].click();
  // Use the page's import control too: failure must be communicated to the user.
  tapLabel(w, 'Importar partida');
  box = w.g.document.body.children.at(-1);
  box.children[0].value = JSON.stringify({ ...previous, wallet: 123456789 });
  box.children[1].click();
  assert(w.calls.alerts.at(-1).includes('Tu campaña sigue igual'), 'import failure feedback');
  w.options.failWrite = false;
  assert.equal(w.import({ ...previous, wallet: 123456789 }), 1, 'import recovers after storage recovers');
  assert.equal(JSON.parse(store['hashatlas:campaign.json']).wallet, 123456789);
  assert(!w.g.document.body.children.some(e => e.attributes.role === 'alert'), 'warning clears after successful persistence');

  // A rejected campaign must not be deleted or overwritten if making its backup fails.
  for (const failure of ['failWrite', 'failDelete']) {
    const rejected = JSON.stringify({ ...previous, data_rev: -1 });
    const badStore = { 'hashatlas:campaign.json': rejected };
    const bad = await boot(badStore, { [failure]: true });
    assert.equal(bad.started, false, 'backup failure must stop destructive startup');
    assert.equal(badStore['hashatlas:campaign.json'], rejected, 'rejected campaign preserved');
    const alert = bad.g.document.body.children.find(e => e.attributes.role === 'alert');
    assert(alert, 'backup failure warning');
    alert.children[0].click();
    assert.equal(bad.g.document.body.children.at(-1).children[0].value, rejected, 'original campaign can be exported before boot');
  }
  console.log('ok: frames painted', w.calls.frames, '· canvas calls per frame ≈', Math.round(w.calls.ops / Math.max(1, w.calls.frames)), '· stored keys', keys.join(', '), '· bytes stored', before);
  console.log('ok: async startup, web settings, quota rollback, recovery and rejected-save preservation');
})().catch(e => { console.error('FAILED:', e.message); process.exit(1); });
