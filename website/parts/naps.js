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
