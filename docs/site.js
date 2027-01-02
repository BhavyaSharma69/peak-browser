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

// 47 tents, one for each open tab. Wait five minutes and they go dark, all but three.
(() => {
  const box = document.querySelector('#nt');
  if (!box) return;
  const section = box.closest('section'), $ = s => section.querySelector(s), still = matchMedia('(prefers-reduced-motion: reduce)');
  const land = $('.nt-land'), camp = $('.nt-tents'), tip = $('.nt-tip'), now = $('.nt-now'), note = $('.nt-note'), go = $('.nt-go');
  let seed = 11;
  const rnd = () => (seed = (seed * 16807) % 2147483647) / 2147483647;
  // Each slope is a line from left to right, with its tents standing on it.
  const slopes = [
    { fill: '--far', n: 0, pts: [[0, 250], [70, 190], [120, 215], [215, 92], [262, 128], [300, 108], [392, 214], [470, 178], [560, 226], [668, 120], [712, 62], [752, 96], [790, 84], [900, 214], [1000, 168]], snow: 'M215 92 262 128 300 108 340 155 310 146 298 176 268 142 246 166 228 136 196 158 188 127ZM712 62 752 96 790 84 842 145 808 132 796 164 762 120 738 156 722 108 692 134 684 96Z' },
    { fill: '--mid', n: 13, s: 21, pts: [[0, 286], [110, 262], [240, 246], [360, 268], [480, 284], [610, 262], [740, 232], [870, 252], [1000, 280]] },
    { fill: '--near', n: 11, s: 29, pts: [[0, 318], [130, 330], [270, 312], [420, 330], [560, 342], [700, 318], [850, 300], [1000, 322]] },
    { fill: '--mid', n: 9, s: 38, pts: [[0, 388], [160, 366], [320, 376], [480, 396], [640, 386], [800, 362], [1000, 380]] },
    { fill: '--near', n: 8, s: 49, pts: [[0, 420], [180, 432], [380, 426], [560, 440], [760, 428], [1000, 410]] },
    { fill: '--ground', n: 6, s: 62, pts: [[0, 488], [200, 478], [420, 486], [640, 478], [820, 486], [1000, 474]] }
  ];
  const high = (pts, x) => { const i = Math.max(1, pts.findIndex(p => p[0] >= x)), [a, b] = [pts[i - 1], pts[i]]; return a[1] + (b[1] - a[1]) * (x - a[0]) / (b[0] - a[0]); };
  land.innerHTML = slopes.map(s => `<path fill="var(${s.fill})" d="M${s.pts.map(p => p.join(' ')).join('L')}V500H0Z"/>${s.snow ? `<path fill="var(--snow-shade)" fill-opacity=".55" d="${s.snow}"/>` : ''}`).join('');
  $('.nt-sky').innerHTML = `<svg>${Array.from({ length: 130 }, () => `<circle cx="${(rnd() * 100).toFixed(1)}%" cy="${(rnd() ** 1.3 * 58).toFixed(1)}%" r="${(.6 + rnd() ** 3 * 1.7).toFixed(1)}"/>`).join('')}</svg>`;
  const idle = ['Untitled document (14)', 'lab report FINAL 2', 'lab report FINAL 3', 'is 2 am late', 'flights I won’t book', 'recipe I won’t cook', 'what day is it', 'group work (just me)', 'wrong timetable', 'PDF, page 1 of 412', 'how to read faster', 'notes from week 1', 'week 2 notes (none)', 'bus times, missed it', 'napping upright', 'do plants get lonely', 'is cereal dinner', 'why am I like this', 'citation generator', 'how to cite a dream', 'laptop fan loud why', 'laptop fan louder why', 'Untitled document (15)', 'quiz, closed at 11:59', 'how to email a professor', 'synonyms for very', 'synonyms for synonym', 'map of campus, still lost', 'one more episode', 'graph paper to print', 'printer not found', 'why is the printer angry', 'tiny desks for tiny rooms', 'free fonts, 900 of them', 'how to fold a fitted sheet', 'budget (sad)', 'jobs that involve naps', 'course I forgot I took', 'alarm sounds, gentle', 'alarm sounds, not gentle', 'crumbs under space bar', 'deadline countdown', 'used xylophone, cheap', 'zebra facts for a friend'];
  const kept = { 27: ['the tab you’re in', 'you', 'You’re in this one, so it stays up.'], 36: ['panic songs, playing', 'music', 'It’s playing music, so it stays up.'], 44: ['half an essay, not saved', 'essay', 'You typed something in here, so it stays up.'] };
  const tents = [];
  for (const s of slopes) for (let k = 0; k < s.n; k++) {
    const i = tents.length, x = (k + .5 + (rnd() - .5) * .42) / s.n * 960 + 20, el = document.createElement('button'), keep = kept[i];
    el.type = 'button'; el.className = 'nt-tent' + (keep ? ' up' : ''); el.tabIndex = i ? -1 : 0;
    el.style.cssText = `left:${x / 10}%;top:${high(s.pts, x) / 5}%;--s:${(s.s * (.9 + rnd() * .2)).toFixed(1)}`;
    el.innerHTML = `<svg viewBox="0 0 40 30" aria-hidden="true"><path class="nt-a" d="M15 2 29 27 1 29Z"/><path class="nt-b" d="M15 2 25 3 39 25 29 27Z"/><path class="nt-s" d="M15 2 25 3 39 25 29 27Z"/><path class="nt-d" d="M15 9 21 28 9 28.600Z"/></svg>${keep ? `<span class="nt-tag" aria-hidden="true">${keep[1]}</span>` : ''}`;
    camp.append(el);
    tents.push({ el, keep, title: keep ? keep[0] : idle.pop(), up: true });
  }
  let timers = [];
  const show = (t, up) => { t.up = up; t.el.classList.toggle('zz', !up); t.el.setAttribute('aria-label', `${t.title}, ${up ? 'awake' : 'asleep'}`); };
  const tell = words => {
    const up = tents.filter(t => t.up).length;
    section.style.setProperty('--lit', ((up - 3) / 44).toFixed(3));
    now.textContent = up === 47 ? '47 tabs awake. Nobody is sleeping tonight.' : up === 3 ? '3 awake, 44 asleep. Look, stars.' : `${up} awake, ${47 - up} asleep.`;
    note.textContent = words ?? (up === 47 ? 'One tent, one tab. Every light is your memory burning.' : 'You, the music and the unsaved essay stay up. Click a tent to wake it.');
    go.textContent = up > 3 ? 'Wait 5 minutes' : 'Wake everyone up';
  };
  const stop = () => { timers.forEach(clearTimeout); timers = []; };
  go.addEventListener('click', () => {
    stop();
    const sleep = tents.some(t => t.up && !t.keep), turn = tents.filter(t => !t.keep && t.up === sleep).map(t => [Math.random(), t]).sort((a, b) => a[0] - b[0]);
    if (still.matches) { turn.forEach(([, t]) => show(t, !sleep)); tell(); return; }
    turn.forEach(([, t], i) => timers.push(setTimeout(() => { show(t, !sleep); tell(i < turn.length - 1 ? (sleep ? 'Five minutes, a bit faster.' : 'Good morning.') : undefined); }, (sleep ? 2600 : 900) * (i / turn.length) ** .8)));
  });
  // A tent is small, so a click or a touch goes to the nearest one.
  const nearest = e => {
    const b = box.getBoundingClientRect(); let best = null, d = 34;
    for (const t of tents) { const r = t.el.getBoundingClientRect(), k = Math.hypot(Math.max(0, r.left - e.clientX, e.clientX - r.right), Math.max(0, r.top - e.clientY, e.clientY - r.bottom)) + Math.hypot(r.left + r.width / 2 - e.clientX, r.top + r.height / 2 - e.clientY) * .05; if (k < d) { d = k; best = t; } }
    return best;
  };
  let pointed = null;
  const point = t => {
    if (pointed && pointed !== t) pointed.el.classList.remove('on');
    pointed = t; tip.classList.toggle('on', !!t);
    if (!t) return;
    t.el.classList.add('on'); tip.textContent = t.title + (t.up ? '' : ', asleep');
    const b = box.getBoundingClientRect(), r = t.el.getBoundingClientRect(), w = tip.offsetWidth;
    tip.style.transform = `translate(${Math.min(Math.max(8, r.left - b.left + r.width / 2 - w / 2), b.width - w - 8)}px,${Math.max(4, r.top - b.top - 40)}px)`;
  };
  const press = t => {
    stop();
    if (t.keep) tell(t.keep[2]);
    else { show(t, !t.up); tell(t.up ? `“${t.title}” is awake again.` : `“${t.title}” is asleep. Its memory is yours.`); }
    point(t);
  };
  box.addEventListener('pointermove', e => { if (e.pointerType !== 'touch') point(nearest(e)); }, { passive: true });
  box.addEventListener('pointerleave', () => point(null));
  box.addEventListener('click', e => { const t = e.detail ? nearest(e) : tents.find(t => t.el === e.target.closest('.nt-tent')); if (t) press(t); });
  camp.addEventListener('focusin', e => { if (e.target.matches(':focus-visible')) point(tents.find(t => t.el === e.target)); });
  camp.addEventListener('focusout', () => point(null));
  camp.addEventListener('keydown', e => {
    const i = tents.findIndex(t => t.el === document.activeElement), to = { ArrowRight: i + 1, ArrowDown: i + 1, ArrowLeft: i - 1, ArrowUp: i - 1, Home: 0, End: 46 }[e.key];
    if (to === undefined || i < 0) return;
    e.preventDefault(); tents[i].el.tabIndex = -1; const n = tents[(to + 47) % 47].el; n.tabIndex = 0; n.focus();
  });
  tents.forEach(t => show(t, true));
  tell();
})();

// A toy of Peak's smart swipes. Pages sit side by side on a strip and a camera
// moves along it: the finger moves the camera 1:1, a spring finishes the move.
(() => {
  const root = document.querySelector('.sw');
  if (!root) return;
  const $ = q => root.querySelector(q);
  const stage = $('.sw-stage'), label = $('.sw-label'), dots = $('.sw-dots'), now = $('.sw-now');
  const pages = {};
  root.querySelectorAll('.sw-page').forEach(p => pages[p.dataset.page] = p);
  const [backBtn, nextBtn] = root.querySelectorAll('.sw-btn');
  const calm = matchMedia('(prefers-reduced-motion: reduce)');

  let W = stage.clientWidth;
  let at = 0;                          // the slot we are on, or on our way to
  let cam = 0, speed = 0;              // the camera, in px along the strip, and px per ms
  let slots = { 0: 'list0' };          // what lies in each slot
  let opened = 0, home = 'list0';      // the result and the list you came from
  let hand = null;                     // the swipe in progress
  let raf = 0, last = 0;

  const here = () => slots[at];
  const isList = id => id.startsWith('list');
  const after = id => id === 'list0' ? 'list1' : isList(id) || id === '9' ? null : String(+id + 1);
  const before = id => id === 'list0' ? null : id === 'list1' ? 'list0' : home;
  const words = (id, side) => isList(id) ? (side > 0 ? 'Next page' : 'Back') : side > 0 ? 'Next result' : 'Back to the list';
  const far = () => Math.min(190, W * .4);

  // Put the right pages on both sides, except where a page is still leaving.
  const dress = () => {
    for (const side of [-1, 1]) {
      const to = side > 0 ? after(here()) : before(here());
      if (slots[at + side] !== to && (cam - at * W) * side < W * .12) slots[at + side] = to;
    }
  };

  const shown = new Set();
  const draw = () => {
    const first = Math.floor(cam / W), seen = new Set();
    for (const s of [first, first + 1]) {
      const id = slots[s];
      if (!id || Math.abs(s * W - cam) >= W) continue;
      pages[id].style.transform = `translate3d(${s * W - cam}px,0,0)`;
      pages[id].style.visibility = 'visible';
      seen.add(id);
      shown.add(id);
    }
    for (const id of shown) if (!seen.has(id)) { pages[id].style.visibility = 'hidden'; shown.delete(id); }
  };

  // A spring without bounce that keeps the speed it is given.
  const K = .019;
  const tick = t => {
    const dt = Math.min(32, t - last || 16), goal = at * W;
    last = t;
    const d = cam - goal, c = speed + K * d, e = Math.exp(-K * dt);
    cam = goal + (d + c * dt) * e;
    speed = (speed - K * c * dt) * e;
    const done = Math.abs(cam - goal) < .4 && Math.abs(speed) < .02;
    if (done) { cam = goal; speed = 0; }
    dress();
    draw();
    raf = done ? 0 : requestAnimationFrame(tick);
  };
  const settle = () => {
    if (calm.matches) { cam = at * W; speed = 0; dress(); return draw(); }
    if (!raf) { last = 0; raf = requestAnimationFrame(tick); }
  };
  const freeze = () => { cancelAnimationFrame(raf); raf = 0; };

  const tell = () => {
    const id = here(), page = pages[id], list = isList(id);
    $('.sw-url').textContent = page.dataset.url;
    now.innerHTML = '<span></span><span class="sw-hide"></span>';
    now.firstChild.textContent = list ? `Page ${id === 'list0' ? 1 : 2} of 2` : `Result ${+id + 1} of 10`;
    now.lastChild.textContent = ': ' + page.dataset.title;
    for (const [b, side] of [[backBtn, -1], [nextBtn, 1]]) {
      b.textContent = words(id, side);
      b.setAttribute('aria-disabled', !(side > 0 ? after(id) : before(id)));
    }
    const inside = stage.contains(document.activeElement);
    for (const k in pages) pages[k].inert = k !== id;
    if (!list) root.querySelector(`[data-go="${id}"]`).classList.add('sw-read');
    root.querySelectorAll('.sw-hit').forEach(h => h.classList.toggle('sw-left', +h.dataset.go === opened && h.matches('.sw-read')));
    page.style.visibility = 'visible'; // what is hidden cannot take focus
    shown.add(id);
    // Keyboard focus goes back to the result you opened, or stays on the page.
    if (inside) (list && page.querySelector('.sw-left') || stage).focus({ preventScroll: true });
  };

  // One step. Whatever asks for it, this is the only place that takes it.
  const step = (side, to) => {
    const id = to || slots[at + side];
    if (!id) return;
    if (isList(here()) && !isList(id)) { home = here(); opened = +id; }
    slots[at += side] = id;
    for (const s in slots) if (Math.abs(s - at) > 3) delete slots[s];
    tell();
    settle();
  };
  const press = (side, to) => {
    stopDemo();
    if (hand) drop(false);
    // Turning round while the last page is still leaving: finish that first.
    const stays = slots[at + side], want = to || (side > 0 ? after(here()) : before(here()));
    if (!want) return;
    if (stays !== want) { if (Math.abs(cam - at * W) > 1) { freeze(); cam = at * W; speed = 0; } slots[at + side] = want; }
    step(side, to);
  };

  /* A swipe: lift, move, drop */
  const lift = () => {
    freeze();
    W = stage.clientWidth;
    speed = 0;
    dress();
    hand = { from: cam, dx: 0, v: 0, t: 0, sure: false };
  };
  const ahead = side => {
    const id = slots[at + side];
    if (!id) return null;
    // A page that is still leaving can be caught and pulled back in.
    const usual = side > 0 ? after(here()) : before(here());
    return id === usual ? words(here(), side) : isList(id) ? 'Back to the list' : `Back to result ${+id + 1}`;
  };
  const move = (dx, v) => {          // dx > 0 is forward
    hand.dx = dx;
    hand.v = v;
    hand.t = performance.now();
    const side = Math.sign(dx) || 1, text = ahead(side), d = Math.abs(dx);
    cam = hand.from + (text ? Math.max(-W, Math.min(W, dx)) : side * (1 - 1 / (d * .5 / W + 1)) * W * .4);
    if (!calm.matches) draw(); else cam = hand.from;
    // Where the page would glide to counts, so the label always tells the truth.
    const part = text ? Math.min(1, Math.max(0, d + v * side * 200) / far()) : 0;
    hand.sure = part >= 1 && d > 20;
    label.classList.toggle('sw-sure', hand.sure);
    if (text) {
      label.textContent = text;
      label.classList.toggle('sw-right', side > 0);
      label.style.transform = `translate(${side * ((1 - part) * 60 - 18)}px,-50%)`;
    }
    label.style.opacity = text ? Math.min(1, d / 24) : 0;
    finger(-dx);
  };
  const drop = go => {
    const { dx, v, sure } = hand;
    hand = null;
    speed = calm.matches ? 0 : Math.max(-4, Math.min(4, v));
    label.style.opacity = 0;
    finger(0);
    if (go && sure) step(Math.sign(dx)); else settle();
  };
  const finger = x => {
    dots.style.transition = x ? 'none' : 'transform .3s var(--ease-out)';
    dots.style.transform = `translateX(${42 * Math.tanh(x / 150)}px)`;
    dots.classList.toggle('sw-on', !!x);
  };

  /* Two fingers on a trackpad. Nothing says when they lift, so a full swipe acts
     at once, and what still comes after it is coasting and is ignored. */
  let w = null;
  const endWheel = () => { if (w && w.mine && !w.over && hand) drop(false); w = null; };
  const fresh = () => ({ x: 0, y: 0, mine: null, over: false, t: 0, v: 0, top: 0, low: 1e9, up: 0, size: 0, idle: 0, acted: 0 });
  stage.addEventListener('wheel', e => {
    if (e.ctrlKey || e.shiftKey || e.deltaMode) return;
    if (drag) return;
    const sideways = Math.abs(e.deltaX) > Math.abs(e.deltaY) * 2;
    w = w || fresh();
    clearTimeout(w.idle);
    // Only clearly sideways swipes are kept from the page (and from the browser's own back).
    if (sideways && w.mine !== false && e.cancelable) e.preventDefault();
    const size = Math.abs(e.deltaX), t = e.timeStamp;
    if (w.over && w.mine && sideways) {
      // Coasting only gets slower. Clearly faster again, or the other way, is a new swipe.
      w.top = Math.max(w.top, size);
      w.up = size > w.size ? w.up + 1 : size < w.size ? 0 : w.up;
      w.low = Math.min(w.low, size);
      w.size = size;
      const turned = Math.sign(e.deltaX) !== w.side && size > 3;
      const again = w.low < w.top * .3 && w.up > 1 && size > w.low * 2 + 8;
      if (t - w.acted > 250 && (turned || again)) w = fresh();
    }
    w.idle = setTimeout(endWheel, 180);
    if (w.over) return;
    w.x += e.deltaX;
    w.y += Math.abs(e.deltaY);
    if (w.mine === null) {
      if (Math.abs(w.x) + w.y < 8) return;
      w.mine = Math.abs(w.x) > w.y * 2;
      if (!w.mine) { w.over = true; return; }
      stopDemo();
      lift();
    }
    if (w.y > Math.abs(w.x) + 20) { w.over = true; return drop(false); }
    const v = e.deltaX / Math.max(8, Math.min(50, t - w.t));
    w.v = w.t ? w.v * .5 + v * .5 : 0;
    w.t = t;
    move(w.x, 0);
    if (!hand.sure) return;
    w.over = true;
    w.side = Math.sign(w.x);
    w.acted = t;
    w.top = w.size = size;
    hand.v = w.v;
    drop(true);
  }, { passive: false });

  /* Dragging, with a mouse or a finger */
  let drag = null, dragged = false;
  stage.addEventListener('pointerdown', e => {
    if (e.button || !e.isPrimary) return;
    dragged = false;
    drag = { id: e.pointerId, x: e.clientX, y: e.clientY, px: e.clientX, t: e.timeStamp, v: 0, on: false };
  });
  addEventListener('pointermove', e => {
    if (!drag || e.pointerId !== drag.id) return;
    if (!drag.on) {
      const x = Math.abs(e.clientX - drag.x), y = Math.abs(e.clientY - drag.y);
      if (x < 6 && y < 6) return;
      if (y > x) { drag = null; return; }
      stopDemo();
      if (hand) drop(false);
      drag.on = dragged = true;
      drag.x = drag.px = e.clientX;
      try { stage.setPointerCapture(drag.id); } catch {}
      stage.classList.add('sw-held');
      lift();
    }
    if (e.clientX !== drag.px) {
      drag.v = drag.v * .3 + .7 * (drag.px - e.clientX) / Math.max(4, e.timeStamp - drag.t);
      drag.px = e.clientX;
      drag.t = e.timeStamp;
    }
    move(drag.x - e.clientX, drag.v);
  });
  const up = e => {
    if (!drag || e.pointerId !== drag.id) return;
    const d = drag;
    drag = null;
    stage.classList.remove('sw-held');
    if (!d.on || !hand) return;
    if (e.timeStamp - d.t > 60) move(hand.dx, 0); // the finger rested before it lifted
    drop(e.type === 'pointerup');
  };
  addEventListener('pointerup', up);
  addEventListener('pointercancel', up);
  stage.addEventListener('dragstart', e => e.preventDefault());

  /* Clicks, buttons and keys */
  stage.addEventListener('click', e => {
    if (dragged && e.detail) { dragged = false; return; }
    const hit = e.target.closest('.sw-hit');
    if (hit) press(1, hit.dataset.go);
  });
  backBtn.addEventListener('click', () => press(-1));
  nextBtn.addEventListener('click', () => press(1));
  root.addEventListener('keydown', e => {
    const side = { ArrowRight: 1, ArrowLeft: -1 }[e.key];
    if (!side || e.ctrlKey || e.metaKey || e.altKey || e.shiftKey) return;
    e.preventDefault();
    if (!e.repeat) press(side);
  });

  /* Once, when the toy comes into view: a swipe that goes a little way and lets go */
  let demo = 0;
  const stopDemo = () => {
    if (!demo) return;
    cancelAnimationFrame(demo);
    demo = 0;
    if (hand) drop(false);
  };
  const play = () => {
    let start = 0;
    const frame = t => {
      start = start || t;
      const p = Math.min(1, (t - start) / 1100);
      if (!hand) lift();
      move(1 + 120 * (p < .75 ? 1 - (1 - p / .75) ** 3 : 1), 0);
      if (p < 1) demo = requestAnimationFrame(frame); else { demo = 0; drop(false); }
    };
    demo = requestAnimationFrame(frame);
  };
  const io = new IntersectionObserver(([e]) => {
    if (!e.isIntersecting) return;
    io.disconnect();
    if (!calm.matches && !hand && at === 0 && !drag && !w) play();
  }, { threshold: .9 });
  io.observe($('.sw-window'));

  if (matchMedia('(hover: none) and (pointer: coarse)').matches) $('.sw-how').textContent = 'Swipe it.';
  new ResizeObserver(() => {
    const wide = stage.clientWidth;
    if (!wide || wide === W) return;
    stopDemo();
    if (hand) drop(false);
    freeze();
    W = wide; cam = at * W; speed = 0;
    dress(); draw();
  }).observe(stage);
  dress(); draw(); tell();
})();

(() => {
  const $ = (q, r = document) => r.querySelector(q), $$ = (q, r = document) => [...r.querySelectorAll(q)];
  const root = document.documentElement;

  // One choice out of several buttons, with the arrow keys.
  const choose = (group, pick) => group.addEventListener('keydown', e => {
    const by = { ArrowRight: 1, ArrowDown: 1, ArrowLeft: -1, ArrowUp: -1, Home: 0, End: 0 }[e.key];
    if (by === undefined) return;
    e.preventDefault();
    const all = $$('button', group), at = all.indexOf(document.activeElement);
    const next = by ? all[(at + by + all.length) % all.length] : all.at(e.key === 'End' ? -1 : 0);
    pick(next);
    next.focus();
  });
  const mark = (buttons, on, attr) => buttons.forEach(b => { b.setAttribute(attr, b === on); b.tabIndex = b === on ? 0 : -1; });

  // ---- the headlamp: everything is dark but where you look
  const torch = $('.torch'), dark = $('.dark');
  const switchTo = off => { root.classList.toggle('off', off); torch.setAttribute('aria-pressed', off); torch.textContent = off ? 'Lamp off' : 'Headlamp'; };
  torch.addEventListener('click', () => switchTo(!root.classList.contains('off')));
  addEventListener('keydown', e => { if (e.key === 'Escape') switchTo(false); });
  addEventListener('pointermove', e => { dark.style.setProperty('--x', e.clientX + 'px'); dark.style.setProperty('--y', e.clientY + 'px'); }, { passive: true });
  // ---- the altimeter: from the summit down to base camp
  const alt = $('.alt'), feet = $('.alt b'), number = new Intl.NumberFormat('en');
  let asked = false;
  const height = () => { asked = false; const p = Math.min(1, Math.max(0, scrollY / Math.max(1, root.scrollHeight - innerHeight))); alt.style.setProperty('--p', p); feet.textContent = p > .985 ? 'Base camp' : number.format(Math.round(8849 - p * 3485)) + ' m'; };
  addEventListener('scroll', () => { if (!asked) { asked = true; requestAnimationFrame(height); } }, { passive: true });
  height();

  // ---- leave the page alone and it sleeps, like a tab in Peak
  const nap = $('.nap'), title = document.title;
  let bed;
  const stir = () => {
    clearTimeout(bed);
    if (root.classList.contains('asleep')) { root.classList.remove('asleep'); nap.textContent = ''; }
    bed = setTimeout(() => {
      if (document.activeElement === $('#sum') || document.hidden) return;
      nap.textContent = 'This page fell asleep. Peak tabs get five minutes. You got one.';
      root.classList.add('asleep');
    }, 60000);
  };
  for (const e of ['pointermove', 'pointerdown', 'keydown', 'scroll', 'focus']) addEventListener(e, stir, { passive: true });
  stir();
  let back;
  document.addEventListener('visibilitychange', () => {
    clearTimeout(back);
    document.title = document.hidden ? 'zzz' : 'Oh, you’re back.';
    if (!document.hidden) { back = setTimeout(() => { document.title = title; }, 2500); stir(); }
  });

  // ---- guesses that change through the day
  const day = [
    [0, 'You said one video.', ['YouTube', 'Usually around midnight'], ['Reddit', 'Often after YouTube'], ['“do spiders sleep”', 'You again']],
    [3, 'No comment.', ['Flipkart', 'You don’t need another lamp'], ['YouTube', 'Still'], ['“sleep deprivation symptoms”', 'Good question']],
    [6, 'Who is this? You have never been up at this hour.', ['Weather', 'A guess. A wild one'], ['Gmail', 'Maybe'], ['Maps', 'Are you lost?']],
    [8, 'Class started ten minutes ago.', ['Gmail', 'Usually around 9 am'], ['College portal', 'Often after Gmail'], ['Timetable', 'The link you always click']],
    [11, 'Hungry yet?', ['Mess menu', 'Usually around 1 pm'], ['Food delivery', 'Often after the mess menu'], ['College portal', 'You open it a lot']],
    [15, 'Peak productivity. Sorry.', ['GitHub', 'Usually around 4 pm'], ['Stack Overflow', 'Often after GitHub'], ['“is it too late to change majors”', 'Every semester']],
    [19, 'The assignment is open in another tab. So is this.', ['Assignment', 'You open it. You close it'], ['Wikipedia', 'Often after Assignment'], ['YouTube', 'Often after Wikipedia']],
    [22, 'Just a quick look.', ['YouTube', 'Usually around 10 pm'], ['Instagram', 'Often after YouTube'], ['Assignment', 'Due at 11:59']],
  ];
  const hour = $('#hour'), when = $('.clock output'), remark = $('.clock p'), list = $('.guess ol');
  let part = -1;
  const guessAt = () => {
    const h = +hour.value, i = day.findLastIndex(d => d[0] <= h);
    hour.setAttribute('aria-valuetext', when.textContent = `${h % 12 || 12} ${h < 12 ? 'am' : 'pm'}`);
    hour.style.setProperty('--h', h / 23);
    if (i === part) return;
    part = i;
    remark.textContent = day[i][1];
    list.replaceChildren(...day[i].slice(2).map(([name, why]) => {
      const li = document.createElement('li'), b = document.createElement('b'), s = document.createElement('span');
      b.textContent = name; s.textContent = why; li.append(b, s);
      return li;
    }));
  };
  hour.addEventListener('input', guessAt);
  guessAt();

  // ---- themes
  const themes = [
    ['standard', 'Standard', 'Mountains that follow the time of day. It is night here, always.'],
    ['basic', 'Basic', 'Flat, grey, and does not move. A personality type.'],
    ['antique', 'Antique', 'For browsing memes like it is 1887.'],
    ['brainfuck', 'Brainfuck', 'You will look like you are hacking. You are reading Reddit.'],
    ['chill', 'Chill', 'Breathe. The assignment is due tomorrow, not today.'],
    ['cool', 'Cool', 'Loud. The memes are in a file, so you can replace them when they get cringe.'],
    ['blueprint', 'Blueprint', 'Measure twice, load once.'],
    ['cockpit', 'Cockpit', 'This is your captain speaking. You have too many tabs.'],
    ['blackboard', 'Blackboard', 'A new equation each day. There will be a quiz.'],
  ];
  const group = $('.pick'), frame = $('.shown'), view = $('.window');
  let near = false;
  const load = key => {
    if (!near) return;
    frame.contentWindow.location.replace(new URL(`demo/${key}.html`, location.href));
    $('.bar').src = `demo/${key}.svg`;
  };
  const wear = b => {
    root.dataset.theme = b.value;
    $('.about').textContent = b.title;
    $('meta[name=theme-color]').content = getComputedStyle(root).getPropertyValue('--sky').trim();
    mark($$('button', group), b, 'aria-checked');
    group.style.setProperty('--mark', getComputedStyle(root).getPropertyValue('--action'));
    load(b.value);
  };
  for (const [key, name, about] of themes) {
    const b = document.createElement('button');
    Object.assign(b, { type: 'button', value: key, title: about });
    b.setAttribute('role', 'radio');
    b.innerHTML = `<svg data-theme="${key}" viewBox="0 0 96 64" aria-hidden="true"><path fill="var(--sky)" d="M0 0h96v64H0z"/><circle cx="76" cy="14" r="6" fill="var(--glow)"/><path fill="var(--far)" d="M0 50 22 30l14 12 14-10 46 26v6H0z"/><path fill="var(--mid)" d="M20 64 52 14l34 50z"/><path fill="var(--snow)" d="m52 14 13 19-6 4-5-5-4 6-5-5-5 1z"/><path fill="var(--snow-shade)" d="M52 14 40 34l5-1 5 5z"/></svg>${name}`;
    b.addEventListener('click', () => wear(b));
    group.append(b);
  }
  choose(group, wear);
  wear(group.firstChild);
  const fit = () => view.style.setProperty('--k', view.clientWidth / 1180);
  new ResizeObserver(fit).observe(view);
  new IntersectionObserver((es, o) => { if (es[0].isIntersecting) { near = true; o.disconnect(); load(root.dataset.theme); } }, { rootMargin: '600px' }).observe(view);

  // ---- YouTube
  const moves = $('.moves'), demos = $$('.demo .win');
  const play = b => {
    mark($$('button', moves), b, 'aria-checked');
    demos.forEach((d, i) => { d.hidden = i !== +b.value; });
  };
  $$('button', moves).forEach(b => b.addEventListener('click', () => play(b)));
  choose(moves, play);
  play($('button', moves));
  new IntersectionObserver(es => $('.demo').classList.toggle('on', es[0].isIntersecting)).observe($('.demo'));

  // ---- sums, as in the address bar
  const known = { pi: Math.PI, e: Math.E, c: 299792458, g: 9.80665, h: 6.62607015e-34, hbar: 1.054571817e-34, k: 1.380649e-23, na: 6.02214076e23 };
  const can = { sqrt: Math.sqrt, sin: Math.sin, cos: Math.cos, tan: Math.tan, ln: Math.log, log: Math.log10, exp: Math.exp, abs: Math.abs };
  const sum = text => {
    const t = text.toLowerCase().match(/\d*\.?\d+(?:e[+-]?\d+)?|[a-z]+|[-+*/^()]/g) || [];
    if (t.join('') !== text.toLowerCase().replace(/\s+/g, '')) return NaN;
    let i = 0;
    const atom = () => {
      const x = t[i++];
      if (x === '(') { const v = add(); if (t[i++] !== ')') return NaN; return v; }
      if (x === '-') return -power();
      if (Object.hasOwn(can, x)) { if (t[i++] !== '(') return NaN; const v = add(); if (t[i++] !== ')') return NaN; return can[x](v); }
      return Object.hasOwn(known, x) ? known[x] : Number(x ?? NaN);
    };
    const power = () => { const v = atom(); return t[i] === '^' ? (i++, v ** power()) : v; };
    const times = () => { let v = power(); while (t[i] === '*' || t[i] === '/') v = t[i++] === '*' ? v * power() : v / power(); return v; };
    const add = () => { let v = times(); while (t[i] === '+' || t[i] === '-') v = t[i++] === '+' ? v + times() : v - times(); return v; };
    const v = add();
    return i === t.length ? v : NaN;
  };
  const field = $('#sum'), out = $('.sum output');
  const replies = { chrome: 'Who?', safari: 'Lovely icon.', edge: 'Nobody typed that on purpose.', firefox: 'Respect.', opera: 'Still going?', brave: 'Are you, though?', peak: 'Present.', hi: 'You’re early.', hello: 'You’re early.', help: 'No.', why: 'Why not.', 'am i cool': 'Download it and we’ll talk.', google: 'Ask it yourself.', penguin: 'He fell.', everest: 'You’re on it.', love: 'Error 404.', '42': 'You’ve read one book.', 'i love you': 'I’m a browser.' };
  const tell = () => {
    const said = field.value.trim().toLowerCase().replace(/[?!.]+$/, ''), v = sum(field.value), ok = Number.isFinite(v), quip = Object.hasOwn(replies, said) && replies[said];
    out.textContent = quip || (ok ? '= ' + Number(v.toPrecision(10)) : said ? 'not a sum yet' : '');
    out.classList.toggle('no', !ok && !quip);
  };
  field.addEventListener('input', tell);
  $('.sum').addEventListener('submit', e => e.preventDefault());
  tell();

  // ---- the right download first
  const win = /Win/.test(navigator.userAgentData?.platform || navigator.platform), tabs = $$('.os button');
  const os = b => { mark(tabs, b, 'aria-selected'); tabs.forEach(t => { document.getElementById(t.getAttribute('aria-controls')).hidden = t !== b; }); };
  tabs.forEach(b => b.addEventListener('click', () => os(b)));
  choose($('.os'), os);
  os(tabs[win ? 1 : 0]);
  const first = $('.hero .btn.' + (win ? 'win' : 'mac')), other = $('.hero .btn.' + (win ? 'mac' : 'win'));
  first.after(other);
  other.classList.add('other');
})();
