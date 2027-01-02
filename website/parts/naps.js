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
