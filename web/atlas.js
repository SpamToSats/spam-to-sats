// Spam to Sats in a browser: the page side.
//
// The game itself is one WebAssembly module (built from src/, see web.rs).
// It hands back a display list for every frame; this file paints it on a
// canvas, passes touches in, plays sounds and keeps the save.
//
// Options (window.ATLAS, all optional):
//   wasm:   list of URLs whose bytes, joined, are the module
//   fonts:  folder with the five .ttf files (omit to use the device's fonts)
//   media:  folder with the .wav effects (omit for silence)
//   vo:     folder with the narration .ogg files (omit: films use subtitles)
(function () {
  'use strict';
  var cfg = window.ATLAS = window.ATLAS || {};
  var canvas = document.getElementById('atlas');
  var ctx = canvas.getContext('2d');
  var W = 390, logicalH = 800, scale = 1, offX = 0, offY = 0, dpr = 1;
  var ex = null, mem = null, ready = false, error = '';
  var enc = new TextEncoder(), dec = new TextDecoder();
  var FONTS = cfg.fonts
    ? ['AtlasBody', 'AtlasHead', 'AtlasMono', 'AtlasMonoBold', 'AtlasDisplay']
    : ['system-ui, sans-serif', 'system-ui, sans-serif', 'ui-monospace, Menlo, Consolas, monospace', 'ui-monospace, Menlo, Consolas, monospace', 'ui-monospace, Menlo, Consolas, monospace'];
  var WEIGHT = cfg.fonts ? ['400', '400', '400', '400', '400'] : ['400', '600', '400', '700', '700'];

  // ---- Storage. A failed write must reach the game so imports can roll back.
  var persistent = true, storageFailures = {}, storageNotice = null;
  try { localStorage.getItem('hashatlas:probe'); } catch (e) { persistent = false; }
  function sget(k) { try { return localStorage.getItem('hashatlas:' + k); } catch (e) { return null; } }
  function storageWarning() {
    if (storageNotice) return;
    var es = (cfg.lang || navigator.language || 'en').indexOf('es') === 0;
    var box = document.createElement('div'), button = document.createElement('button');
    box.setAttribute('role', 'alert');
    box.style.cssText = 'position:fixed;left:8px;right:8px;top:8px;z-index:10;background:#4b201b;color:#fff;padding:10px;font:14px sans-serif;border:1px solid #ffb547';
    box.textContent = es ? 'No se pudo guardar. Exporta tu partida antes de cerrar. ' : 'Could not save. Export your campaign before closing. ';
    button.textContent = es ? 'Exportar partida' : 'Export save';
    button.onclick = function () {
      if (ready) act('export:campaign');
      else textBox(sget('campaign.json') || '', null);
    };
    box.appendChild(button); document.body.appendChild(box); storageNotice = box;
  }
  function sset(k, v) {
    try {
      if (v === null) localStorage.removeItem('hashatlas:' + k); else localStorage.setItem('hashatlas:' + k, v);
      delete storageFailures[k];
      if (!Object.keys(storageFailures).length) {
        persistent = true;
        if (storageNotice) { document.body.removeChild(storageNotice); storageNotice = null; }
      }
      return 1;
    } catch (e) {
      storageFailures[k] = true; persistent = false; storageWarning(); return 0;
    }
  }

  // ---- Talking to the module.
  function bytes(ptr, len) { return new Uint8Array(mem.buffer, ptr, len); }
  function put(s) {
    var b = typeof s === 'string' ? enc.encode(s) : s;
    var p = ex.ha_alloc(b.length);
    bytes(p, b.length).set(b);
    return [p, b.length];
  }
  function outText(len) { return len ? dec.decode(bytes(ex.ha_out(), len)) : ''; }
  var imports = {
    env: {
      ha_store: function (np, nl, dp, dl) {
        var name = dec.decode(bytes(np, nl));
        return sset(name, dp ? dec.decode(bytes(dp, dl)) : null);
      }
    }
  };

  // ---- Painting the display list (the same twelve operations as the
  // Android and desktop painters: android/java/.../DrawList.java).
  function rgba(c) {
    return 'rgba(' + ((c >>> 16) & 255) + ',' + ((c >>> 8) & 255) + ',' + (c & 255) + ',' + ((c >>> 24) & 255) / 255 + ')';
  }
  function rrect(x, y, w, h, r) {
    r = Math.max(0, Math.min(r, w / 2, h / 2));
    ctx.beginPath();
    ctx.moveTo(x + r, y);
    ctx.arcTo(x + w, y, x + w, y + h, r);
    ctx.arcTo(x + w, y + h, x, y + h, r);
    ctx.arcTo(x, y + h, x, y, r);
    ctx.arcTo(x, y, x + w, y, r);
    ctx.closePath();
  }
  var ALIGN = { 3: 0, 4: 0, 6: 0, 8: 0, 9: 0, 5: 1, 7: 1, 11: 1 };
  var FONT = { 0: 0, 6: 0, 1: 1, 3: 1, 5: 1, 2: 2, 4: 2, 7: 2, 8: 3 };
  function play(ptr, len) {
    var d = new DataView(mem.buffer, ptr, len), u = bytes(ptr, len), o = 0, depth = 0;
    function f() { var v = d.getFloat32(o, true); o += 4; return v; }
    function i() { var v = d.getUint32(o, true); o += 4; return v; }
    while (o < len) {
      var op = u[o++], x, y, w, h, r, s;
      if (op === 1) { x = f(); y = f(); w = f(); h = f(); r = f(); ctx.fillStyle = rgba(i()); rrect(x, y, w, h, r); ctx.fill(); }
      else if (op === 2) { x = f(); y = f(); w = f(); h = f(); r = f(); ctx.lineWidth = f(); ctx.strokeStyle = rgba(i()); rrect(x, y, w, h, r); ctx.stroke(); }
      else if (op === 3) { x = f(); y = f(); w = f(); h = f(); ctx.lineWidth = f(); ctx.strokeStyle = rgba(i()); ctx.beginPath(); ctx.moveTo(x, y); ctx.lineTo(w, h); ctx.stroke(); }
      else if (op === 4) { x = f(); y = f(); r = f(); ctx.lineWidth = f(); ctx.strokeStyle = rgba(i()); ctx.beginPath(); ctx.arc(x, y, Math.max(0, r), 0, 6.2832); ctx.stroke(); }
      else if (op === 5) { x = f(); y = f(); r = f(); ctx.fillStyle = rgba(i()); ctx.beginPath(); ctx.arc(x, y, Math.max(0, r), 0, 6.2832); ctx.fill(); }
      else if (op === 6) {
        x = f(); y = f(); r = f(); var a0 = f() * Math.PI / 180, sw = f() * Math.PI / 180;
        ctx.lineWidth = f(); ctx.strokeStyle = rgba(i());
        ctx.beginPath(); ctx.arc(x, y, Math.max(0, r), a0, a0 + sw, sw < 0); ctx.stroke();
      }
      else if (op === 7) {
        x = f(); y = f(); w = f(); h = f();
        var g = ctx.createLinearGradient(0, y, 0, y + h);
        g.addColorStop(0, rgba(i())); g.addColorStop(1, rgba(i()));
        ctx.fillStyle = g; ctx.fillRect(x, y, w, h);
      }
      else if (op === 8) {
        x = f(); y = f(); s = f(); var maxw = f(), style = u[o++], col = i(), n = d.getUint16(o, true); o += 2;
        var t = dec.decode(u.subarray(o, o + n)); o += n;
        var fi = FONT[style] === undefined ? 4 : FONT[style], al = ALIGN[style];
        ctx.fillStyle = rgba(col);
        ctx.textAlign = al === 0 ? 'center' : al === 1 ? 'right' : 'left';
        ctx.font = WEIGHT[fi] + ' ' + s + 'px ' + FONTS[fi];
        if (maxw > 4) {
          var tw = ctx.measureText(t).width;
          if (tw > maxw) ctx.font = WEIGHT[fi] + ' ' + (s * maxw / tw) + 'px ' + FONTS[fi];
        }
        ctx.fillText(t, x, y);
      }
      else if (op === 9) { x = f(); y = f(); r = f(); s = f(); ctx.save(); ctx.translate(x, y); if (r) ctx.rotate(r * Math.PI / 180); if (s !== 1) ctx.scale(s, s); depth++; }
      else if (op === 10) { if (depth > 0) { ctx.restore(); depth--; } }
      else if (op === 11) {
        var pts = u[o++]; ctx.beginPath();
        for (var k = 0; k < pts; k++) { x = f(); y = f(); if (k) ctx.lineTo(x, y); else ctx.moveTo(x, y); }
        ctx.closePath(); ctx.fillStyle = rgba(i()); ctx.fill();
      }
      else if (op === 12) { x = f(); y = f(); w = f(); h = f(); ctx.save(); ctx.beginPath(); ctx.rect(x, y, w, h); ctx.clip(); depth++; }
      else { cfg.bad = (cfg.bad || 0) + 1; break; }
    }
    if (o !== len) cfg.bad = (cfg.bad || 0) + 1;
    while (depth-- > 0) ctx.restore();
  }

  // One shared Rust layout: a phone column or two columns on a wide viewport.
  var orientation = 0;
  function syncOrientation(userAction) {
    orientation = (ex.ha_flags() >> 4) & 3;
    if (orientation > 2) orientation = 0;
    layout();
    var native = window.webkit && window.webkit.messageHandlers && window.webkit.messageHandlers.orientation;
    if (native) { native.postMessage(orientation); return; }
    var screenOrientation = window.screen && window.screen.orientation;
    if (!screenOrientation) return;
    if (!orientation) { if (screenOrientation.unlock) screenOrientation.unlock(); return; }
    if (!userAction || !screenOrientation.lock) return;
    // Browsers may require fullscreen and can still refuse locking (notably Safari).
    var lock = function () { return screenOrientation.lock(orientation === 2 ? 'landscape' : 'portrait'); };
    try {
      var full = !document.fullscreenElement && canvas.requestFullscreen ? canvas.requestFullscreen() : Promise.resolve();
      Promise.resolve(full).then(lock).catch(function () {});
    } catch (e) {}
  }
  function layout() {
    if (ready && down && (down.range || sliding)) ev(ex.ha_scrub(0, 1, Date.now()));
    dpr = Math.min(window.devicePixelRatio || 1, 3);
    var w = window.innerWidth, h = window.innerHeight;
    canvas.style.width = w + 'px'; canvas.style.height = h + 'px';
    canvas.width = Math.round(w * dpr); canvas.height = Math.round(h * dpr);
    var wide = orientation !== 1 && w >= 600 && w / h >= 1.2;
    W = wide ? 800 : 390;
    scale = Math.max(0.1, Math.min(w / W, h / (wide ? 430 : 680)));
    logicalH = Math.min(h / scale, 980);
    offX = (w - W * scale) / 2;
    offY = Math.max(0, (h - logicalH * scale) / 2);
    down = null; dragging = false; sliding = false; flingV = 0;
  }
  window.addEventListener('resize', layout);

  // ---- Sound. Effects are small .wav files; the narration, one .ogg per film.
  var actx = null, buffers = {}, voice = null, voiceDone = false, userPaused = false, voiceRate = 1.0;
  // A browser may refuse to start sound before the first touch (the opening
  // film starts on its own, so on a first visit it always is refused on an
  // iPhone). The track is then kept, the film runs on its own clock, and
  // the first touch starts the voice at the point the film has reached.
  var blocked = null;
  var VOL = { tap: 0.22, reward: 0.5, buy: 0.35, click: 0.25, deny: 0.22, era: 0.45 };
  var JITTER = { tap: 0.05, click: 0.04, buy: 0.03, reward: 0.02 };
  function resumeAudioContext() {
    if (actx && actx.state !== 'running' && actx.state !== 'closed') {
      var r = actx.resume();
      if (r && r.catch) r.catch(function () {});
    }
  }
  function audio() {
    if (!actx && cfg.media && (window.AudioContext || window.webkitAudioContext)) {
      try {
        actx = new (window.AudioContext || window.webkitAudioContext)();
        Object.keys(VOL).forEach(function (n) {
          fetch(cfg.media + n + '.wav').then(function (r) { return r.arrayBuffer(); })
            .then(function (b) { return actx.decodeAudioData(b); })
            .then(function (b) { buffers[n] = b; }).catch(function () {});
        });
      } catch (x) { actx = null; }
    }
    resumeAudioContext();
    touched = true;
    unblockVoice();
    unblockMusic();
  }
  function playVoice(v, from) {
    var p = v.play();
    if (p && p.then) p.then(function () { if (blocked && blocked.v === v) blocked = null; }, function (e) {
      if (voice !== v) return;
      if (e && e.name === 'NotAllowedError') blocked = { v: v, at: Date.now(), from: from === null ? v.currentTime : from };
      // Paused before it began (a tap that pauses the film): it stays, and
      // the next resume starts it.
      else if (e && e.name === 'AbortError') { if (blocked && blocked.v === v) blocked = null; }
      else voice = null;
    });
  }
  function unblockVoice() {
    var b = blocked;
    if (!b || voice !== b.v) { blocked = null; return; }
    if (userPaused || voiceDone || b.trying) return;
    b.trying = true;
    var t = b.from + (Date.now() - b.at) / 1000 * voiceRate;
    try { b.v.currentTime = t; } catch (x) {}
    playVoice(b.v, t);
  }
  ['pointerdown', 'pointerup', 'touchend', 'click', 'keydown'].forEach(function (t) {
    document.addEventListener(t, function () {
      if (!touched || blocked || musicBlocked || (actx && actx.state !== 'running')) audio();
    }, true);
  });
  // ---- Background music: one looping track, as loud as the game says.
  // Decoded into Web Audio where available so iOS/Safari can start it after
  // long films without a fresh gesture, loop without gaps and control volume.
  var music = null, musicGain = null, musicBuf = null, musicSrc = null, musicLoading = false;
  var musicOffset = 0, musicStartedAt = 0, musicErrors = 0, musicRetryAt = 0, musicDead = false, musicBlocked = false;
  var musicVol = 0, musicAt = 0, touched = false;
  function musicUrl() {
    var rel = cfg.media + 'music.m4a';
    return cfg.assets && cfg.assets[rel] ? cfg.assets[rel] : rel;
  }
  function stopMusicSrc() {
    if (!musicSrc) return;
    if (musicBuf && musicBuf.duration > 0 && actx) {
      musicOffset = (musicOffset + Math.max(0, actx.currentTime - musicStartedAt)) % musicBuf.duration;
    }
    try { musicSrc.stop(); } catch (x) {}
    try { musicSrc.disconnect(); } catch (x) {}
    musicSrc = null;
  }
  function pauseMusic() {
    musicVol = 0;
    stopMusicSrc();
    if (music && !music.paused) music.pause();
  }
  function unblockMusic() {
    if (!musicBlocked || !music || document.hidden) return;
    if (!(cfg.media && ex && ex.ha_music && ex.ha_music() > 0)) return;
    var p = music.play();
    if (p && p.then) p.then(function () { musicBlocked = false; }, function () {});
    else musicBlocked = false;
  }
  function initMusicElement() {
    if (music || musicDead) return;
    var url = musicUrl(), el = new Audio(url);
    el.loop = true; el.preload = 'auto';
    el.onplaying = function () { if (music === el) { musicErrors = 0; musicBlocked = false; } };
    el.onerror = function () {
      if (music !== el) return;
      music = null; musicGain = null; musicBlocked = false;
      if (++musicErrors >= 5) musicDead = true;
      else musicRetryAt = Date.now() + 3000;
    };
    musicGain = null;
    if (actx && actx.createMediaElementSource && url.indexOf('data:') !== 0 && (!window.location || /^https?:$/.test(window.location.protocol))) {
      try {
        musicGain = actx.createGain(); musicGain.gain.value = 0;
        actx.createMediaElementSource(el).connect(musicGain); musicGain.connect(actx.destination);
      } catch (x) { musicGain = null; }
    }
    if (!musicGain) el.volume = 0;
    music = el;
  }
  function musicTick() {
    var now = Date.now();
    if (now - musicAt < 100) return;
    musicAt = now;
    var want = cfg.media && ex.ha_music && touched && !document.hidden ? ex.ha_music() / 100 : 0;
    if (want > 0) resumeAudioContext();
    if (!musicBuf && !music) {
      if (want <= 0 || musicLoading || musicDead || now < musicRetryAt) return;
      if (actx && typeof fetch === 'function') {
        musicLoading = true;
        fetch(musicUrl()).then(function (r) {
          if (!r.ok) throw new Error('http ' + r.status);
          return r.arrayBuffer();
        }).then(function (ab) {
          return actx.decodeAudioData(ab).then(function (buf) {
            musicLoading = false; musicErrors = 0; musicBuf = buf;
          }, function () {
            musicLoading = false; musicErrors = 0; initMusicElement();
          });
        }).catch(function () {
          musicLoading = false;
          if (++musicErrors >= 5) { musicErrors = 0; initMusicElement(); }
          else musicRetryAt = Date.now() + 3000;
        });
        return;
      }
      initMusicElement();
    }
    if (musicDead) return;
    musicVol += Math.max(-0.02, Math.min(0.01, want - musicVol));
    if (musicVol <= 0) { pauseMusic(); return; }
    if (musicBuf && actx) {
      if (!musicGain) { musicGain = actx.createGain(); musicGain.connect(actx.destination); }
      musicGain.gain.value = musicVol;
      if (!musicSrc && actx.state === 'running' && musicBuf.duration > 0) {
        var s = actx.createBufferSource();
        s.buffer = musicBuf; s.loop = true;
        s.connect(musicGain);
        musicOffset = musicOffset % musicBuf.duration;
        musicStartedAt = actx.currentTime;
        s.start(0, musicOffset);
        musicSrc = s;
      }
      return;
    }
    if (!music) return;
    if (musicGain) musicGain.gain.value = musicVol; else music.volume = musicVol;
    if (music.paused && !musicBlocked) {
      var p = music.play();
      if (p && p.then) p.then(function () { musicErrors = 0; }, function (e) {
        if (e && e.name === 'NotAllowedError') musicBlocked = true;
      });
    }
  }
  function sfx(n) {
    if (!actx || !buffers[n] || !(ex.ha_flags() & 1)) return;
    var s = actx.createBufferSource(), g = actx.createGain();
    s.buffer = buffers[n];
    var j = JITTER[n] || 0;
    if (j && s.playbackRate) s.playbackRate.value = 1 + (Math.random() * 2 - 1) * j;
    g.gain.value = VOL[n]; s.connect(g); g.connect(actx.destination); s.start();
  }
  function voiceUrl(spec) {
    var rel = cfg.vo + spec + '.ogg';
    return cfg.assets && cfg.assets[rel] ? cfg.assets[rel] : rel;
  }
  function stopVoice() { if (voice) { voice.pause(); voice = null; } blocked = null; }
  function startVoiceTrack(spec, triedFallback) {
    var v = new Audio(voiceUrl(spec));
    v.playbackRate = voiceRate;
    voice = v; voiceDone = false; userPaused = false;
    v.onended = function () { if (voice === v) voiceDone = true; };
    v.onerror = function () {
      if (voice !== v) return;
      if (!triedFallback && spec.indexOf('/') > 0) {
        var id = spec.slice(spec.indexOf('/') + 1);
        startVoiceTrack(spec.indexOf('en/') === 0 ? id : 'en/' + id, true);
      } else {
        voice = null;
      }
    };
    blocked = null;
    playVoice(v, 0);
  }
  function voiceCmd(c) {
    if (c.indexOf('rate:') === 0) {
      var r = (+c.slice(5)) / 100;
      if (r >= 0.75 && r <= 2.0) { voiceRate = r; if (voice) voice.playbackRate = voiceRate; }
      return;
    }
    if (c.indexOf('play:') === 0) {
      stopVoice();
      if (!cfg.vo || !(ex.ha_flags() & 1)) return;
      var voCode = (ex.ha_flags() >> 6) & 3;
      voiceRate = voCode === 1 ? 1.25 : voCode === 2 ? 1.5 : 1.0;
      var spec = c.slice(5), at = spec.indexOf('@');
      if (at > 0) {
        var r2 = (+spec.slice(at + 1)) / 100;
        if (r2 >= 0.75 && r2 <= 2.0) voiceRate = r2;
        spec = spec.slice(0, at);
      }
      if (spec.indexOf('/') < 0) {
        var lang = ex.ha_lang ? outText(ex.ha_lang()) : 'en';
        spec = (lang === 'es' ? 'es/' : 'en/') + spec;
      }
      startVoiceTrack(spec, false);
    } else if (c.indexOf('seek:') === 0) {
      var p = c.split(':');
      if (voice && p.length === 3) {
        voice.currentTime = (+p[2]) / 1000; voiceDone = false; userPaused = p[1] !== '1';
        if (blocked && blocked.v === voice) blocked = null;
        if (!userPaused) playVoice(voice, null);
      }
    } else if (c === 'pause') { userPaused = true; if (voice) voice.pause(); }
    else if (c === 'resume') { userPaused = false; if (voice && !voiceDone) { voice.playbackRate = voiceRate; playVoice(voice, null); } }
    else if (c === 'stop') stopVoice();
  }
  function voicePos() {
    if (!voice || blocked) return -1;
    if (voiceDone) return 1e9;
    return Math.round(voice.currentTime * 1000);
  }

  // ---- What the game asks the page to do.
  function importSave(t) {
    var q = put(t), ok;
    try { ok = ex.ha_import(q[0], q[1], Date.now()); }
    finally { ex.ha_free(q[0], q[1]); }
    if (!ok) window.alert((cfg.lang || navigator.language || 'en').indexOf('es') === 0
      ? 'No se importó: partida no compatible o no se pudo guardar. Tu campaña sigue igual.'
      : 'Not imported: incompatible save or it could not be saved. Your campaign is unchanged.');
  }
  function act(e) {
    if (!e || e === 'ok') return;
    if (e === 'settings') { syncOrientation(true); return; }
    if (e.indexOf('sound:') === 0) { if (!(ex.ha_flags() & 1)) stopVoice(); return; }
    if (VOL[e]) return sfx(e);
    if (e.indexOf('vo:') === 0) return voiceCmd(e.slice(3));
    if (e.indexOf('copy:') === 0) {
      var t = e.slice(5);
      try { navigator.clipboard.writeText(t).catch(function () { textBox(t, null); }); } catch (x) { textBox(t, null); }
      return;
    }
    if (e.indexOf('url:') === 0) { try { window.open(e.slice(4), '_blank', 'noopener'); } catch (x) {} return; }
    if (e.indexOf('export:') === 0) {
      var json = outText(ex.ha_export(Date.now()));
      if (!persistent || cfg.textsave) return textBox(json, null);
      try {
        var a = document.createElement('a');
        a.href = URL.createObjectURL(new Blob([json], { type: 'application/json' }));
        a.download = 'spam-to-sats-campaign.json'; a.click();
      } catch (x) {}
      return;
    }
    if (e.indexOf('import:') === 0) {
      if (!persistent || cfg.textsave) return textBox('', importSave);
      var inp = document.createElement('input');
      inp.type = 'file';
      inp.onchange = function () {
        if (!inp.files[0]) return;
        inp.files[0].text().then(importSave);
      };
      inp.click();
    }
  }
  // Where the page cannot keep or download anything (an inscription inside
  // an explorer's frame), the save travels as text: copy it out, paste it in.
  function textBox(text, onDone) {
    var box = document.createElement('div'), ta = document.createElement('textarea'), ok = document.createElement('button');
    box.style.cssText = 'position:fixed;left:0;top:0;right:0;bottom:0;z-index:20;background:#05070bee;display:flex;flex-direction:column;padding:12px;gap:8px';
    ta.style.cssText = 'flex:1;background:#0d1522;color:#cfe;border:1px solid #2b3b56;font:11px monospace';
    ta.value = text;
    ok.textContent = onDone ? 'OK' : '×';
    ok.style.cssText = 'height:44px;background:#ffb547;border:0;font:bold 15px sans-serif';
    ok.onclick = function () { document.body.removeChild(box); if (onDone && ta.value.trim()) onDone(ta.value); };
    box.appendChild(ta); box.appendChild(ok); document.body.appendChild(box);
    ta.focus(); ta.select();
  }
  function ev(len) { lastPaint = -Infinity; act(outText(len)); }

  // ---- Touch and mouse, as on the phone: a tap, a vertical drag that
  // scrolls (and keeps gliding), a sideways slide for films and chains.
  var down = null, dragging = false, sliding = false, lastX = 0, lastY = 0, flingV = 0, flingAt = 0, vY = 0, vT = 0;
  function pt(e) { return [(e.clientX - offX) / scale, (e.clientY - offY) / scale]; }
  canvas.addEventListener('pointerdown', function (e) {
    if (!ready || down && down.range) return;
    audio();
    var p = pt(e), now = Date.now();
    flingV = 0; dragging = false; sliding = false; lastX = p[0]; lastY = p[1]; vY = 0; vT = now;
    var range = ex.ha_begin_slide(p[0], p[1]), imm = !range && ex.ha_immediate();
    if (imm) ev(ex.ha_down(p[0], p[1], now));
    down = { x: p[0], y: p[1], imm: imm, range: range, id: e.pointerId };
    try { canvas.setPointerCapture(e.pointerId); } catch (x) {}
    e.preventDefault();
  });
  canvas.addEventListener('pointermove', function (e) {
    if (!down || e.pointerId !== down.id) return;
    var p = pt(e), now = Date.now(), dx = p[0] - down.x, dy = p[1] - down.y;
    if (down.range) { ev(ex.ha_scrub(p[0] - lastX, 0, now)); lastX = p[0]; return; }
    if (!dragging && !sliding && Math.abs(dx) > 14 && Math.abs(dx) > 1.5 * Math.abs(dy)) { sliding = true; lastX = p[0]; }
    if (sliding) { ev(ex.ha_scrub(p[0] - lastX, 0, now)); lastX = p[0]; return; }
    if (down.imm) return;
    if (!dragging && Math.abs(dy) > 10) { dragging = true; lastY = p[1]; vT = now; }
    if (dragging) {
      var step = p[1] - lastY, dt = Math.max(1, now - vT);
      ex.ha_drag(step);
      vY = 0.6 * vY + 0.4 * (step / dt); vT = now; lastY = p[1];
    }
  });
  function up(e) {
    if (!down || e.pointerId !== down.id) return;
    var now = Date.now();
    if (down.range || sliding) ev(ex.ha_scrub(0, 1, now));
    else if (!down.imm && !dragging) ev(ex.ha_down(down.x, down.y, now));
    else if (dragging && now - vT < 80 && Math.abs(vY) > 0.25) { flingV = Math.max(-6, Math.min(6, vY)); flingAt = performance.now(); }
    down = null; dragging = false; sliding = false;
  }
  canvas.addEventListener('pointerup', up);
  canvas.addEventListener('pointercancel', function (e) {
    if (!down || e.pointerId !== down.id) return;
    if (down.range || sliding) ev(ex.ha_scrub(0, 1, Date.now()));
    down = null; dragging = false; sliding = false;
  });
  canvas.addEventListener('wheel', function (e) { if (ready) { if (!down || !down.range) ex.ha_drag(-e.deltaY / scale); e.preventDefault(); } }, { passive: false });
  window.addEventListener('keydown', function (e) {
    if (ready && (e.key === 'Escape' || e.key === 'Backspace')) ev(ex.ha_back(Date.now()));
  });
  document.addEventListener('visibilitychange', function () {
    if (!ready) return;
    if (document.hidden) { ex.ha_flush(Date.now()); if (voice) voice.pause(); pauseMusic(); }
    else {
      ex.ha_resume(Date.now());
      if (touched) resumeAudioContext();
      if (voice && !userPaused && !voiceDone && !blocked) playVoice(voice, null);
    }
  });
  window.addEventListener('pagehide', function () { if (ready) ex.ha_flush(Date.now()); });

  // ---- Keyboard and screen readers. The canvas is one picture, so every
  // named control on it also gets a real <button> in the same place: Tab
  // reaches it, Enter or Space presses it and a screen reader says its name.
  // The buttons are see-through and let the pointer pass to the canvas, so
  // touch and mouse play exactly as before.
  var a11yLayer = document.createElement('div'), a11yRows = null, a11yAt = '', a11yButtons = {}, a11yOrder = [], a11yLost = false;
  a11yLayer.setAttribute('role', 'group');
  a11yLayer.setAttribute('aria-label', (cfg.lang || navigator.language || 'en').indexOf('es') === 0 ? 'Controles del juego' : 'Game controls');
  a11yLayer.style.cssText = 'position:fixed;left:0;top:0;width:0;height:0;overflow:visible;pointer-events:none;z-index:5';
  document.body.appendChild(a11yLayer);
  var a11yStyle = document.createElement('style');
  a11yStyle.textContent = '.ha-a11y{position:fixed;margin:0;padding:0;border:0;border-radius:8px;background:transparent;color:transparent;font:1px/1 sans-serif;overflow:hidden;pointer-events:none;outline:none}'
    + '.ha-a11y:focus-visible{outline:3px solid #ffb547;outline-offset:2px;box-shadow:0 0 0 6px #05070bcc}';
  document.body.appendChild(a11yStyle);
  function a11yPress(b) {
    if (!ready || !b.row) return;
    audio();
    // The same path as a finger on the control.
    ev(ex.ha_down(b.row[4], b.row[5], Date.now()));
  }
  function a11yFocus(b) { try { b.focus({ preventScroll: true }); } catch (x) { b.focus(); } }
  function syncA11y() {
    var rows = outText(ex.ha_a11y()), at = [offX, offY, scale].join(',');
    if (rows === a11yRows && at === a11yAt) return;
    a11yRows = rows; a11yAt = at;
    var active = document.activeElement, hadFocus = a11yOrder.indexOf(active) >= 0, seen = {}, order = [], next = {};
    rows.split('\n').forEach(function (line) {
      var p = line.split('\t');
      if (p.length < 7) return;
      var label = p.slice(6).join(' '), n = seen[label] = (seen[label] || 0) + 1, key = label + '\u0000' + n;
      var b = a11yButtons[key];
      if (!b) {
        b = document.createElement('button');
        b.type = 'button'; b.className = 'ha-a11y'; b.textContent = label;
        b.onclick = function () { a11yPress(b); };
      }
      b.row = p.slice(0, 6).map(Number);
      b.style.left = (offX + b.row[0] * scale) + 'px'; b.style.top = (offY + b.row[1] * scale) + 'px';
      b.style.width = (b.row[2] * scale) + 'px'; b.style.height = (b.row[3] * scale) + 'px';
      next[key] = b; order.push(b);
    });
    Object.keys(a11yButtons).forEach(function (k) { if (!next[k]) a11yLayer.removeChild(a11yButtons[k]); });
    // Tab follows the game's reading order. Only reorder when it changed:
    // moving the focused button would drop the focus.
    var same = order.length === a11yOrder.length && order.every(function (b, k) { return a11yOrder[k] === b; });
    if (!same) order.forEach(function (b) { a11yLayer.appendChild(b); });
    a11yButtons = next; a11yOrder = order;
    // A press that changes the screen takes its button away: keep the
    // keyboard in the game by moving to the first control of the new one.
    if (hadFocus || a11yLost) {
      var focusGone = !document.activeElement || document.activeElement === document.body;
      if (!order.length) a11yLost = hadFocus || a11yLost;
      else {
        if (order.indexOf(active) >= 0) { if (document.activeElement !== active) a11yFocus(active); }
        else if (hadFocus || focusGone) a11yFocus(order[0]);
        a11yLost = false;
      }
    }
  }

  // ---- The frame loop.
  var lastPaint = -Infinity;
  function frame() {
    requestAnimationFrame(frame);
    var paintAt = performance.now();
    if (ready && paintAt - lastPaint < ex.ha_ui_interval()) return;
    lastPaint = paintAt;
    ctx.setTransform(1, 0, 0, 1, 0, 0);
    ctx.fillStyle = '#05070b';
    ctx.fillRect(0, 0, canvas.width, canvas.height);
    ctx.setTransform(dpr * scale, 0, 0, dpr * scale, dpr * offX, dpr * offY);
    ctx.save();
    ctx.beginPath(); ctx.rect(0, 0, W, logicalH); ctx.clip();
    if (ready) {
      if (flingV) {
        var t = performance.now(), dt = Math.min(48, t - flingAt);
        flingAt = t; ex.ha_drag(flingV * dt);
        flingV *= Math.exp(-dt / 340);
        if (Math.abs(flingV) < 0.03) flingV = 0;
      }
      var n = ex.ha_frame_viewport(W, logicalH, Date.now(), voicePos());
      play(ex.ha_out(), n);
      musicTick();
      if (ex.ha_a11y) syncA11y();
    } else {
      ctx.fillStyle = '#ffb547'; ctx.textAlign = 'center';
      ctx.font = WEIGHT[4] + ' 44px ' + FONTS[4];
      ctx.fillText('SPAM TO SATS', W / 2, logicalH * 0.42);
      ctx.fillStyle = '#9caac1'; ctx.font = '13px ' + FONTS[2];
      ctx.fillText(error || '....'.slice(0, (Date.now() / 300 | 0) % 4 + 1), W / 2, logicalH * 0.42 + 34);
    }
    ctx.restore();
  }

  // ---- Start: fonts (if any), the module (in one or several pieces), the save.
  function loadFonts() {
    if (!cfg.fonts || !window.FontFace) return Promise.resolve();
    var files = ['body', 'head', 'mono', 'monobold', 'display'];
    return Promise.all(files.map(function (f, k) {
      return new FontFace(FONTS[k], 'url(' + cfg.fonts + f + '.ttf)').load()
        .then(function (face) { document.fonts.add(face); }).catch(function () {});
    }));
  }
  function loadWasm() {
    return Promise.all((cfg.wasm || ['hash_atlas.wasm']).map(function (u) {
      return fetch(u).then(function (r) { if (!r.ok) throw new Error(u + ' ' + r.status); return r.arrayBuffer(); });
    })).then(function (parts) {
      var n = parts.reduce(function (a, p) { return a + p.byteLength; }, 0), all = new Uint8Array(n), o = 0;
      parts.forEach(function (p) { all.set(new Uint8Array(p), o); o += p.byteLength; });
      return WebAssembly.instantiate(all, imports);
    });
  }
  layout();
  requestAnimationFrame(frame);
  // The host and tests can await the actual startup, including async WASM compilation.
  cfg.ready = Promise.all([loadWasm(), loadFonts()]).then(function (r) {
    ex = r[0].instance.exports; mem = ex.memory;
    ['prefs.json', 'campaign.json'].forEach(function (k) {
      var v = sget(k);
      if (v) { var a = put(k), b = put(v); ex.ha_preload(a[0], a[1], b[0], b[1]); ex.ha_free(a[0], a[1]); ex.ha_free(b[0], b[1]); }
    });
    var lang = put(cfg.lang || (navigator.language || 'en').slice(0, 2));
    var first = outText(ex.ha_boot(lang[0], lang[1], Date.now()));
    ex.ha_free(lang[0], lang[1]);
    if (first.indexOf('error:') === 0) { error = first; return false; }
    ready = true;
    syncOrientation(false);
    act(first);
    setInterval(function () { if (ready && !document.hidden) ex.ha_flush(Date.now()); }, 15000);
    return true;
  }).catch(function (e) { error = String(e && e.message || e); return false; });
})();
