(() => {
const root = document.documentElement, still = matchMedia('(prefers-reduced-motion: reduce)'), hero = document.querySelector('.sc-summit');
/* Pause what moves when it is off screen. */
const io = new IntersectionObserver(es => es.forEach(e => e.target.classList.toggle('sc-off', !e.isIntersecting)));
document.querySelectorAll('.sc-summit,.sc-camp').forEach(el => io.observe(el));
if (!hero) return;
const near = { x: 0, y: 0, wind: 0 }, aim = { x: 0, y: 0 };
/* Far layers lag behind on scroll, and every layer leans a little with the cursor. */
const layers = [['.sc-aurora', .2, 7], ['.sc-stars', .22, 5], ['.sc-moon', .18, 9], ['.sc-far', .1, 15], ['.sc-left', .05, 8], ['.sc-peak', 0, 24], ['.sc-front', 0, 40], ['.sc-pines', 0, 40]].map(([s, k, m]) => [hero.querySelector(s), k, m]);
const lean = () => {
  const y = still.matches ? 0 : Math.min(Math.max(0, scrollY), hero.offsetHeight);
  for (const [el, k, m] of layers) el.style.transform = `${el.matches('.sc-peak') ? 'translateX(-50%) ' : ''}translate(${(-near.x * m).toFixed(1)}px,${(y * k).toFixed(1)}px) scale(${m > 14 ? 1.07 : 1})`;
};
for (const [el, , m] of layers) if (m > 14) el.style.transformOrigin = '50% 100%';

/* The northern lights */
const sky = hero.querySelector('.sc-aurora'), gl = sky.getContext('webgl', { alpha: true, premultipliedAlpha: true, antialias: false, powerPreference: 'low-power' });
let paint = () => {};
if (!gl) sky.classList.add('sc-plain');
if (gl) {
  const frag = `precision highp float; uniform vec2 r; uniform float t; uniform vec3 a, b;
float h(float n){ return fract(sin(n)*43758.5453); }
float n1(float x){ float i = floor(x), f = fract(x); f = f*f*(3.-2.*f); return mix(h(i), h(i+1.), f); }
float n2(vec2 p){ vec2 i = floor(p), f = fract(p); f = f*f*(3.-2.*f); float k = i.x + i.y*57.; return mix(mix(h(k), h(k+1.), f.x), mix(h(k+57.), h(k+58.), f.x), f.y); }
void main(){
  vec2 u = gl_FragCoord.xy/r; float x = u.x*r.x/r.y; vec3 c = vec3(0); float s = 0.;
  for (int i = 0; i < 3; i++) {
    float k = float(i), q = x*(.75+k*.3) + k*9.7;
    float fold = n1(q*1.1 + t*.035)*1.3 + n1(q*2.7 - t*.05)*.42 + n1(q*6. + t*.08)*.10;
    float base = .10 + k*.13 + fold*.30;
    float d = u.y - base;
    float rays = .45 + .55*n2(vec2((x + fold*.55)*26. + k*40., t*.16)) ; rays *= .6 + .4*n2(vec2((x+fold*.4)*70., t*.3));
    float v = smoothstep(-.035, .03, d)*exp(-max(d, 0.)*(4.3 + k*.9))*rays*(.35 + .65*n1(q*.9 - t*.04 + 4.));
    c += mix(a, b, smoothstep(.02, .42, d + k*.05))*v*(.95 - k*.2); s += v;
  }
  c *= smoothstep(1., .72, u.y)*(.45 + .55*smoothstep(0., .5, u.x)); c = c/(1. + .35*c);
  c += (h(dot(gl_FragCoord.xy, vec2(.0671, .5837))*91.) - .5)*.012*min(1., s*4.);
  c = max(c, 0.); gl_FragColor = vec4(c, max(c.r, max(c.g, c.b))*.55);
}`;
  const g = gl.createProgram(), add = (k, src) => { const o = gl.createShader(k); gl.shaderSource(o, src); gl.compileShader(o); gl.attachShader(g, o); return o; };
  add(gl.VERTEX_SHADER, 'attribute vec2 p; void main(){ gl_Position = vec4(p, 0., 1.); }'); const f = add(gl.FRAGMENT_SHADER, frag);
  gl.linkProgram(g);
  if (gl.getProgramParameter(g, gl.LINK_STATUS)) {
    gl.useProgram(g); gl.bindBuffer(gl.ARRAY_BUFFER, gl.createBuffer()); gl.bufferData(gl.ARRAY_BUFFER, new Float32Array([-1, -1, 3, -1, -1, 3]), gl.STATIC_DRAW);
    const at = gl.getAttribLocation(g, 'p'); gl.enableVertexAttribArray(at); gl.vertexAttribPointer(at, 2, gl.FLOAT, false, 0, 0);
    const u = k => gl.getUniformLocation(g, k), [ur, ut, ua, ub] = ['r', 't', 'a', 'b'].map(u);
    const rgb = v => { const m = getComputedStyle(root).getPropertyValue(v).trim(); return [1, 3, 5].map(i => parseInt(m.slice(i, i + 2), 16) / 255); };
    const dye = () => { gl.uniform3fv(ua, rgb('--aurora')); gl.uniform3fv(ub, rgb('--aurora-2')); paint(still.matches ? 40 : performance.now() / 1000 + 40); };
    // Soft light needs few points: half the size looks the same.
    const size = () => { sky.width = Math.min(900, sky.clientWidth * .5); sky.height = sky.width * sky.clientHeight / sky.clientWidth; gl.viewport(0, 0, sky.width, sky.height); gl.uniform2f(ur, sky.width, sky.height); dye(); };
    paint = s => { gl.uniform1f(ut, s); gl.drawArrays(gl.TRIANGLES, 0, 3); };
    new ResizeObserver(size).observe(sky);
    new MutationObserver(dye).observe(root, { attributeFilter: ['data-theme'] });
  } else console.warn(gl.getShaderInfoLog(f));
}

/* Snow, blown about by the cursor */
const snow = hero.querySelector('.sc-snow'), ctx = snow.getContext('2d');
let w = 0, h = 0, tint = '#fff', flakes = [];
const fit = () => { const k = Math.min(devicePixelRatio || 1, 1.5); w = snow.clientWidth; h = snow.clientHeight; snow.width = w * k; snow.height = h * k; ctx.setTransform(k, 0, 0, k, 0, 0); tint = getComputedStyle(root).getPropertyValue('--snow').trim(); const n = Math.round(Math.min(130, w / 10)); flakes = Array.from({ length: n }, (_, i) => flakes[i] || { x: Math.random() * w, y: Math.random() * h, z: .35 + Math.random() ** 2 * 1.5, p: Math.random() * 7 }); };
new ResizeObserver(fit).observe(snow);
new MutationObserver(fit).observe(root, { attributeFilter: ['data-theme'] });
const fall = (dt, s) => {
  ctx.clearRect(0, 0, w, h); ctx.fillStyle = tint;
  for (const f of flakes) {
    f.x += (-16 * f.z + Math.sin(s * .7 + f.p) * 9 + near.wind * f.z) * dt; f.y += (24 + 30 * f.z) * dt;
    if (f.y > h + 4) { f.y = -4; f.x = Math.random() * w * 1.1; }
    if (f.x < -6) f.x = w + 5; else if (f.x > w + 6) f.x = -5;
    ctx.globalAlpha = Math.min(.9, .25 + f.z * .36); const r = .7 + f.z * 1.15;
    ctx.beginPath(); ctx.arc(f.x, f.y, r, 0, 6.3); ctx.fill();
  }
};
addEventListener('pointermove', e => { if (e.pointerType === 'touch') return; aim.x = e.clientX / innerWidth * 2 - 1; aim.y = e.clientY / innerHeight * 2 - 1; near.wind += Math.max(-60, Math.min(60, e.movementX)) * 1.6; }, { passive: true });
let last = 0, odd = false;
const frame = now => {
  requestAnimationFrame(frame);
  if (still.matches || hero.classList.contains('sc-off') || root.classList.contains('asleep') || document.hidden) { last = 0; return; }
  if (odd = !odd) return; // 30 pictures a second is plenty
  const dt = last ? Math.min(.06, (now - last) / 1000) : .033; last = now;
  near.x += (aim.x - near.x) * .07; near.wind = Math.max(-420, Math.min(420, near.wind * .94));
  lean();
  if (root.dataset.theme !== 'basic') { paint(now / 1000 + 40); fall(dt, now / 1000); }
};
lean();
if (still.matches) { fit(); fall(0, 1); }
requestAnimationFrame(frame);
})();
