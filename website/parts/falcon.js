// The falcon: seen from above, head down, with one feather for each of 47 tabs.
// fold(0) is gliding with open wings, fold(1) is the dive.
(() => {
  const host = document.querySelector('.falcon');
  if (!host) return;
  const NS = 'http://www.w3.org/2000/svg';
  const make = (tag, at, into) => { const e = document.createElementNS(NS, tag); for (const k in at) e.setAttribute(k, at[k]); into?.append(e); return e; };
  const mix = (a, b, t) => a + (b - a) * t;
  const titles = ['Untitled document (14)', 'how to start an essay', 'lab report FINAL', 'lab report FINAL 2', 'is 2 am late', 'PDF, page 1 of 412', 'flights I won’t book', 'bus times, missed it', 'recipe I won’t cook', 'what day is it', 'group work (just me)', 'wrong timetable', 'how to read faster', 'notes from week 1', 'week 2 notes (none)', 'panic playlist', 'citation generator', 'how to cite a dream', 'laptop fan loud why', 'laptop fan louder why', 'quiz, closed at 11:59', 'email to professor, draft 9', 'synonyms for very', 'half an essay', 'map of campus, still lost', 'one more episode', 'graph paper to print', 'printer not found', 'why is the printer angry', 'free fonts, 900 of them', 'how to fold a fitted sheet', 'budget (sad)', 'jobs that involve naps', 'course I forgot I took', 'alarm sounds, gentle', 'alarm sounds, not gentle', 'crumbs under space bar', 'deadline countdown', 'used xylophone, cheap', 'zebra facts for a friend', 'Untitled document (15)', 'can you fail gym', 'attendance calculator', '75 percent of 42', 'how long is a semester', 'is water wet pdf', 'the tab you actually need'];
  const svg = make('svg', { viewBox: '-430 -330 860 660', role: 'img', 'aria-label': 'A peregrine falcon from above. Its 47 feathers are open tabs, and they fold away as you scroll.' }, host);
  const defs = make('defs', {}, svg);
  const shade = (id, stops, at = { x1: 0, y1: 0, x2: 0, y2: 1 }) => { const g = make('linearGradient', { id, ...at }, defs); stops.forEach(([o, c]) => make('stop', { offset: o, 'stop-color': c }, g)); };
  shade('fa-vane', [[0, '#6d7f8d'], [.5, '#4b5b68'], [1, '#28323b']]);
  shade('fa-hand', [[0, '#55646f'], [.45, '#323e48'], [1, '#151b20']]);
  shade('fa-arm', [[0, '#7d909e'], [1, '#4a5a67']]);
  shade('fa-body', [[0, '#2c363f'], [.28, '#5d6f7c'], [.7, '#73858f'], [1, '#55656f']]);
  // Head down: everything is drawn flying up and turned round as a whole.
  const bird = make('g', { transform: 'rotate(180)' }, svg);
  const feathers = [];
  const feather = (into, len, wide, tab, hand) => {
    const g = make('g', { class: tab == null ? 'fa-covert' : 'fa-feather' }, into);
    const w = wide / 2, tip = hand ? .78 : .9;
    make('path', { class: 'fa-vane', fill: `url(#fa-${hand ? 'hand' : 'vane'})`, d: `M-2 0C${-w * .8} ${len * .1} ${-w} ${len * .3} ${-w} ${len * .55}C${-w} ${len * tip} ${-w * .5} ${len * .97} 0 ${len}C${w * .7} ${len * .95} ${w * .95} ${len * tip} ${w * .95} ${len * .5}C${w * .9} ${len * .25} ${w * .5} ${len * .08} 2 0Z` }, g);
    let bars = '';
    for (let y = len * .3; y < len * .9; y += 17) bars += `M${-w * .82} ${y}l${w * .7} 5`;
    make('path', { class: 'fa-bar', d: bars }, g);
    make('path', { class: 'fa-quill', d: `M0 4L0 ${len * .93}` }, g);
    return g;
  };
  const tailG = make('g', {}, bird), body = make('g', {}, bird), wings = [-1, 1].map(() => make('g', {}, bird));
  let n = 0;
  const add = (into, side, len, wide, from, to, hand) => {
    const g = feather(into, len, wide, n, hand), t = n++;
    g.dataset.tab = titles[t];
    feathers.push({ g, side, from, to, t });
  };
  // Tail, 7 feathers, from the outside in.
  [3, -3, 2, -2, 1, -1, 0].forEach(i => add(tailG, 1, 158 - Math.abs(i) * 4, 27, { x: i * 5, y: 92, a: -i * 7.5 }, { x: i * 3.2, y: 88, a: -i * 1.2 }));
  wings.forEach((w, k) => {
    const side = k ? 1 : -1;
    // The hand: 10 long feathers, which make the point of the wing.
    for (let i = 0; i < 10; i++) {
      const u = i / 9;
      add(w, side, mix(146, 250, Math.sin(u * 1.5)), mix(40, 30, u), { x: mix(166, 232, u), y: mix(-94, -130, u), a: mix(-14, -60, Math.pow(u, .92)) }, { x: mix(30, 40, u), y: mix(-52, -88, u), a: mix(8, 5.5, u) }, true);
    }
    // The arm: 10 shorter ones, up to the body.
    for (let i = 9; i >= 0; i--) {
      const u = i / 9;
      add(w, side, mix(142, 150, u), 36, { x: mix(38, 158, u), y: mix(-44, -92, u), a: mix(-2, -13, u) }, { x: mix(17, 33, u), y: mix(-44, -66, u), a: mix(3, 6, u) }, false);
    }
  });
  // Small feathers over the joints. These are only the bird, not tabs.
  const small = [];
  wings.forEach((w, k) => {
    const side = k ? 1 : -1;
    for (const [row, len, dy] of [[0, 92, 2], [1, 56, -6]]) for (let i = 12; i >= 0; i--) {
      const u = i / 12;
      small.push({ g: feather(w, len * mix(1, .72, u), 27, null, false), side, from: { x: mix(34, 236, u), y: mix(-58, -140, u) + dy, a: mix(-2, -46, Math.pow(u, 2)) }, to: { x: mix(13, 42, u), y: mix(-58, -100, u) + dy, a: mix(3, 7, u) } });
      small.at(-1).g.classList.add('fa-row' + row);
    }
  });
  const arms = [-1, 1].map(() => make('path', { class: 'fa-arm', fill: 'url(#fa-arm)' }, bird));
  make('path', { fill: 'url(#fa-body)', d: 'M0-178C17-177 29-164 32-146C36-126 47-108 51-82C56-46 50 12 37 58C31 92 20 118 0 122C-20 118-31 92-37 58C-48 8-56-46-51-82C-47-108-36-126-32-146C-29-164-17-177 0-178Z' }, body);
  // Scales on the back.
  let scales = '';
  for (let r = 0; r < 10; r++) for (let c = -3; c <= 3; c++) {
    const y = -92 + r * 20, x = c * 13 + (r % 2 ? 6.5 : 0), half = y < -40 ? 42 : 42 - (y + 40) * .2;
    if (Math.abs(x) < half - 7) scales += `M${x - 6} ${y}q6 9 12 0`;
  }
  make('path', { class: 'fa-scales', d: scales }, body);
  // The head: dark hood, pale cheeks, the dark stripes below the eyes, a hooked beak.
  const head = make('g', { transform: 'translate(0 26) scale(1.16)' }, bird);
  make('path', { fill: '#ddd6c6', d: 'M-31-146C-34-164-26-180-15-188L15-188C26-180 34-164 31-146C20-136-20-136-31-146Z' }, head);
  make('path', { fill: '#10151a', d: 'M0-206C14-204 23-194 25-180C31-172 30-158 24-151C25-162 21-168 18-170C20-152 16-134 0-128C-16-134-20-152-18-170C-21-168-25-162-24-151C-30-158-31-172-25-180C-23-194-14-204 0-206Z' }, head);
  make('path', { fill: '#2a343c', d: 'M0-199C9-197 15-188 15-176C14-158 9-145 0-139C-5-148-7-180 0-199Z' }, head);
  make('path', { fill: '#f4b81c', d: 'M-9-203C-7-211 7-211 9-203C5-198-5-198-9-203Z' }, head);
  make('path', { fill: '#3d4852', d: 'M-7-208C-5-219-2-225 0-227C2-225 5-219 7-208C3-211-3-211-7-208Z' }, head);
  for (const s of [-1, 1]) {
    make('ellipse', { cx: 19.5 * s, cy: -183, rx: 5.4, ry: 6.4, fill: '#f4b81c' }, head);
    make('ellipse', { cx: 20.5 * s, cy: -183.5, rx: 3.7, ry: 4.7, fill: '#07090b' }, head);
    make('circle', { cx: 20 * s - 1, cy: -181, r: 1.1, fill: '#fff' }, head);
  }
  // Three tabs stay awake: the music, the half-written essay and the one in use.
  const awake = new Set(['panic playlist', 'half an essay', 'the tab you actually need']);
  feathers.forEach(f => f.g.classList.toggle('stays', awake.has(f.g.dataset.tab)));
  const put = (f, t) => { f.g.setAttribute('transform', `translate(${(f.side * mix(f.from.x, f.to.x, t)).toFixed(1)} ${mix(f.from.y, f.to.y, t).toFixed(1)})rotate(${(f.side * mix(f.from.a, f.to.a, t)).toFixed(2)})`); };
  const count = () => feathers.filter(f => !f.g.classList.contains('asleep')).length;
  // Outer feathers go first. Each tab falls asleep when its feather has folded halfway.
  const fold = t => {
    for (const f of feathers) {
      const late = (f.t % 20) / 20 * .28, own = Math.min(1, Math.max(0, (t - late) / .72)), ease = own * own * (3 - 2 * own);
      put(f, ease);
      f.g.classList.toggle('asleep', ease > .5 && !f.g.classList.contains('stays'));
    }
    const e = t * t * (3 - 2 * t);
    small.forEach(f => put(f, e));
    arms.forEach((a, k) => {
      const s = k ? 1 : -1, p = (x0, y0, x1, y1) => `${(s * mix(x0, x1, e)).toFixed(1)} ${mix(y0, y1, e).toFixed(1)}`;
      a.setAttribute('d', `M${p(20, -106, 9, -112)}C${p(66, -128, 22, -124)} ${p(112, -158, 38, -122)} ${p(172, -160, 45, -106)}C${p(212, -161, 48, -96)} ${p(238, -148, 48, -84)} ${p(246, -126, 45, -72)}C${p(214, -134, 41, -78)} ${p(182, -128, 38, -76)} ${p(150, -108, 34, -66)}C${p(108, -86, 27, -56)} ${p(66, -62, 20, -50)} ${p(22, -50, 10, -50)}C${p(12, -66, 6, -66)} ${p(12, -90, 6, -96)} ${p(20, -106, 9, -112)}Z`);
    });
  };
  fold(0);
  window.falcon = { host, svg, feathers, fold, count };
})();
