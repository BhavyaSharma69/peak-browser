/* The climber: follows the scroll down its rope and changes pose by section. */
(() => {
  const line = document.querySelector('.pg-line');
  if (!line) return;
  const climber = line.querySelector('.pg-climber');
  const svg = climber.querySelector('svg');
  const use = svg.querySelector('use');
  const calm = matchMedia('(prefers-reduced-motion: reduce)');
  const root = document.documentElement;
  // How far down the 220-unit drawing the rope reaches, behind the penguin.
  const tie = { abseil: 0, sleep: 0, slide: 104, watch: 0, shades: 0, book: 0 };

  let view = 1, track = 1, width = 54, height = 60, slack = 5;
  let y = null, speed = 0, sway = 0, swaySpeed = 0;
  let lastScroll = scrollY, lastTime = 0, frame = 0, pose = 'abseil';

  const clamp = (v, max) => Math.max(-max, Math.min(max, v));

  function measure() {
    view = innerHeight;
    track = Math.max(1, root.scrollHeight - view);
    width = climber.offsetWidth;
    height = width * 1.1;
    slack = Math.min(14, (line.offsetWidth - width) / 2);
    setTie();
    wake();
  }

  const setTie = () => climber.style.setProperty('--pg-tie', (tie[pose] / 220) * height + 'px');

  function target() {
    const p = Math.max(0, Math.min(1, scrollY / track));
    return Math.min((0.14 + 0.6 * p) * view, view - height - 8);
  }

  // One transform: swing the rope about the top of the window, then go down it.
  function draw() {
    const swing = Math.atan2(sway * slack * 0.5, Math.max(y, 80));
    const tilt = (sway * slack * 0.5) / height;
    climber.style.transform = `rotate(${-swing}rad) translateY(${y}px) rotate(${-tilt}rad)`;
  }

  function step(now) {
    frame = 0;
    const goal = target();
    const dt = Math.min(0.032, (now - lastTime) / 1000 || 0.016);
    const push = clamp((scrollY - lastScroll) / dt / 2600, 1);
    lastTime = now;
    lastScroll = scrollY;
    if (calm.matches || y === null || !line.classList.contains('pg-on')) {
      y = goal;
      speed = sway = swaySpeed = 0;
      draw();
      return;
    }
    for (let i = 0; i < 2; i++) {
      const h = dt / 2;
      speed += ((goal - y) * 130 - speed * 17) * h;
      y += speed * h;
      swaySpeed += ((push - sway) * 46 - swaySpeed * 5) * h;
      sway = clamp(sway + swaySpeed * h, 1);
    }
    const moving = Math.abs(goal - y) + Math.abs(speed) / 20 > 0.2 || Math.abs(sway) + Math.abs(swaySpeed) > 0.02;
    if (moving) frame = requestAnimationFrame(step);
    else { y = goal; speed = sway = swaySpeed = 0; }
    draw();
  }

  function wake() {
    if (frame) return;
    lastTime = performance.now() - 16;
    frame = requestAnimationFrame(step);
  }

  function setPose(next) {
    if (next === 'none') return line.classList.remove('pg-on');
    const seen = line.classList.contains('pg-on');
    line.classList.add('pg-on');
    if (!(next in tie)) next = 'abseil';
    if (next === pose) return;
    pose = next;
    const swap = () => { use.setAttribute('href', '#pg-pose-' + pose); setTie(); };
    if (!seen || calm.matches || !svg.animate) return swap();
    svg.style.transformOrigin = '50% 0';
    svg.animate([{ transform: 'none' }, { transform: 'scale(1.06,.84)' }, { transform: 'none' }], { duration: 120, easing: 'ease-out' });
    setTimeout(swap, 50);
  }

  // The section across the middle of the window sets the pose; the innermost one wins.
  const marks = [...document.querySelectorAll('[data-penguin]')];
  const across = new Set();
  const middle = new IntersectionObserver(list => {
    for (const e of list) across[e.isIntersecting ? 'add' : 'delete'](e.target);
    const now = marks.filter(m => across.has(m)).pop();
    setPose(now ? now.dataset.penguin : 'abseil');
    wake();
  }, { rootMargin: '-50% 0px -50% 0px' });
  marks.forEach(m => middle.observe(m));
  if (!marks.length) setPose('abseil');

  // Pause blinking and breathing for any penguin that is off screen.
  const rest = new IntersectionObserver(list => {
    for (const e of list) e.target.style.setProperty('--pg-play', e.isIntersecting ? 'running' : 'paused');
  });
  document.querySelectorAll('use[href^="#pg-pose-"]').forEach(u => rest.observe(u.closest('svg')));

  addEventListener('scroll', wake, { passive: true });
  addEventListener('resize', measure);
  new ResizeObserver(measure).observe(document.body);
  measure();
})();

(()=>{
const still=matchMedia('(prefers-reduced-motion:reduce)');
/* Pause twinkle and fire when off screen. */
const io=new IntersectionObserver(es=>es.forEach(e=>e.target.classList.toggle('sc-off',!e.isIntersecting)));
document.querySelectorAll('.sc-summit,.sc-camp').forEach(el=>io.observe(el));
/* Far layers lag behind on scroll. The peak never moves, so the perch stays true. */
const hero=document.querySelector('.sc-summit');
if(!hero)return;
const layers=[['.sc-stars',.22],['.sc-moon',.18],['.sc-far',.1],['.sc-left',.05]].map(([s,k])=>[hero.querySelector(s),k]);
let queued=false;
const draw=()=>{queued=false;
  const y=still.matches?0:Math.min(Math.max(0,-hero.getBoundingClientRect().top),hero.offsetHeight);
  layers.forEach(([el,k])=>{el.style.transform=y?`translateY(${(y*k).toFixed(1)}px)`:''});
};
const ask=()=>{if(!queued){queued=true;requestAnimationFrame(draw)}};
addEventListener('scroll',ask,{passive:true});
still.addEventListener('change',ask);
ask();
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
  const tell = () => { const v = sum(field.value); out.textContent = Number.isFinite(v) ? '= ' + Number(v.toPrecision(10)) : field.value.trim() ? 'not a sum yet' : ''; out.classList.toggle('no', !Number.isFinite(v)); };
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
