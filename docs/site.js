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

(() => {
  const root = document.getElementById('np');
  if (!root) return;
  const $ = id => document.getElementById('np-' + id);
  const MUSIC = 3, ESSAY = 5, LIMIT = 4, SHOWN = 12;
  const titles = ["Untitled doc (14)", "how to start essay", "lab report FINAL 2", "panic songs", "is 2 am late",
    "half an essay", "flights I won't book", "recipe I won't cook", "what day is it", "group work (just me)",
    "wrong timetable", "PDF, page 1 of 412", "how to read faster", "notes from week 1", "week 2 notes (none)",
    "bus times, missed it", "lab report FINAL 3", "napping upright", "do plants get lonely", "is cereal dinner",
    "why am I like this", "citation generator", "how to cite a dream", "laptop fan loud why", "laptop fan louder why", "Untitled doc (15)",
    "quiz, closes at 11:59", "email professor how", "synonyms for very", "synonyms for synonym", "map of campus, still lost",
    "one more episode", "graph paper to print", "printer not found", "why is printer angry", "tiny desks for tiny rooms",
    "free fonts, 900 of them", "how to fold fitted sheet", "budget (sad)", "jobs that involve naps", "course I forgot I took",
    "alarm sounds, gentle", "alarm sounds, not gentle", "crumbs under space bar", "deadline countdown", "used xylophone, cheap", "zebra facts for a friend"];
  // most awake first
  const moods = [[40, 'Your fan is a helicopter now.'], [28, 'Still too hot for a lap.'], [16, 'The fan is considering landing.'],
    [7, 'The battery has stopped sweating.'], [4, 'Cool, calm, one bad idea at a time.'], [0, 'You can hear birds again.']];
  // Stomach drawings. ax: where the tube meets the tabs. c: middle of the belly.
  // slots: [x, y, scale] from c, inside out; scale is the smallest stomach that holds every slot so far.
  const guts = [
    { box: "1000 290", ax: 326, c: [455,172], wall: 18, bit: 1.15, free: [610,205], body: "M300-40V34C300 62 268 58 222 47C118 26 34 84 34 164C34 244 130 274 320 274C540 274 690 268 806 232C858 216 878 214 892 236L908 262C920 282 960 268 952 244C936 190 900 138 826 118C720 92 560 98 440 82C378 74 352 62 352 30V-40Z", lit: "M392 72C420 79 430 80 440 82C560 98 720 92 826 118C880 133 915 164 936 206", slots: [[-37,12,0.36],[-82,11,0.38],[12,13,0.38],[61,12,0.42],[-134,9,0.46],[106,11,0.46],[-109,-31,0.48],[-156,-30,0.52],[-178,9,0.54],[158,9,0.56],[-203,-30,0.62],[-58,-32,0.62],[202,9,0.64],[-230,9,0.66],[-253,-31,0.72],[-14,-33,0.72],[254,9,0.74],[38,-34,0.76],[-275,10,0.78],[299,10,0.78],[82,-33,0.8],[-61,53,0.8],[-10,51,0.8],[-298,-32,0.82],[133,-32,0.82],[-108,54,0.82],[34,51,0.82],[-226,-76,0.84],[180,-30,0.84],[-155,55,0.84],[86,51,0.84],[227,-30,0.88],[348,11,0.88],[-205,54,0.88],[-278,-75,0.9],[-182,-76,0.9],[-131,-75,0.9],[-324,11,0.9],[130,52,0.9],[-250,53,0.94],[-350,-33,0.96],[277,-30,0.96],[181,54,0.96],[-323,-74,0.98],[397,12,0.98],[-373,12,1],[-302,52,1]] },
    { box: "340 236", ax: 112, c: [158,132], wall: 10, bit: 0.72, free: [196,168], body: "M98-30V22C98 40 84 38 70 36C34 34 10 70 10 124C10 190 58 226 144 226C214 226 256 214 284 196C298 187 306 190 310 202L314 212C320 224 336 216 333 204C330 150 316 98 262 78C220 64 180 66 152 56C134 50 126 40 126 20V-30Z", lit: "M140 50C144 53 148 55 152 56C180 66 220 64 262 78C300 92 318 124 326 160", slots: [[-14,2,0.26],[14,2,0.26],[-39,0,0.4],[41,2,0.42],[2,22,0.42],[25,22,0.46],[-25,-24,0.48],[-28,24,0.5],[-55,-23,0.54],[66,0,0.58],[-69,-1,0.6],[56,22,0.6],[-2,-25,0.62],[-54,25,0.62],[79,23,0.64],[-41,-47,0.68],[29,-26,0.68],[-81,-22,0.7],[-12,49,0.72],[-66,-48,0.74],[12,49,0.74],[52,-25,0.76],[-93,-2,0.78],[-80,26,0.78],[109,25,0.78],[-42,47,0.78],[96,-1,0.8],[41,49,0.8],[-66,46,0.84],[-107,-22,0.88],[82,-24,0.88],[68,48,0.88],[-96,-49,0.9],[-14,-46,0.9],[120,-2,0.94],[-82,-70,0.96],[-52,-71,0.96],[15,-46,0.96],[135,26,0.96],[93,47,0.96],[-123,-2,0.98],[-109,25,0.98],[-1,70,0.98],[108,-22,1],[-96,46,1],[-27,72,1],[28,69,1]] }
  ];

  const still = matchMedia('(prefers-reduced-motion: reduce)'), phone = matchMedia('(max-width: 640px)');
  const svg = (tag, cls) => { const e = document.createElementNS('http://www.w3.org/2000/svg', tag); if (cls) e.setAttribute('class', cls); return e; };
  const moon = '<svg viewBox="0 0 18 18"><path d="M8 1.5A7.6 7.6 0 1 0 16.6 11 6.6 6.6 0 0 1 8 1.5z"/></svg>';
  const marks = {
    [MUSIC]: '<svg class="np-mark" viewBox="0 0 16 16" aria-hidden="true"><rect x="1" y="2" width="3.4" height="12"/><rect x="6.3" y="2" width="3.4" height="12"/><rect x="11.6" y="2" width="3.4" height="12"/></svg>',
    [ESSAY]: '<svg class="np-mark" viewBox="0 0 16 16" aria-hidden="true"><path d="M11.2 1l3.8 3.8-1.9 1.9-3.8-3.8zM8.3 3.9l3.8 3.8-6.6 6.6L1 15l.7-4.5z"/></svg>'
  };
  const stays = { [MUSIC]: 'playing music', [ESSAY]: 'has unsaved writing' };

  const tabs = titles.map((title, i) => {
    const el = document.createElement('button'), hue = (i * 7 + (i >> 2)) % 4, letter = title[0].toUpperCase();
    el.type = 'button'; el.className = 'np-tab'; el.tabIndex = -1;
    el.innerHTML = `<span class="np-i" aria-hidden="true"><b class="np-c${hue}">${letter}</b>${moon}</span><span class="np-t">${title}</span>${marks[i] || ''}<span class="np-sr"></span>`;
    $('tabs').append(el);
    const bit = svg('g', 'np-bit'), box = svg('rect', 'np-c' + hue), txt = svg('text', 'np-l' + hue);
    for (const [k, v] of Object.entries({ x: -17, y: -17, width: 34, height: 34 })) box.setAttribute(k, v);
    box.style.rx = 'calc(7px*var(--r))';
    txt.setAttribute('y', 7); txt.textContent = letter;
    bit.append(box, txt); $('bits').append(bit);
    return { i, title, el, bit, sr: el.lastChild, awake: true, turn: (i * 37) % 25 - 12 };
  });

  let current = tabs[1], used = [current];      // used: awake tabs the visitor picked, oldest first
  let belly = tabs.slice();                     // awake tabs by stomach slot, inside out
  let crowded = true, queue = [], timer = 0, live = 0, gut, note = 'One is playing music. One is an essay you have not saved.';

  const put = t => {
    const k = belly.indexOf(t), s = gut.slots[k];
    if (s) t.at = s;
    t.bit.style.opacity = s ? 1 : 0;
    t.bit.style.transform = `translate(${t.at[0]}px,${t.at[1]}px) rotate(${t.turn}deg) scale(${gut.bit * (s ? 1 : .2)})`;
  };

  function nap(t) {
    if (!t.awake) return;
    t.awake = false;
    t.el.classList.remove('np-load');
    used = used.filter(u => u !== t);
    const k = belly.indexOf(t), last = belly.pop();
    if (last !== t) { belly[k] = last; put(last); }   // the outermost bite fills the gap
    put(t);
  }

  function wake(t) {
    if (t.awake) return;
    t.awake = true;
    belly.push(t);
    if (!still.matches) {                             // drop in through the tube
      t.bit.style.transition = 'none';
      t.bit.style.transform = `translate(${gut.ax - gut.c[0]}px,${-gut.c[1]}px) scale(${gut.bit})`;
      t.bit.getBoundingClientRect();
      t.bit.style.transition = '';
      t.el.classList.add('np-load');
    }
    put(t);
  }

  function draw() {
    const n = belly.length, asleep = tabs.length - n, s = gut.slots[n - 1][2];
    for (const t of tabs) {
      t.el.classList.toggle('np-zz', !t.awake);
      if (t === current) t.el.setAttribute('aria-current', 'true'); else t.el.removeAttribute('aria-current');
      const sr = ', ' + (t.awake ? stays[t.i] || 'awake' : 'asleep');
      if (t.sr.textContent !== sr) t.sr.textContent = sr;
    }
    $('belly').style.transform = `translate(${gut.ax * (1 - s)}px,0) scale(${s})`;
    $('bits').style.transform = `translate(${gut.ax + (gut.c[0] - gut.ax) * s}px,${gut.c[1] * s}px)`;
    root.classList.toggle('np-light', n <= 6);
    root.classList.toggle('np-calm', n <= 3);
    root.classList.toggle('np-late', !crowded);
    spin?.updatePlaybackRate(n <= 3 ? 0 : n / 47);

    const count = `${n} tabs awake${asleep ? `, ${asleep} asleep` : ''}.`, mood = moods.find(m => n >= m[0])[1];
    $('count').textContent = count;
    $('mood').textContent = mood;
    $('note').textContent = note;
    $('go-t').textContent = crowded ? 'Wait 5 minutes' : 'Wake everything up';
    const rest = tabs.slice(SHOWN), up = rest.filter(t => t.awake).length;
    $('more').textContent = `and ${rest.length} more, ${up === rest.length ? 'all awake' : up ? up + ' still awake' : 'all asleep'}`;
    clearTimeout(live);                               // speak once things settle
    live = setTimeout(() => { if (!queue.length) $('live').textContent = `${count} ${mood} ${note}`; }, 350);
  }

  // One queue, one timer: a new press replaces whatever was running.
  function run(list, step, gap) {
    clearInterval(timer);
    queue = list;
    if (still.matches) { queue.splice(0).forEach(step); trim(); return draw(); }
    timer = setInterval(() => {
      const t = queue.shift();
      if (t) step(t);
      if (!queue.length) { clearInterval(timer); trim(); }
      draw();
    }, gap);
    draw();
  }

  function trim() {
    if (crowded) return;
    let gone;
    while (used.filter(t => !stays[t.i]).length > LIMIT) nap(gone = used.find(t => !stays[t.i]));
    return gone;
  }

  function pick(t) {
    const slept = !t.awake;
    wake(t);
    current = t;
    used = used.filter(u => u !== t).concat(t);
    queue = queue.filter(q => q !== t);
    const gone = queue.length ? null : trim();
    if (slept) note = `“${t.title}” loaded again.` + (gone ? ` Only ${LIMIT} can stay up, so “${gone.title}” dozed off.` : '');
    else if (stays[t.i]) note = t.i === MUSIC ? 'This one is playing music, so it never naps.' : 'You typed something here, so it never naps.';
    rove(t);
    draw();
  }

  $('go').addEventListener('click', () => {
    crowded = !crowded;
    if (crowded) {
      note = 'All of them, for no reason, like before.';
      run(tabs.filter(t => !t.awake), wake, 14);
    } else {
      used = [current];
      note = 'The music and the essay refused to sleep. Click a tab to wake it.';
      run(tabs.filter(t => t.awake && t !== current && !stays[t.i]), nap, 35);
    }
  });

  // Toolbar: one tab stop, arrows move.
  let stop;
  function rove(t) { if (stop) stop.el.tabIndex = -1; stop = t; t.el.tabIndex = 0; }
  const find = e => tabs.find(t => t.el === e.target.closest('.np-tab'));
  $('tabs').addEventListener('click', e => { const t = find(e); if (t) pick(t); });
  $('tabs').addEventListener('animationend', e => e.target.classList.remove('np-load'));
  $('tabs').addEventListener('focusin', e => { const t = find(e); if (t) rove(t); });
  $('tabs').addEventListener('keydown', e => {
    if (e.ctrlKey || e.metaKey || e.altKey) return;
    const seen = tabs.filter(t => t.el.offsetWidth), at = seen.indexOf(stop), n = seen.length;
    const mid = t => t.el.offsetLeft + t.el.offsetWidth / 2;
    const row = dir => {
      const rows = [...new Set(seen.map(t => t.el.offsetTop))], y = rows[rows.indexOf(stop.el.offsetTop) + dir];
      return seen.filter(t => t.el.offsetTop === y).sort((a, b) => Math.abs(mid(a) - mid(stop)) - Math.abs(mid(b) - mid(stop)))[0];
    };
    const to = { ArrowRight: () => seen[(at + 1) % n], ArrowLeft: () => seen[(at - 1 + n) % n], ArrowDown: () => row(1), ArrowUp: () => row(-1),
      Home: () => seen[0], End: () => seen[n - 1] }[e.key];
    if (!to) return;
    e.preventDefault();
    to()?.el.focus();
  });

  const blades = $('blades');
  let spin = null, seen = true;
  function fan() {
    if (still.matches) { spin?.cancel(); spin = null; return; }
    spin ||= blades.animate([{ transform: 'none' }, { transform: 'rotate(360deg)' }], { duration: 420, iterations: Infinity });
    seen ? spin.play() : spin.pause();
  }
  new IntersectionObserver(([e]) => { seen = e.isIntersecting; root.classList.toggle('np-off', !seen); fan(); }).observe(root);

  function fit() {
    gut = guts[phone.matches ? 1 : 0];
    $('gut').setAttribute('viewBox', `0 0 ${gut.box}`);
    root.style.setProperty('--np-w', gut.wall);
    root.querySelectorAll('[data-np]').forEach(p => p.setAttribute('d', gut[p.dataset.np]));
    $('free').setAttribute('x', gut.free[0]); $('free').setAttribute('y', gut.free[1]);
    tabs.forEach(t => { t.at = [0, 0]; put(t); });
    if (phone.matches && tabs.indexOf(stop) >= SHOWN) rove(tabs[0]);
    draw();
  }
  phone.addEventListener('change', fit);
  still.addEventListener('change', () => { fan(); draw(); });
  rove(current);
  fan();
  fit();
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
