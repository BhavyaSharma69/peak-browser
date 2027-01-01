// Scratchboard: draws shapes as thousands of light scratches on black.
// A shape's blurred outline gives it roundness, and the roundness decides how the light falls.
let seed = 7;
const rnd = () => { seed = (seed * 1664525 + 1013904223) >>> 0; return seed / 4294967296; };
const mix = (a, b, t) => a + (b - a) * t, clamp = (x, a = 0, b = 1) => Math.min(b, Math.max(a, x)), smooth = (a, b, x) => { const t = clamp((x - a) / (b - a)); return t * t * (3 - 2 * t); };
const board = (w, h) => { const c = document.createElement('canvas'); c.width = w; c.height = h; return c; };
function art(w, h, k) {
  const out = board(w * k, h * k), g = out.getContext('2d');
  g.scale(k, k); g.lineCap = 'round';
  const S = .5, mw = Math.round(w * S), mh = Math.round(h * S);
  const form = (path, blurs) => {
    const P = new Path2D(path), m = board(mw, mh), c = m.getContext('2d', { willReadFrequently: true });
    c.scale(S, S); c.fillStyle = '#fff'; c.fill(P);
    const inside = c.getImageData(0, 0, mw, mh).data, high = new Float32Array(mw * mh);
    for (const [b, weight] of blurs) {
      const t = board(mw, mh), q = t.getContext('2d', { willReadFrequently: true });
      q.filter = `blur(${b * S}px)`; q.drawImage(m, 0, 0);
      const d = q.getImageData(0, 0, mw, mh).data;
      for (let i = 0; i < high.length; i++) high[i] += d[i * 4 + 3] / 255 * weight * b;
    }
    const at = (x, y) => high[clamp(Math.round(y * S), 0, mh - 1) * mw + clamp(Math.round(x * S), 0, mw - 1)];
    return { P, has: (x, y) => x >= 0 && y >= 0 && x < w && y < h && inside[(Math.floor(y * S) * mw + Math.floor(x * S)) * 4 + 3] > 127,
      normal: (x, y) => { const e = 3, nx = -(at(x + e, y) - at(x - e, y)) / (2 * e), ny = -(at(x, y + e) - at(x, y - e)) / (2 * e), l = Math.hypot(nx, ny, .55); return [nx / l, ny / l, .55 / l]; } };
  };
  const light = (n, L, p = 1) => { const l = Math.hypot(...L); return Math.max(0, (n[0] * L[0] + n[1] * L[1] + n[2] * L[2]) / l) ** p; };
  const box = f => { let a = w, b = h, c = 0, d = 0; for (let y = 0; y < h; y += 6) for (let x = 0; x < w; x += 6) if (f.has(x, y)) { a = Math.min(a, x); b = Math.min(b, y); c = Math.max(c, x); d = Math.max(d, y); } return [a - 6, b - 6, c + 6, d + 6]; };
  // n scratches over a form. flow: direction. tone: 0 to 1. rows of short feathers come from `clump`.
  const scratch = (f, { n, len, wide = 1.1, flow, tone, color, bend = .25, loose = .16, clip = true }) => {
    const [x0, y0, x1, y1] = box(f);
    g.save(); if (clip) g.clip(f.P);
    for (let i = 0; i < n; i++) {
      const x = mix(x0, x1, rnd()), y = mix(y0, y1, rnd());
      if (!f.has(x, y)) continue;
      const nn = f.normal(x, y), t = clamp(tone(x, y, nn));
      if (t < .015 || rnd() > .25 + t * 1.2) continue;
      const a = flow(x, y) + (rnd() - .5) * loose * 2, l = len * mix(.55, 1.25, rnd()), b = (rnd() - .5) * bend;
      const mx = x + Math.cos(a) * l * .5, my = y + Math.sin(a) * l * .5, ex = mx + Math.cos(a + b) * l * .5, ey = my + Math.sin(a + b) * l * .5;
      g.strokeStyle = color(t, x, y); g.lineWidth = wide * mix(.5, 1.25, rnd());
      g.beginPath(); g.moveTo(x, y); g.quadraticCurveTo(mx, my, ex, ey); g.stroke();
    }
    g.restore();
  };
  const fill = (path, style) => { g.fillStyle = style; g.fill(new Path2D(path)); };
  const line = (path, style, wide) => { g.strokeStyle = style; g.lineWidth = wide; g.stroke(new Path2D(path)); };
  return { out, g, form, light, scratch, fill, line };
}
// Direction that follows a list of [x, y, angle in degrees], the nearest ones most.
const follow = pts => (x, y) => { let c = 0, s = 0; for (const [a, b, d] of pts) { const w = 1 / ((x - a) ** 2 + (y - b) ** 2 + 900) ** 1.3, r = d * Math.PI / 180; c += Math.cos(r) * w; s += Math.sin(r) * w; } return Math.atan2(s, c); };
const cool = (t, a = 1) => `rgba(${mix(120, 232, t) | 0},${mix(140, 238, t) | 0},${mix(156, 242, t) | 0},${clamp(mix(.1, .95, t) * a)})`;
const warm = (t, a = 1) => `rgba(${mix(150, 250, t) | 0},${mix(156, 248, t) | 0},${mix(160, 240, t) | 0},${clamp(mix(.12, 1, t) * a)})`;
