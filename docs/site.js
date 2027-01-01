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

  // ---- the dive
  const dive = $('.dive'), { host, fold, count } = window.falcon, steps = $$('.step'), wind = $('.wind'), name = $('.tab-name');
  const calm = matchMedia('(prefers-reduced-motion: reduce)');
  for (let i = 0; i < 16; i++) {
    const s = document.createElement('i');
    s.style.cssText = `left:${(i * 61.8) % 100}%;animation-delay:${-(i * .37) % .7}s;animation-duration:${.5 + (i * .23) % .5}s`;
    wind.append(s);
  }
  const span = (x, a, b) => Math.min(1, Math.max(0, (x - a) / (b - a)));
  let due = false;
  const draw = () => {
    due = false;
    if (calm.matches) return;
    const far = dive.offsetHeight - innerHeight, p = span(scrollY, 0, far), drop = span(p, .76, 1);
    fold(span(p, .3, .7));
    const awake = count();
    $$('.count').forEach(c => { c.textContent = awake; });
    const at = p < .1 ? 0 : p < .3 ? 1 : p < .74 ? 2 : 3;
    steps.forEach((s, i) => s.classList.toggle('now', i === at));
    host.style.transform = `translateY(${(drop ** 2.2 * 130).toFixed(2)}vh) scaleY(${1 + drop * .12})`;
    wind.style.opacity = span(p, .6, .8) * (1 - span(p, .94, 1));
  };
  const ask = () => { if (!due) { due = true; requestAnimationFrame(draw); } };
  const still = () => {
    root.classList.toggle('still', calm.matches);
    if (calm.matches) { fold(0); host.style.transform = ''; $$('.count').forEach((c, i) => { c.textContent = i ? 3 : 47; }); } else ask();
  };
  calm.addEventListener('change', still);
  addEventListener('scroll', ask, { passive: true });
  addEventListener('resize', ask);
  still();
  new IntersectionObserver(es => dive.classList.toggle('on', es[0].isIntersecting)).observe(dive);
  // Every feather is somebody's tab.
  const tell47 = e => {
    const f = e.target.closest?.('.fa-feather');
    name.classList.toggle('show', !!f);
    if (!f) return;
    name.textContent = f.dataset.tab;
    name.style.transform = `translate(${Math.min(Math.max(8, e.clientX + 14), innerWidth - name.offsetWidth - 8)}px,${Math.max(8, e.clientY - 44)}px)`;
  };
  dive.addEventListener('pointermove', tell47);
  dive.addEventListener('pointerdown', tell47);
  dive.addEventListener('pointerleave', () => name.classList.remove('show'));
  addEventListener('scroll', () => name.classList.remove('show'), { passive: true });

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
  let worn = 'standard';
  const wear = b => {
    worn = b.value;
    $('.about').textContent = b.title;
    mark($$('button', group), b, 'aria-checked');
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
  new IntersectionObserver((es, o) => { if (es[0].isIntersecting) { near = true; o.disconnect(); load(worn); } }, { rootMargin: '600px' }).observe(view);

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
  const first = $('.dive .btn.' + (win ? 'win' : 'mac')), other = $('.dive .btn.' + (win ? 'mac' : 'win'));
  first.after(other);
  other.classList.add('other');
})();
