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
  const dive = $('.dive'), { swim } = window.razorbill, steps = $$('.step'), bird = $('.bird'), sea = $('.sea'), name = $('.tab-name');
  const calm = matchMedia('(prefers-reduced-motion: reduce)');
  const span = (x, a, b) => Math.min(1, Math.max(0, (x - a) / (b - a)));
  let due = false;
  const draw = () => {
    due = false;
    if (calm.matches) return;
    const far = dive.offsetHeight - innerHeight, p = span(scrollY, 0, far), up = span(p, .05, .2);
    bird.style.transform = `translateY(${(-up * up * 46).toFixed(2)}vh)`;
    bird.style.opacity = 1 - span(p, .08, .18);
    bird.style.visibility = p > .18 ? 'hidden' : '';
    const awake = swim(span(p, .14, 1));
    sea.style.visibility = p > .12 ? '' : 'hidden';
    $$('.count').forEach(c => { c.textContent = awake; });
    const at = p < .1 ? 0 : p < .4 ? 1 : p < .8 ? 2 : 3;
    steps.forEach((s, i) => s.classList.toggle('now', i === at));
  };
  const ask = () => { if (!due) { due = true; requestAnimationFrame(draw); } };
  const still = () => {
    root.classList.toggle('still', calm.matches);
    if (calm.matches) { swim(.5); bird.style.cssText = sea.style.cssText = ''; $$('.count').forEach((c, i) => { c.textContent = i ? 3 : 47; }); } else ask();
  };
  calm.addEventListener('change', still);
  addEventListener('scroll', ask, { passive: true });
  addEventListener('resize', ask);
  still();
  new IntersectionObserver(es => dive.classList.toggle('on', es[0].isIntersecting)).observe(dive);
  // Every fish is somebody's tab.
  const tell47 = e => {
    const f = e.target.closest?.('.fish');
    name.classList.toggle('show', !!f);
    if (!f) return;
    name.textContent = f.dataset.tab;
    name.style.transform = `translate(${Math.min(Math.max(8, e.clientX + 14), innerWidth - name.offsetWidth - 8)}px,${Math.max(8, e.clientY - 44)}px)`;
  };
  dive.addEventListener('pointermove', tell47);
  dive.addEventListener('pointerdown', tell47);
  dive.addEventListener('pointerleave', () => name.classList.remove('show'));
  addEventListener('scroll', () => name.classList.remove('show'), { passive: true });

  // ---- the bird has opinions
  const lines = ['47 tabs. I only need three.', 'I am not a penguin.', 'I can see your cursor.', 'You left a tab open in March. I remember it.', 'Close the recipe. We both know it’s noodles.', 'The last person who said “penguin” has no tabs now.', 'I can hear your fan from here.', 'Go on. Poke me again.'];
  const says = $('.says');
  let next = 0, shut, hush;
  const speak = () => {
    clearTimeout(shut); clearTimeout(hush);
    says.textContent = lines[next++ % lines.length];
    says.classList.add('on');
    bird.classList.add('open');
    shut = setTimeout(() => bird.classList.remove('open'), 900);
    hush = setTimeout(() => says.classList.remove('on'), 5200);
  };
  $('.poke').addEventListener('click', speak);
  setTimeout(() => { if (!next && scrollY < 80) speak(); }, 3600);
  // The eye follows you.
  const pupil = $('.pupil');
  addEventListener('pointermove', e => {
    const b = bird.getBoundingClientRect(), dx = e.clientX - b.left - b.width * .472, dy = e.clientY - b.top - b.height * .33, far = Math.hypot(dx, dy) || 1, k = Math.min(1, far / 200);
    pupil.style.transform = `translate(${(dx / far * k * b.width * .013).toFixed(1)}px,${(dy / far * k * b.width * .007).toFixed(1)}px)`;
  }, { passive: true });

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
