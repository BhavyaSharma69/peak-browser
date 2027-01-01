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
