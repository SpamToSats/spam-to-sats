// Runs web/atlas.js under Node with a stand-in for the browser: a canvas
// that records what is painted, a clock, storage and pointer events. It
// checks that the module boots, that every frame's display list is read to
// its last byte, that taps reach the game and that the save comes back.
//
//   node web/test/run.js out/web/hash_atlas.wasm [more chunks...]
//   node web/test/run.js --ios out/ios/web/hash_atlas.wasm
'use strict';
const fs = require('fs');
const path = require('path');
const assert = require('assert').strict;
const ios = process.argv.includes('--ios');
const files = process.argv.slice(2).filter(arg => arg !== '--ios');
if (!files.length) { console.error('usage: node run.js <wasm> [chunk...]'); process.exit(2); }

function makeWorld(store, options = {}) {
  const calls = { text: [], labels: [], alerts: [], ops: 0, frames: 0 };
  // Real canvas transforms matter: a tap in a resized or translated pane must
  // reach the same control the player sees, including on a high-DPI screen.
  let matrix = [1, 0, 0, 1, 0, 0], clipBounds = null, pathRect = null;
  const stack = [];
  const transform = (a, b, c, d, e, f) => {
    const [aa, bb, cc, dd, ee, ff] = matrix;
    matrix = [aa*a + cc*b, bb*a + dd*b, aa*c + cc*d, bb*c + dd*d, aa*e + cc*f + ee, bb*e + dd*f + ff];
  };
  const ctx = new Proxy({
    measureText: t => ({ width: t.length * 6 }), createLinearGradient: () => ({ addColorStop() {} }),
    setTransform: (...m) => { matrix = m; },
    save: () => stack.push({ matrix: matrix.slice(), clipBounds }),
    restore: () => { const state = stack.pop(); if (state) ({ matrix, clipBounds } = state); },
    beginPath: () => { pathRect = null; },
    rect: (x, y, width, height) => {
      const [a, b, c, d, e, f] = matrix;
      pathRect = [a*x + c*y + e, b*x + d*y + f, a*(x + width) + c*(y + height) + e, b*(x + width) + d*(y + height) + f];
    },
    clip: () => {
      if (pathRect) clipBounds = clipBounds ? [Math.max(clipBounds[0], pathRect[0]), Math.max(clipBounds[1], pathRect[1]), Math.min(clipBounds[2], pathRect[2]), Math.min(clipBounds[3], pathRect[3])] : pathRect;
    },
    translate: (x, y) => transform(1, 0, 0, 1, x, y),
    scale: (x, y) => transform(x, 0, 0, y, 0, 0),
    rotate: angle => transform(Math.cos(angle), Math.sin(angle), -Math.sin(angle), Math.cos(angle), 0, 0),
  }, {
    get(t, k) {
      if (k in t) return t[k];
      if (k === 'fillText') return (s, x, y) => {
        const [a, b, c, d, e, f] = matrix;
        const ratio = Math.min(g.devicePixelRatio || 1, 3);
        calls.text.push(s);
        const px = a*x + c*y + e, py = b*x + d*y + f;
        const visible = !clipBounds || (px >= clipBounds[0] && px <= clipBounds[2] && py >= clipBounds[1] && py <= clipBounds[3]);
        calls.labels.push({ s, x: px / ratio, y: py / ratio, visible });
        calls.ops++;
      };
      return () => { calls.ops++; };
    },
    set(t, k, v) { t[k] = v; return true; },
  });
  const handlers = {}, windowHandlers = {}, docHandlers = {};
  const canvas = { getContext: () => ctx, style: {}, width: 0, height: 0, addEventListener: (n, f) => { handlers[n] = f; }, setPointerCapture() {} };
  let raf = null, now = 1_800_000_000_000, ex = null;
  function element(tag) {
    return { tag, style: {}, children: [], textContent: '', value: '', attributes: {},
      setAttribute(k, v) { this.attributes[k] = v; },
      appendChild(e) { const k = this.children.indexOf(e); if (k >= 0) this.children.splice(k, 1); this.children.push(e); },
      removeChild(e) { const k = this.children.indexOf(e); if (k >= 0) this.children.splice(k, 1); },
      focus() {}, select() {}, click() { if (this.onclick) this.onclick(); },
    };
  }
  const body = element('body');
  const g = {
    window: null, document: { body, createElement: element, getElementById: () => canvas, addEventListener: (n, f) => { (docHandlers[n] ||= []).push(f); }, hidden: false, fonts: { add() {} } },
    navigator: { language: 'es-ES' }, performance: { now: () => now },
    requestAnimationFrame: f => { raf = f; }, setInterval: () => 0,
    TextEncoder, TextDecoder, Promise, Uint8Array, DataView, Math, Object, String, Error, console,
    WebAssembly: { instantiate: async (...args) => { const r = await WebAssembly.instantiate(...args); ex = r.instance.exports; return r; } },
    localStorage: {
      getItem: k => (k in store ? store[k] : null),
      setItem: (k, v) => { if (options.failWrite) throw new Error('QuotaExceededError'); store[k] = v; },
      removeItem: k => { if (options.failDelete) throw new Error('SecurityError'); delete store[k]; },
    },
    fetch: options.fetch || (async u => { if (options.loadDelay) await new Promise(r => setTimeout(r, options.loadDelay)); const b = fs.readFileSync(u); return { ok: true, arrayBuffer: async () => b.buffer.slice(b.byteOffset, b.byteOffset + b.byteLength) }; }),
    Date: { now: () => now },
  };
  if (options.AudioContext) g.AudioContext = options.AudioContext;
  if (options.Audio) g.Audio = options.Audio;
  g.window = Object.assign(g, { innerWidth: options.width || 390, innerHeight: options.height || 844, devicePixelRatio: options.dpr || 1, addEventListener: (n, f) => { windowHandlers[n] = f; }, alert: t => calls.alerts.push(t), ATLAS: Object.assign({ wasm: files, lang: options.lang || 'es', textsave: true }, options.atlas || {}) });
  return { g, calls, handlers, docHandlers, options, get ex() { return ex; },
    resize: (width, height, dpr = g.devicePixelRatio) => {
      Object.assign(g, { innerWidth: width, innerHeight: height, devicePixelRatio: dpr });
      windowHandlers.resize();
    },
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
  const matches = p => typeof text === 'string' ? p.s === text : text.test(p.s);
  let label;
  for (let attempt = 0; attempt < 10; attempt++) {
    label = w.calls.labels.find(p => matches(p) && p.visible && p.y > 0 && p.y < w.g.innerHeight);
    if (label) break;
    const hidden = w.calls.labels.find(matches);
    const direction = hidden && hidden.y < w.g.innerHeight / 2 ? -1 : 1;
    w.handlers.wheel({ deltaY: direction * w.g.innerHeight / 3, preventDefault() {} }); screen(w);
  }
  assert(label, 'visible control not found: ' + text);
  w.tap(label.x + 2, label.y - 5); screen(w);
}
function settings(w) {
  screen(w);
  const en = w.g.ATLAS.lang === 'en';
  if (w.calls.text.includes(en ? 'Play' : 'Jugar')) tapLabel(w, en ? 'Play' : 'Jugar');
  tapLabel(w, en ? 'More' : 'Más'); tapLabel(w, en ? 'Settings' : 'Ajustes');
}
(async () => {
  const store = {};
  let w = await boot(store, { loadDelay: 50 });
  assert.equal(w.started, true, 'the actual startup promise completed');
  for (let i = 0; i < 30; i++) w.step(33);
  const first = w.calls.text.slice();
  assert(first.includes('Saltar ›'), 'fresh campaigns start with a skippable film');
  {
    // Keyboard and screen-reader players: every named control is also a real
    // button, so the film can be skipped and the mailroom played without a pointer.
    const k = await boot({}, {});
    for (let i = 0; i < 5; i++) k.step(33);
    const layer = k.g.document.body.children.find(c => c.attributes && c.attributes.role === 'group');
    assert(layer, 'a group of game controls sits beside the canvas');
    const buttons = () => layer.children.map(b => b.textContent);
    const skip = layer.children.find(b => b.textContent === 'Saltar ›');
    assert(skip && skip.tag === 'button', 'the film skip is a focusable button: ' + buttons());
    skip.click(); screen(k);
    assert(k.calls.text.includes('HASH'), 'pressing it opens the mailroom');
    for (const want of ['Hash', 'Minar', 'Más']) assert(buttons().includes(want), want + ' is a button: ' + buttons());
    const hash = layer.children.find(b => b.textContent === 'Hash');
    const before = k.export().emails_total || 0;
    for (let i = 0; i < 400; i++) { hash.click(); if (i % 5 === 0) k.step(33); }
    screen(k);
    assert((k.export().emails_total || 0) > before, 'Hash presses from the keyboard send stamped mail');
    layer.children.find(b => b.textContent === 'Más').click(); screen(k);
    assert(buttons().some(t => t === 'Ajustes' || t === 'Settings'), 'tabs open pages from the keyboard: ' + buttons());
  }
  console.log('ok: keyboard and screen-reader buttons skip the film, mine Hashcash stamps and change tabs');
  tapLabel(w, 'Saltar ›');
  // The shared skip control enters the chapter immediately.
  assert(w.calls.text.includes('HASH'), 'skipping the film opens the mailroom');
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
  // Legacy preferences and resized views use the same campaign and hit targets.
  const responsiveStore = { 'hashatlas:prefs.json': JSON.stringify({ lang: 'en', reduced: true, autofilm: false }) };
  const responsive = await boot(responsiveStore, { lang: 'en' });
  assert.equal((responsive.ex.ha_flags() >>> 4) & 3, 0, 'old preferences default to automatic orientation');
  tapLabel(responsive, 'Play');
  for (const [width, height, dpr] of [[390, 844, 1], [1280, 720, 1], [1024, 768, 2], [844, 390, 3], [768, 1024, 2], [390, 844, 1]]) {
    responsive.resize(width, height, dpr);
    screen(responsive);
    const beforeTap = responsive.export().manual_hashes;
    const hash = responsive.calls.labels.find(p => p.s === 'HASH');
    assert(hash && hash.x > 0 && hash.x < width && hash.y > 0 && hash.y < height, 'hash control visible at ' + width + '×' + height);
    if (width >= 600 && width / height >= 1.2) {
      const monitor = responsive.calls.labels.find(p => p.s.includes('MAILROOM.EXE'));
      assert(hash.x < width / 2 && monitor && monitor.x > width / 2, 'wide view uses both columns at ' + width + '×' + height);
    }
    tapLabel(responsive, 'HASH');
    assert.equal(responsive.export().manual_hashes, beforeTap + 1, 'visible hash control receives exactly one tap after resize');
    assert(!responsive.g.ATLAS.bad, 'resized display list is read completely');
  }
  responsive.resize(1280, 720);
  settings(responsive);
  // A pending menu tap must not be replayed at stale coordinates after rotation.
  const oldOrientation = responsive.calls.labels.find(p => p.s === 'Orientation: Auto');
  assert(oldOrientation, 'orientation is exposed in the shared settings menu');
  responsive.handlers.pointerdown({ clientX: oldOrientation.x, clientY: oldOrientation.y - 5, pointerId: 7, preventDefault() {} });
  responsive.resize(1024, 768);
  responsive.handlers.pointerup({ clientX: oldOrientation.x, clientY: oldOrientation.y - 5, pointerId: 7 });
  assert.equal((responsive.ex.ha_flags() >>> 4) & 3, 0, 'resize cancels a pending menu tap');
  tapLabel(responsive, 'Orientation: Auto');
  assert.equal((responsive.ex.ha_flags() >>> 4) & 3, 1, 'portrait selected');
  const portraitLabel = responsive.calls.labels.find(p => p.s === 'Orientation: Portrait');
  assert(portraitLabel && Math.abs(portraitLabel.x - 512) < 4, 'portrait preference keeps the page centered on a wide screen');
  tapLabel(responsive, 'Orientation: Portrait');
  assert.equal((responsive.ex.ha_flags() >>> 4) & 3, 2, 'landscape selected');
  assert.equal(JSON.parse(responsiveStore['hashatlas:prefs.json']).orientation, 2, 'orientation is durably saved');
  const reloaded = await boot(responsiveStore, { lang: 'en', width: 1024, height: 768 });
  assert.equal((reloaded.ex.ha_flags() >>> 4) & 3, 2, 'orientation survives a reload');
  settings(reloaded);
  tapLabel(reloaded, 'Orientation: Landscape');
  assert.equal((reloaded.ex.ha_flags() >>> 4) & 3, 0, 'orientation cycles back to automatic');
  const invalidOrientation = await boot({ 'hashatlas:prefs.json': JSON.stringify({ lang: 'en', orientation: 255 }) }, { lang: 'en' });
  assert.equal((invalidOrientation.ex.ha_flags() >>> 4) & 3, 0, 'unknown saved orientation falls back to automatic');
  // The mandatory mail puzzle must never hide its correct (third) answer.
  const replay = await boot({ 'hashatlas:prefs.json': JSON.stringify({ lang: 'en', reduced: true, autofilm: false }) }, { lang: 'en' });
  tapLabel(replay, 'Play');
  const freshCampaign = replay.export();
  // Exercise every top-level route and More page through the actual mouse/wheel bridge.
  for (const [width, height] of [[390, 680], [844, 390]]) {
    replay.resize(width, height);
    for (const [tab, marker] of [['Rigs', 'WORKSHOP'], ['Research', 'NOTEBOOK'], ['Network', 'TELEMETRY'], ['Encyclopedia', 'ENCYCLOPEDIA · OPTIONAL'], ['Awards', 'FIELD JOURNAL']]) {
      tapLabel(replay, tab);
      assert(replay.calls.text.includes(marker), 'navigation opens ' + tab);
    }
    for (const page of ['Goals', 'Glossary', 'Library', 'Questions', 'Voices', 'Cinema', 'Timeline', 'Statistics', 'Sources', '51% attack', 'Settings', ...(ios ? [] : ['Donate'])]) {
      tapLabel(replay, 'More');
      assert.equal(replay.calls.text.includes('Donate'), !ios, 'donations follow the platform build');
      tapLabel(replay, page);
      assert(page === 'Donate' ? replay.calls.text.includes('Thank the author') : !replay.calls.text.includes('ARCHIVE'), 'More opens ' + page);
      for (const deltaY of [height, -height]) { replay.handlers.wheel({ deltaY, preventDefault() {} }); screen(replay); }
      assert(!replay.g.ATLAS.bad && replay.calls.labels.every(p => Number.isFinite(p.x) && Number.isFinite(p.y)), 'valid frame after scrolling ' + page);
      if (page === 'Donate') tapLabel(replay, 'Close');
    }
  }
  console.log('ok: all top-level and More pages at portrait and landscape sizes');
  // Exercise the custom BCH slider through the actual pointer bridge, including
  // its translated coordinates in the wide layout and cancellation on touch loss.
  for (const [width, height] of [[390, 680], [844, 390]]) {
    replay.resize(width, height);
    const hw = freshCampaign.hw.slice(); hw[6] = 300;
    assert.equal(replay.import({ ...freshCampaign, era: 18, hw, power: 5, wallet: 1e12,
      ms_done: ['attack51'], next_node_fault: 9e15, next_dev_fault: 9e15, next_outage: 9e15, next_net_fault: 9e15 }), 1);
    // Seed the historical chain through the core ABI, at modern difficulty.
    replay.ex.set_chain(681408, 1e13, 0);
    tapLabel(replay, 'More'); tapLabel(replay, '51% attack'); tapLabel(replay, '+');
    const minus = replay.calls.labels.find(p => p.s === '−' && p.visible);
    const plus = replay.calls.labels.find(p => p.s === '+' && p.visible);
    assert(minus && plus, 'custom hashrate controls visible');
    const x = (minus.x + plus.x) / 2, y = minus.y - 5;
    if (width > 600) assert(x > width / 2, 'slider is in the wide layout right pane');
    const pointer = (type, px, py) => replay.handlers[type]({ clientX: px, clientY: py, pointerId: 17, preventDefault() {} });
    const allocation = () => {
      const label = replay.calls.labels.find(p => p.s.includes('% of your farm ·'));
      assert(label, 'selected farm allocation displayed');
      return { value: parseFloat(label.s), y: label.y };
    };
    pointer('pointerdown', x, y); screen(replay);
    const selected = allocation();
    pointer('pointermove', x, y + 45); screen(replay);
    assert.deepEqual(allocation(), selected, 'vertical drift inside captured slider neither scrolls nor changes allocation');
    pointer('pointermove', x + 40, y + 45); screen(replay);
    const moved = allocation();
    assert(moved.value > selected.value && moved.y === selected.y, 'rightward drag raises allocation without scrolling');
    pointer('pointerup', x + 40, y + 45);
    pointer('pointermove', x + 80, y); screen(replay);
    assert.equal(allocation().value, moved.value, 'pointer release ends slider capture');
    pointer('pointerdown', x, y); pointer('pointermove', x + 20, y - 30); screen(replay);
    const cancelled = allocation().value;
    pointer('pointercancel', x + 20, y - 30);
    pointer('pointermove', x + 80, y); screen(replay);
    assert.equal(allocation().value, cancelled, 'pointer cancellation ends slider capture');
    pointer('pointerdown', 8, height / 2);
    pointer('pointermove', 40, height / 2); pointer('pointermove', 80, height / 2);
    pointer('pointerup', 80, height / 2); screen(replay);
    assert.equal(allocation().value, cancelled, 'unrelated horizontal swipe cannot change hashrate');
  }
  console.log('ok: custom BCH slider drag, vertical drift, release, cancellation and wide-layout coordinates');
  for (const [width, height] of [[390, 680], [844, 390]]) {
    replay.resize(width, height);
    assert.equal(replay.import(freshCampaign), 1);
    // Checkpoint questions are scrollable; their third answer must remain reachable too.
    tapLabel(replay, 'More'); tapLabel(replay, 'Goals');
    for (const [answer, correct] of [
      ['Because it encrypts the email', false],
      ['Because the recipient pays for it', false],
      [/^Because it is costly to make/, true],
    ]) {
      tapLabel(replay, answer);
      assert.equal(replay.export().quiz.length > 0, correct, 'checkpoint answer can be selected after scrolling');
    }
  }
  console.log('ok: all three checkpoint answers remain reachable after scrolling');
  const answers = ['Accept it: the hash is valid', 'Reject every stamp', 'Reject stamps already used'];
  for (const [width, height] of [[390, 680], [844, 390]]) {
    replay.resize(width, height);
    assert.equal(replay.import({ ...freshCampaign, mail_easy: 2, emails_total: 2 }), 1, 'seed completed email goal through the save importer');
    tapLabel(replay, 'Research'); tapLabel(replay, 'Study (free)');
    assert(replay.export().research.includes('stamper'), 'buy the stamper through its real button');
    tapLabel(replay, 'Mine');
    const labels = answers.map(answer => replay.calls.labels.find(p => p.s === answer && p.visible));
    assert(labels.every(Boolean), 'all three mail answers visible at ' + width + '×' + height);
    assert(labels[1].y - labels[0].y > 18 && labels[2].y - labels[1].y > 18, 'mail answers do not overlap');
    for (let choice = 0; choice < answers.length; choice++) {
      tapLabel(replay, answers[choice]);
      assert.equal(replay.export().replay_done, choice === 2, 'mail answer ' + choice + ' reaches its intended handler');
    }
  }
  console.log('ok: all mail/quiz answers, small-height scroll navigation and all top-level/More pages');
  {
    // Background music: survives transient network failure, starts after films via Web Audio,
    // pauses with saved offset when hidden, and resumes an iOS 'interrupted' AudioContext.
    let musicFetches = 0, startedOffsets = [], stoppedCount = 0, resumeCount = 0, activeGain = null;
    let ctxState = 'suspended', ctxTime = 0;
    class FakeAudioContext {
      constructor() { this.destination = {}; }
      get state() { return ctxState; }
      get currentTime() { return ctxTime; }
      resume() { resumeCount++; ctxState = 'running'; return Promise.resolve(); }
      decodeAudioData() { return Promise.resolve({ duration: 160 }); }
      createGain() { activeGain = { gain: { value: 0 }, connect() {} }; return activeGain; }
      createBufferSource() {
        return {
          buffer: null, loop: false, connect() {}, disconnect() {},
          start(when, offset) { startedOffsets.push(offset); },
          stop() { stoppedCount++; },
        };
      }
    }
    const mw = await boot(
      { 'hashatlas:prefs.json': JSON.stringify({ lang: 'en', reduced: true, autofilm: false, music: true }) },
      {
        lang: 'en',
        atlas: { media: 'media/' },
        AudioContext: FakeAudioContext,
        fetch: async u => {
          if (String(u).endsWith('music.m4a')) {
            musicFetches++;
            if (musicFetches === 1) return { ok: false, status: 503, arrayBuffer: async () => new ArrayBuffer(0) };
            return { ok: true, status: 200, arrayBuffer: async () => new ArrayBuffer(16) };
          }
          if (String(u).endsWith('.wav')) return { ok: true, status: 200, arrayBuffer: async () => new ArrayBuffer(8) };
          const b = fs.readFileSync(u);
          return { ok: true, arrayBuffer: async () => b.buffer.slice(b.byteOffset, b.byteOffset + b.byteLength) };
        },
      }
    );
    tapLabel(mw, 'Play');
    await new Promise(r => setTimeout(r, 20));
    assert.equal(musicFetches, 1, 'initial music fetch attempted after user gesture');
    assert.equal(startedOffsets.length, 0, 'failed first fetch waits for retry backoff');
    mw.step(3200);
    await new Promise(r => setTimeout(r, 20));
    mw.step(200);
    assert.equal(musicFetches, 2, 'music retries automatically after transient network failure');
    assert.equal(startedOffsets.length, 1, 'music loop starts after retry succeeds');
    assert(activeGain && activeGain.gain.value > 0, 'music gain fades in');
    ctxTime = 42.5;
    mw.g.document.hidden = true;
    for (const fn of (mw.docHandlers.visibilitychange || [])) fn();
    assert.equal(stoppedCount, 1, 'hiding tab stops buffer source');
    ctxState = 'interrupted'; // iOS Safari/WKWebView post-interruption state
    mw.g.document.hidden = false;
    const resumesBefore = resumeCount;
    for (const fn of (mw.docHandlers.visibilitychange || [])) fn();
    assert(resumeCount > resumesBefore, 'visibility restore resumes interrupted AudioContext');
    mw.step(200);
    assert.equal(startedOffsets.length, 2, 'music restarts on return');
    assert(Math.abs(startedOffsets[1] - 42.5) < 0.01, 'music resumes from saved playback offset');
  }
  console.log('ok: background music retry, Web Audio playback, offset resume and interrupted context recovery');
  console.log('ok: portrait, desktop, tablet, landscape phone, high-DPI input, resize cancellation and saved orientation');
  console.log('ok: frames painted', w.calls.frames, '· canvas calls per frame ≈', Math.round(w.calls.ops / Math.max(1, w.calls.frames)), '· stored keys', keys.join(', '), '· bytes stored', before);
  console.log('ok: async startup, web settings, quota rollback, recovery and rejected-save preservation');
})().catch(e => { console.error('FAILED:', e.message); process.exit(1); });
