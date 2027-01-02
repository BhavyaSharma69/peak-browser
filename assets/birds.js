// Birds on a new tab. They keep together, keep apart, and follow the mouse.
// Each theme has its own kind. When the mouse rests they fly off, and nothing runs.
(() => {
  const kind = document.body.dataset.birds, cv = document.getElementById('birds');
  if (!kind || !cv) return;
  const g = cv.getContext('2d'), dpr = Math.min(2, devicePixelRatio || 1), calm = matchMedia('(prefers-reduced-motion: reduce)').matches || document.body.classList.contains('still');
  const rnd = (a, b) => a + Math.random() * (b - a), TAU = Math.PI * 2;
  let W = 0, H = 0;
  const size = () => { W = innerWidth; H = innerHeight; cv.width = W * dpr; cv.height = H * dpr; };
  size();
  const path = (...p) => { g.beginPath(); p.forEach((q, i) => q.length === 2 ? (i ? g.lineTo(...q) : g.moveTo(...q)) : g.quadraticCurveTo(...q)); };
  // Every bird points to the right, from above or the side. f is the wing, from -1 to 1.
  const wings = (f, span, back, chord, color, tip) => {
    for (const s of [-1, 1]) {
      const y = s * span * (.35 + .65 * Math.abs(f)), x = -back * (1.15 - Math.abs(f) * .4);
      path([chord * .5, 0], [chord * .3, y * .5, x + 2, y], [x - chord * .35, y * .55, -chord * .5, 0]); g.fillStyle = color; g.fill();
      if (tip) { path([x + 2, y], [x + 3, y * .8, x + 2.5, y * .72], [x - 2, y * .7], [x + 2, y]); g.fillStyle = tip; g.fill(); }
    }
  };
  const body = (color, l, w) => { g.beginPath(); g.ellipse(0, 0, l, w, 0, 0, TAU); g.fillStyle = color; g.fill(); };
  const fan = (color, x, w) => { path([x + 4, 0], [x - 5, -w], [x - 5, w]); g.fillStyle = color; g.fill(); };
  const beak = (color, x) => { path([x, -1.4], [x + 4.5, 0], [x, 1.4]); g.fillStyle = color; g.fill(); };
  const KINDS = {
    // Alpine choughs: black, with a yellow beak. They live on real summits.
    chough: { n: 30, v: 150, flap: 9, glide: .5, draw: (f) => { wings(f, 17, 5, 10, '#14181f'); fan('#14181f', -9, 4); body('#1d222b', 9, 3.3); beak('#ffc933', 8); } },
    // Swallows in old brass ink.
    swallow: { n: 26, v: 210, flap: 13, glide: .55, draw: f => { wings(f, 16, 11, 7, '#e0b566'); g.strokeStyle = '#e0b566'; g.lineWidth = 1.5; path([-7, 0], [-13, -1, -19, -5]); g.stroke(); path([-7, 0], [-13, 1, -19, 5]); g.stroke(); body('#f3dca6', 8, 2.7); beak('#8a5a2c', 7); } },
    // Made of what the theme is made of.
    ascii: { n: 34, v: 170, flap: 9, glide: 0, flat: true, draw: (f, b) => { g.fillStyle = b.i % 6 ? '#37ff7c' : '#d6ffe3'; g.font = '700 15px Menlo,Consolas,monospace'; g.textAlign = 'center'; g.fillText(f > .35 ? '\\o/' : f > -.35 ? '-o-' : '/o\\', 0, 5); } },
    gull: { n: 16, v: 95, flap: 4.5, glide: .75, draw: f => { wings(f, 25, 7, 9, '#ffffff', '#4b4560'); fan('#ffffff', -10, 3.6); body('#fffaf5', 10, 3.3); beak('#ffb04d', 9); } },
    parrot: { n: 22, v: 190, flap: 12, glide: .2, draw: (f, b) => { const c = [['#ff2e63', '#1e9bff', '#ffd60a'], ['#1fc96b', '#ff2e63', '#1e9bff'], ['#1e9bff', '#ffb400', '#1fc96b'], ['#8b3dff', '#1fc96b', '#ff8a00']][b.i % 4]; g.lineWidth = 3; g.strokeStyle = '#111'; g.lineJoin = 'round'; path([-6, -2], [-24, -3], [-20, 0], [-24, 3], [-6, 2]); g.stroke(); g.fillStyle = c[2]; g.fill(); for (const s of [-1, 1]) { const y = s * 17 * (.35 + .65 * Math.abs(f)); path([6, 0], [5, y * .6, -5, y], [-8, y * .5, -6, 0]); g.stroke(); g.fillStyle = c[1]; g.fill(); } g.beginPath(); g.ellipse(1, 0, 10, 4.6, 0, 0, TAU); g.stroke(); g.fillStyle = c[0]; g.fill(); g.beginPath(); g.arc(8, 0, 4, 0, TAU); g.fillStyle = '#fff'; g.fill(); path([9, -2.5], [15, 0], [9, 2.5]); g.fillStyle = '#111'; g.fill(); } },
    // Folded from the drawing itself.
    crane: { n: 18, v: 120, flap: 5, glide: .3, draw: f => { const y = 17 * (.35 + .65 * Math.abs(f)); g.strokeStyle = '#dff1ff'; g.lineWidth = 1.2; g.lineJoin = 'round'; g.fillStyle = 'rgba(159,224,255,.22)'; path([8, 0], [-3, -y], [-8, 0], [-3, y], [8, 0]); g.fill(); g.stroke(); path([-20, 0], [-8, -3], [8, 0], [-8, 3], [-20, 0]); g.stroke(); path([6, -2], [18, 0], [6, 2]); g.stroke(); path([8, 0], [-8, 0]); g.stroke(); } },
    // Geese that fly in a V, as they should.
    goose: { n: 15, v: 130, flap: 6, glide: .1, vee: true, draw: f => { wings(f, 22, 8, 10, '#ffae1a', '#7a4d00'); fan('#ffae1a', -9, 3); body('#ffc95c', 10, 3.6); g.strokeStyle = '#3b2a10'; g.lineWidth = 3.2; g.lineCap = 'round'; path([8, 0], [18, 0]); g.stroke(); g.beginPath(); g.arc(19, 0, 2.6, 0, TAU); g.fillStyle = '#3b2a10'; g.fill(); } },
    // Two strokes of chalk.
    chalk: { n: 24, v: 120, flap: 7, glide: .25, flat: true, draw: (f, b) => { g.strokeStyle = ['#f5f4ea', '#ffe48f', '#ffb3c1', '#a9e0ff'][b.i % 4]; g.lineCap = 'round'; const u = -4 - f * 8; for (const o of [0, 1.1]) { g.globalAlpha *= o ? .45 : 1; g.lineWidth = 2.2; path([-15, u * .5 + 3 + o], [-8, u - 4, 0, 2 + o], [8, u - 4, 15, u * .5 + 3 - o]); g.stroke(); } } },
  };

  // Pigeons stand on the search box. Basic doesn't move, and neither do they.
  if (kind === 'pigeon') {
    const paint = () => {
      size(); g.setTransform(dpr, 0, 0, dpr, 0, 0);
      const r = document.querySelector('form input')?.getBoundingClientRect();
      if (!r) return;
      const one = (x, dir, c, peck) => {
        g.save(); g.translate(x, r.top + 1); g.scale(dir, 1); g.lineCap = 'round';
        g.strokeStyle = '#d9705f'; g.lineWidth = 1.6; for (const l of [-1, 3]) { path([l, -6], [l, 0], [l + 3, 0]); g.stroke(); }
        path([-16, -9], [-6, -17, 4, -15], [10, -12, 8, -7], [2, -3, -6, -6], [-16, -9]); g.fillStyle = c; g.fill();
        path([-15, -9], [-8, -14, 1, -12], [-2, -8, -10, -8]); g.fillStyle = '#6b727d'; g.fill();
        const [hx, hy] = peck ? [14, -6] : [9, -22];
        g.strokeStyle = '#4f7f77'; g.lineWidth = 6; path([6, -12], [hx, hy]); g.stroke(); g.beginPath(); g.arc(hx, hy, 4, 0, TAU); g.fillStyle = '#5e6672'; g.fill();
        path([hx + 3, hy - 1], [hx + (peck ? 5 : 8), hy + (peck ? 6 : 1)], [hx + 2, hy + 2]); g.fillStyle = '#3a3f47'; g.fill(); g.beginPath(); g.arc(hx + 1, hy - 1, 1.1, 0, TAU); g.fillStyle = '#ff9d3c'; g.fill(); g.restore();
      };
      one(r.right - 120, -1, '#9aa2ad', false); one(r.right - 82, 1, '#b3bac4', true); one(r.right - 34, -1, '#8b939f', false);
    };
    paint(); addEventListener('resize', paint); document.fonts?.ready.then(paint);
    return;
  }
  const K = KINDS[kind];
  if (!K || calm) return;

  const birds = Array.from({ length: Math.max(8, Math.round(K.n * Math.min(1, innerWidth / 1100))) }, (_, i) => {
    const left = Math.random() < .5;
    return { i, x: left ? rnd(-260, -30) : W + rnd(30, 260), y: rnd(.1, .6) * H, vx: (left ? 1 : -1) * K.v, vy: 0, p: rnd(0, TAU), z: rnd(.72, 1.15), gl: 0 };
  });
  const mouse = { x: W / 2, y: H / 3, at: -1e9 };
  let last = 0, on = false, away = false;
  const step = (t, now) => {
    away = now - mouse.at > 14000;
    let out = 0;
    for (const b of birds) {
      let cx = 0, cy = 0, ax = 0, ay = 0, sx = 0, sy = 0, n = 0;
      for (const o of birds) {
        if (o === b) continue;
        const dx = o.x - b.x, dy = o.y - b.y, d = dx * dx + dy * dy;
        if (d > 14400) continue;
        n++; cx += dx; cy += dy; ax += o.vx; ay += o.vy;
        if (d < 1300) { const q = 1 / Math.max(40, d); sx -= dx * q; sy -= dy * q; }
      }
      let fx = sx * 5200, fy = sy * 5200;
      if (n) { fx += cx / n * .9 + (ax / n - b.vx) * 1.1; fy += cy / n * .9 + (ay / n - b.vy) * 1.1; }
      if (away) { fx += (b.x < W / 2 ? -1 : 1) * 260; fy -= 90; } else {
        let tx = mouse.x, ty = mouse.y;
        // A place in the V behind the first goose.
        if (K.vee && b.i) { const a = birds[0], h = Math.atan2(a.vy, a.vx), k = Math.ceil(b.i / 2), s = b.i % 2 ? 1 : -1; tx = a.x - Math.cos(h) * k * 30 - Math.sin(h) * k * 24 * s; ty = a.y - Math.sin(h) * k * 30 + Math.cos(h) * k * 24 * s; fx = sx * 900 + (a.vx - b.vx) * 2; fy = sy * 900 + (a.vy - b.vy) * 2; }
        const dx = tx - b.x, dy = ty - b.y, d = Math.hypot(dx, dy) || 1, near = K.vee ? (b.i ? 0 : 200) : 95;
        // They come to the mouse but circle round it instead of sitting on it.
        const pull = d > near ? Math.min(1, (d - near) / (K.vee && b.i ? 40 : 160)) * (K.vee && b.i ? 420 : 210) : -260 * (1 - d / near);
        fx += dx / d * pull; fy += dy / d * pull;
        if (!(K.vee && b.i) && d < (K.vee ? 420 : 240)) { const s = b.i % 5 ? 1 : -1; fx += -dy / d * 90 * s; fy += dx / d * 90 * s; }
      }
      if (b.y < 40) fy += 260; if (b.y > H - 70) fy -= 320;
      b.vx += fx * t; b.vy += fy * t;
      const v = Math.hypot(b.vx, b.vy) || 1, want = Math.max(K.v * .72, Math.min(K.v * (away ? 1.8 : 1.45), v));
      b.vx *= want / v; b.vy *= want / v; b.x += b.vx * t; b.y += b.vy * t;
      // They beat their wings going up, and glide going down.
      b.gl += ((b.vy > 12 && Math.sin(now / 900 + b.i) < K.glide * 2 - 1 ? 1 : 0) - b.gl) * Math.min(1, t * 5);
      b.p += K.flap * (1 - b.gl * .92) * (b.vy < 0 ? 1.25 : 1) * t;
      if (b.x < -60 || b.x > W + 60 || b.y < -60) out++;
    }
    return !(away && out === birds.length);
  };
  const draw = () => {
    g.setTransform(dpr, 0, 0, dpr, 0, 0); g.clearRect(0, 0, W, H);
    for (const b of birds) {
      if (b.x < -60 || b.x > W + 60) continue;
      g.save(); g.translate(b.x, b.y);
      if (K.flat) g.scale(b.z, b.z); else { g.rotate(Math.atan2(b.vy, b.vx)); g.scale(b.z, b.z); }
      K.draw(b.gl > .5 ? .95 : Math.sin(b.p), b); g.restore();
    }
  };
  const go = now => { const t = Math.min(.04, (now - last) / 1000); last = now; on = step(t, now) && !document.hidden; draw(); if (on) requestAnimationFrame(go); };
  const come = e => { mouse.x = e.clientX; mouse.y = e.clientY; mouse.at = performance.now(); if (!on) { on = true; last = performance.now(); requestAnimationFrame(go); } };
  addEventListener('pointermove', come, { passive: true });
  addEventListener('resize', size);
  document.addEventListener('visibilitychange', () => { if (!document.hidden && !on) { on = true; last = performance.now(); requestAnimationFrame(go); } });
})();
