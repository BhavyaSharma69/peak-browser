// A small cat that lives at the bottom of the page. It walks, sits, washes,
// climbs the edge, and sleeps, and while it sleeps nothing runs at all.
(() => {
  const cfg = PEAK_CAT;
  if (window !== top || !cfg || !/^(https?|peak):$/.test(location.protocol)) return;
  if (cfg.where === 1 && location.protocol !== 'peak:') return;
  // Pages where it would be in the way.
  if (/(^|\.)(docs|sheets|slides|meet)\.google\.com$|(^|\.)(youtube-nocookie|figma|excalidraw|overleaf)\.com$/.test(location.hostname) || /\.pdf$/i.test(location.pathname)) return;
  const calm = matchMedia('(prefers-reduced-motion: reduce)').matches || cfg.still;

  // Coats: fur, darker stripes, belly, eyes.
  const COATS = {
    grey: ['#8b95a3', '#5d6673', '#e9edf2', '#8fe06a'], ginger: ['#e8934a', '#bf6a26', '#fff1dd', '#5fbf5a'], black: ['#2b2f38', '#171a20', '#4a505c', '#ffd34d'],
    cream: ['#f0dcc0', '#cfae84', '#fffaf0', '#4aa3df'], calico: ['#f4f1ea', '#d9822b', '#ffffff', '#58b368'], hacker: ['#0d2b16', '#37ff7c', '#123a1e', '#b8ffcf'],
    lilac: ['#b9a3d6', '#8f76b5', '#f3ecff', '#ffb86b'], blue: ['#dcefff', '#6ea8e0', '#ffffff', '#1f5fa8'], chalk: ['#f3f2e6', '#b9c4ba', '#ffffff', '#3b6b5b'],
  };
  const [FUR, DARK, BELLY, EYE] = COATS[cfg.coat] || COATS.grey;
  // One letter is one dot: f fur, d stripe, w belly, e eye, n nose, k outline, c closed eye.
  const ART = {
    body: [
      '..............k...k.',
      '.............kfk.kfk',
      '.............kffkffk',
      '.............kfffffk',
      '............kffefefk',
      '..kkkkkkkkkkkfffwnwk',
      '.kffdffdffdffffwwwk.',
      'kfffdffdffdfffffkk..',
      'kfffdffdffdfffffk...',
      'kffffffffffffffwk...',
      'kfffwwwwwwwwfffwk...',
      '.kkkkkkkkkkkkkkk....',
    ],
    sit: [
      '....k...k.',
      '...kfk.kfk',
      '...kffkffk',
      '...kfffffk',
      '...kfefefk',
      '...kffwnwk',
      '...kkfwwk.',
      '..kffffk..',
      '.kfdffwk..',
      '.kfdffwwk.',
      'kfffdffwk.',
      'kfdffdfwk.',
      'kffdffffk.',
      'kffffffwwk',
      '.kkkkkkkk.',
    ],
    nap: [
      '....kkkkkkk.......',
      '..kkfdffdffkk.....',
      '.kffdffdffdffk.k.k',
      'kfffdffdffdffkfkfk',
      'kffffffffffffkffffk',
      'kfkkkkkfffffkfcfcfk',
      'kkfffffkkfffkffwnwk',
      '.kfffffffkkkkkkkkk.',
      '..kkkkkkkkk........',
    ],
  };
  const INK = { f: FUR, d: DARK, w: BELLY, e: EYE, n: '#e58a94', k: '#14171c', c: '#14171c' };
  const P = 3, W = 96, H = 78;
  const host = document.createElement('div');
  host.style.cssText = `all:initial;position:fixed;left:0;top:0;width:${W}px;height:${H}px;z-index:2147483646;pointer-events:none;will-change:transform`;
  const root = host.attachShadow({ mode: 'closed' });
  // Built piece by piece, because many sites don't let scripts write HTML or style sheets.
  const cv = document.createElement('canvas'), grip = document.createElement('i'), g = cv.getContext('2d');
  cv.style.cssText = `display:block;width:${W}px;height:${H}px`;
  grip.style.cssText = 'position:absolute;left:22px;bottom:0;width:58px;height:42px;pointer-events:auto;cursor:grab;touch-action:none';
  grip.title = 'Pet me, or pick me up';
  root.append(cv, grip);
  const dpr = Math.min(2, devicePixelRatio || 1);
  cv.width = W * dpr; cv.height = H * dpr;

  const rnd = (a, b) => a + Math.random() * (b - a);
  const floor = () => innerHeight - H + 2;
  const cat = { x: rnd(.15, .8) * innerWidth, y: 0, vx: 0, vy: 0, dir: Math.random() < .5 ? -1 : 1, state: 'sit', t: rnd(1, 4), age: 0, wall: 0 };
  cat.y = floor();
  let held = null, hearts = [], timer = 0, moved = performance.now(), gone = false, seen = '';

  const sprite = (rows, x, y, blink) => {
    for (let r = 0; r < rows.length; r++) for (let c = 0; c < rows[r].length; c++) {
      let k = rows[r][c];
      if (k === '.') continue;
      if (k === 'e' && blink) k = 'k';
      g.fillStyle = INK[k]; g.fillRect(x + c * P, y + r * P, P + .3, P + .3);
    }
  };
  const box = (c, x, y, w, h) => { g.fillStyle = c; g.fillRect(x, y, w * P, h * P); };
  // Something for the head, earned on the mountain. x and y are its left ear.
  const hat = (x, y) => {
    if (cfg.hat === 1) { box('#d8432f', x + 3, y + 20, 6, 1.4); box('#d8432f', x + 3, y + 22, 1.6, 2.6); } // a scarf
    if (cfg.hat >= 2) { box('#14171c', x - 1, y - 3, 8, 3); box('#2f7fd1', x, y - 3, 7, 2); box('#fff', x, y + 2, 7, 1.2); box('#fff', x + 8, y - 8, 2, 2); } // a woolly hat
    if (cfg.hat >= 3) { box('#14171c', x, y + 9, 7, 2.6); box('#ffb627', x + 2, y + 10, 2.4, 1.8); box('#ffb627', x + 12, y + 10, 2.4, 1.8); } // goggles
  };
  const draw = () => {
    const a = cat.age, s = cat.state;
    g.setTransform(dpr, 0, 0, dpr, 0, 0); g.clearRect(0, 0, W, H);
    g.save();
    if (s === 'climb') { g.translate(W / 2, H / 2 + 8); g.rotate(cat.wall > 0 ? -Math.PI / 2 : Math.PI / 2); if (cat.wall < 0) g.scale(-1, 1); g.translate(-W / 2, -H / 2 - 8); }
    else if (cat.dir < 0) { g.translate(W, 0); g.scale(-1, 1); }
    const blink = a % 3.7 < .14;
    const tail = (x, y, up, sway) => { for (let i = 0; i < 7; i++) { const k = Math.round(Math.sin(a * 2.2 + i * .5) * sway * i / 6); box('#14171c', x - P - (up ? i * .35 : i) * P + k * P, y - (up ? i : i * .25) * P - P, 3, 3); } for (let i = 0; i < 7; i++) { const k = Math.round(Math.sin(a * 2.2 + i * .5) * sway * i / 6); box(i > 4 ? DARK : FUR, x - (up ? i * .35 : i) * P + k * P, y - (up ? i : i * .25) * P, 1, 1); } };
    if (s === 'walk' || s === 'climb' || s === 'held' || s === 'fall' || s === 'run') {
      const quick = s === 'run' ? 15 : 9, x = 18, y = H - 54 + (s === 'held' ? -4 : Math.abs(Math.sin(a * quick)) * -1.5);
      tail(x + 3, y + 21, s !== 'held', s === 'held' ? .4 : 1);
      // Legs behind the body, two and two.
      for (const [i, lx] of [2, 5, 11, 14].entries()) {
        const swing = s === 'held' ? .4 : s === 'fall' ? (i < 2 ? -1 : 1) : Math.sin(a * quick + (i % 2 ? Math.PI : 0) + (i > 1 ? .6 : 0));
        const long = s === 'held' ? 6 : 4.6 - Math.max(0, Math.cos(a * quick + (i % 2 ? Math.PI : 0) + (i > 1 ? .6 : 0))) * 1.2, top = y + 31;
        box('#14171c', x + lx * P + swing * 3 - 1.5, top, 3, long + .6); box(i % 2 ? FUR : DARK, x + lx * P + swing * 3, top, 2, long); box(BELLY, x + lx * P + swing * 3, top + (long - 1) * P, 2, 1);
      }
      sprite(ART.body, x, y, blink); hat(x + 39, y);
    } else if (s === 'nap') {
      const y = H - 28 + (Math.floor(a / 1.6) % 2);
      sprite(ART.nap, 20, y);
      g.fillStyle = '#8796a8'; g.font = '600 12px system-ui';
      g.save(); if (cat.dir < 0) { g.translate(W, 0); g.scale(-1, 1); } const zx = cat.dir < 0 ? 12 : 74; g.fillText('z', zx, y - 2); g.font = '600 9px system-ui'; g.fillText('z', zx + 7, y - 11); g.restore();
      if (cfg.hat > 1) hat(59, y + 4);
    } else {
      // Sitting: looks around, washes a paw, or has its back scratched.
      const y = H - 47, lick = s === 'wash' && Math.sin(a * 9) > 0;
      tail(36, H - 9, false, .8);
      sprite(ART.sit, 33, y, blink || s === 'happy');
      if (s === 'wash') { box('#14171c', 57, y + (lick ? 14 : 19), 3.4, 3); box(BELLY, 58.5, y + (lick ? 15.5 : 20.5), 2.2, 2); }
      hat(42, y);
    }
    g.restore();
    for (const h of hearts) { g.globalAlpha = Math.min(1, h.t); g.fillStyle = '#ff5d7a'; const q = 2; for (const [r, row] of ['.k.k.', 'kkkkk', 'kkkkk', '.kkk.', '..k..'].entries()) for (let c = 0; c < 5; c++) if (row[c] === 'k') g.fillRect(h.x + c * q, h.y + r * q, q, q); g.globalAlpha = 1; }
    host.style.transform = `translate(${Math.round(cat.x)}px,${Math.round(cat.y)}px)`;
  };

  const set = (state, t) => { cat.state = state; cat.t = t; };
  const choose = () => {
    const idle = performance.now() - moved > 45000, at = Math.random();
    if (calm) return set(idle ? 'nap' : 'sit', 1e9);
    if (cat.state === 'nap') return set('sit', rnd(2, 4));
    if (idle || at < .12) return set('nap', idle ? 1e9 : rnd(25, 60));
    if (at < .3) return set('wash', rnd(3, 6));
    if (at < .55) return set('sit', rnd(4, 11));
    if (Math.random() < .35) cat.dir *= -1;
    set(Math.random() < .12 ? 'run' : 'walk', rnd(3, 9));
  };
  const step = t => {
    cat.age += t; cat.t -= t;
    for (const h of hearts) { h.t -= t; h.y -= 20 * t; }
    hearts = hearts.filter(h => h.t > 0);
    const s = cat.state, far = innerWidth - W;
    if (s === 'held') return;
    if (s === 'fall') {
      cat.vy += 1700 * t; cat.x += cat.vx * t; cat.y += cat.vy * t;
      if (cat.x < -20 || cat.x > far + 20) { cat.vx *= -.5; cat.x = Math.max(-20, Math.min(far + 20, cat.x)); }
      if (cat.y >= floor()) { cat.y = floor(); set('sit', 1.5); }
      return;
    }
    if (s === 'climb') {
      cat.y -= 34 * t; cat.x = cat.wall > 0 ? far + 27 : -27;
      if (cat.y < innerHeight * .35 || cat.t <= 0) { cat.vx = -cat.wall * 120; cat.vy = 0; cat.dir = -cat.wall; cat.wall = 0; set('fall', 9); }
      return;
    }
    cat.y = floor(); cat.x = Math.max(-20, Math.min(far + 20, cat.x));
    if (s === 'walk' || s === 'run') {
      cat.x += cat.dir * (s === 'run' ? 150 : 38) * t;
      const edge = cat.dir > 0 ? cat.x > far + 14 : cat.x < -14;
      if (edge) { if (Math.random() < .5) { cat.wall = cat.dir; set('climb', rnd(4, 9)); } else cat.dir *= -1; }
    }
    if (cat.t <= 0) choose();
  };

  let last = 0;
  const SPEED = { nap: 1600, sit: 160, happy: 90, wash: 90, walk: 55, climb: 55, run: 33, fall: 16, held: 33 };
  const beat = () => {
    clearTimeout(timer);
    if (gone || document.hidden) return;
    const now = performance.now(), t = Math.min(cat.state === 'nap' ? 2 : .2, (now - last) / 1000); last = now;
    host.style.display = document.fullscreenElement ? 'none' : '';
    step(t);
    // A cat that hasn't changed isn't drawn again.
    draw();
    // Fast asleep with nobody there: wait for the mouse.
    if (cat.state === 'nap' && cat.t > 1e8 || calm && !held && !hearts.length) return;
    timer = setTimeout(beat, SPEED[cat.state] || 80);
  };
  const wake = () => { last = performance.now(); beat(); };
  addEventListener('pointermove', () => { const was = moved; moved = performance.now(); if (moved - was > 20000 && !calm) { if (cat.state === 'nap' && cat.t > 1e8) cat.t = rnd(2, 12); wake(); } }, { passive: true, capture: true });
  addEventListener('resize', () => { cat.y = Math.min(cat.y, floor()); if (cat.state !== 'climb' && cat.state !== 'fall') cat.y = floor(); draw(); }, { passive: true });
  document.addEventListener('visibilitychange', () => document.hidden ? clearTimeout(timer) : wake());
  document.addEventListener('fullscreenchange', wake);
  grip.addEventListener('pointerdown', e => {
    if (!e.isTrusted || e.button) return;
    e.preventDefault(); e.stopPropagation(); grip.setPointerCapture(e.pointerId);
    held = { x: e.clientX, y: e.clientY, dx: e.clientX - cat.x, dy: e.clientY - cat.y, far: 0, vx: 0, vy: 0, t: e.timeStamp };
  });
  grip.addEventListener('pointermove', e => {
    if (!held) return;
    held.far += Math.abs(e.clientX - held.x) + Math.abs(e.clientY - held.y);
    const t = Math.max(1, e.timeStamp - held.t) / 1000;
    held.vx = held.vx * .6 + (e.clientX - held.x) / t * .4; held.vy = held.vy * .6 + (e.clientY - held.y) / t * .4;
    [held.x, held.y, held.t] = [e.clientX, e.clientY, e.timeStamp];
    if (held.far > 6) { if (cat.state !== 'held') { cat.wall = 0; set('held', 1e9); wake(); } cat.x = e.clientX - held.dx; cat.y = e.clientY - held.dy; draw(); }
  });
  const drop = () => {
    if (!held) return;
    const h = held; held = null;
    if (h.far > 6) { const top = v => Math.max(-900, Math.min(900, v)); cat.vx = top(h.vx); cat.vy = top(h.vy); if (calm) { cat.y = floor(); set('sit', 1e9); } else set('fall', 9); }
    else { hearts.push({ x: 40 + rnd(-8, 12), y: 22, t: 1.3 }); set('happy', 2.2); }
    wake();
  };
  grip.addEventListener('pointerup', drop); grip.addEventListener('pointercancel', drop);
  for (const e of ['click', 'mousedown', 'mouseup', 'dblclick']) grip.addEventListener(e, x => x.stopPropagation());
  globalThis.peakCatAway = () => { gone = true; clearTimeout(timer); host.remove(); };
  const start = () => { if (gone || host.isConnected) return; document.documentElement.append(host); wake(); };
  // It comes once the page is there, so that it never makes one load slower.
  document.readyState === 'complete' ? setTimeout(start, 300) : addEventListener('load', () => setTimeout(start, 300));
})();
