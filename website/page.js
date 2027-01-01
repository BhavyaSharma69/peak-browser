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

  // ---- the door
  const people = [
    ['The one it came with', 'You still have the plastic on your remote.'],
    ['The one everyone has', 'You clap when the plane lands.'],
    ['The one with an AI sidebar', 'It wrote your mum’s birthday message. She knows.'],
    ['The private one', 'You’ve told everyone about it. Very private.'],
    ['No idea, I have 47 tabs open', 'That isn’t research. That’s hoarding.'],
    ['Peak', 'Sorry, didn’t see you there.'],
  ];
  const ask = $('.ask'), verdict = $('.verdict');
  const judge = b => {
    mark($$('button', ask), b, 'aria-checked');
    const [name, line] = people[b.value], ok = name === 'Peak';
    $('span', verdict).textContent = line;
    $('b', verdict).textContent = ok ? 'Go right in.' : 'Not tonight.';
    verdict.classList.toggle('ok', ok);
    verdict.getAnimations({ subtree: true }).forEach(a => { a.cancel(); a.play(); });
  };
  people.forEach(([name], i) => {
    const b = document.createElement('button');
    Object.assign(b, { type: 'button', value: i, textContent: name });
    b.setAttribute('role', 'radio');
    b.addEventListener('click', () => judge(b));
    ask.append(b);
  });
  choose(ask, judge);
  judge(ask.children[1]);

  // ---- lights off: everything is black but a circle around the cursor
  const torch = $('.torch'), dark = $('.dark');
  const switchTo = off => { root.classList.toggle('off', off); torch.setAttribute('aria-pressed', off); torch.textContent = off ? 'Lights on' : 'Lights off'; };
  torch.addEventListener('click', () => switchTo(!root.classList.contains('off')));
  addEventListener('keydown', e => { if (e.key === 'Escape') switchTo(false); });
  addEventListener('pointermove', e => { dark.style.setProperty('--x', e.clientX + 'px'); dark.style.setProperty('--y', e.clientY + 'px'); }, { passive: true });
  addEventListener('scroll', () => $('.laser').style.setProperty('--p', scrollY / Math.max(1, root.scrollHeight - innerHeight)), { passive: true });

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

  // ---- 47 tabs. Touch one and it wakes up. Leave it and it doesn't stay.
  const bars = $('.bars'), awake = $('.awake'), kept = new Set([8, 23, 38]);
  const tabs47 = Array.from({ length: 47 }, (_, i) => { const e = document.createElement('i'); if (kept.has(i)) e.className = 'kept'; bars.append(e); return { e, v: kept.has(i) ? .55 : 0, goal: 0 }; });
  let busy = false, before = 0;
  const settle = now => {
    const dt = Math.min(.05, (now - before) / 1000 || .016); before = now;
    let up = 0, moving = false;
    tabs47.forEach((t, i) => {
      const rest = kept.has(i) ? .55 : 0;
      t.v = t.goal > t.v ? t.v + (t.goal - t.v) * Math.min(1, dt * 16) : Math.max(rest, t.v - dt * .30);
      t.goal = 0;
      if (t.v > .06) up++;
      if (t.v > rest + .001) moving = true;
      t.e.style.setProperty('--v', t.v.toFixed(3));
    });
    awake.textContent = up;
    busy = moving;
    if (moving) requestAnimationFrame(settle);
  };
  const touch = e => {
    const b = bars.getBoundingClientRect(), at = (e.clientX - b.left) / b.width * 47 - .5;
    tabs47.forEach((t, i) => { t.goal = Math.max(t.goal, Math.exp(-((i - at) ** 2) / 5)); });
    if (!busy) { busy = true; before = performance.now(); requestAnimationFrame(settle); }
  };
  bars.addEventListener('pointermove', touch);
  bars.addEventListener('pointerdown', touch);
  tabs47.forEach(t => t.e.style.setProperty('--v', t.v));

  // ---- names get crossed off as you read down the list
  const cross = new IntersectionObserver(es => es.forEach(e => { if (e.isIntersecting) { e.target.classList.add('out'); cross.unobserve(e.target); } }), { rootMargin: '0px 0px -22% 0px' });
  $$('.who').forEach(w => cross.observe(w));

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
  let worn = 'cockpit';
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
  wear($('[value=cockpit]', group));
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
  const replies = { chrome: 'Who?', safari: 'Lovely icon.', edge: 'Nobody typed that on purpose.', firefox: 'Respect.', opera: 'Still going?', brave: 'Are you, though?', peak: 'Present.', hi: 'You’re early.', hello: 'You’re early.', help: 'No.', why: 'Why not.', 'am i cool': 'Download it and we’ll talk.', google: 'Ask it yourself.', penguin: 'He doesn’t work here anymore.', razorbill: 'We don’t talk about him.', falcon: 'Let go in the first round.', love: 'Error 404.', '42': 'You’ve read one book.', 'i love you': 'Get in line.' };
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
