// The name in black glass. gold-shape.webp says which way each point of the letters faces,
// and this decides what they reflect: a dark room with two gold lines of light and one red one.
(() => {
  const c = document.querySelector('.gold canvas');
  const gl = c?.getContext('webgl', { alpha: false, antialias: false, powerPreference: 'low-power' });
  if (!gl) return;
  const still = matchMedia('(prefers-reduced-motion: reduce)');
  const frag = `precision highp float;
uniform sampler2D s; uniform vec2 r, m; uniform float t, up, tall;
float hash(vec2 p){ return fract(sin(dot(p, vec2(127.1, 311.7))) * 43758.5453); }
float noise(vec2 p){ vec2 i = floor(p), f = fract(p); f = f*f*f*(f*(f*6.-15.)+10.); return mix(mix(hash(i), hash(i+vec2(1,0)), f.x), mix(hash(i+vec2(0,1)), hash(i+vec2(1,1)), f.x), f.y); }
float flow(vec2 p){ return noise(p)*.62 + noise(p*2.03+7.)*.38; }
float lamp(float x, float a, float b, float soft){ return smoothstep(a-soft, a+soft, x) * (1. - smoothstep(b-soft, b+soft, x)); }
vec3 room(vec3 d, vec2 q, float calm){
  float wob = flow(q*1.1 + vec2(t*.045, -t*.03)) - .5;
  float y = d.y + wob*.34, x = d.x + (flow(q*.9 + 31. - t*.035) - .5)*.3;
  vec3 gold = vec3(1.,.70,.27), red = vec3(.95,.03,.07);
  // the room itself: barely there
  vec3 col = vec3(.60,.64,.72)*(.012 + .055*smoothstep(-.1,.95,y)*smoothstep(1.25,.5,y) + .03*lamp(x,.25,.7,.2));
  float a = lamp(y, .54, .61, .03)*calm, b = lamp(y, .295, .32, .02)*calm;
  col += gold*(a*1.15 + b*.5) + vec3(.35,.28,.16)*a*a;
  col += red*lamp(y, -.71, -.60, .035)*mix(.35, 1., calm);
  // your light
  vec2 k = d.xy - m; float l = dot(k,k); col += gold*(exp(-l*46.)*1.5 + exp(-l*7.)*.20);
  return col;
}
// One point of the letters: colour, and how much of it is there.
vec4 metal(vec2 uv){
  if (uv.x < 0. || uv.y < 0. || uv.x > 1. || uv.y > 1.) return vec4(0);
  vec3 k = texture2D(s, uv).rgb; float a = smoothstep(.35, .65, k.b); if (a <= 0.) return vec4(0);
  vec2 q = uv*vec2(1600./620., 1.)*2.2;
  vec2 n = vec2(k.r, 1.-k.g)*2.-1.; n.y += 0.;
  float e = .02; vec2 rip = vec2(flow(q*1.7+vec2(e,0)+t*.05)-flow(q*1.7-vec2(e,0)+t*.05), flow(q*1.7+vec2(0,e)+t*.05)-flow(q*1.7-vec2(0,e)+t*.05))/(2.*e);
  n = clamp(n + rip*.07, -.999, .999); float z = sqrt(max(.0, 1. - dot(n,n))); vec3 N = normalize(vec3(n, z + .02));
  vec3 R = vec3(2.*N.z*N.xy, 2.*N.z*N.z - 1.);
  vec3 col = room(R, q, smoothstep(.16, .5, N.z)); float f = pow(1. - N.z, 4.);
  col += f*vec3(.10,.10,.115)*smoothstep(-.6,.6,N.y); col *= smoothstep(.4, .95, k.b);
  return vec4(col, a);
}
void main(){
  vec2 f = gl_FragCoord.xy / r, uv = vec2(f.x, 1. - f.y);
  float h = r.x/r.y*(620./1600.); // the picture's height on this canvas
  vec2 p = vec2(uv.x, uv.y/h); // in the letters' own space
  float floorY = .752;
  vec3 col = vec3(0);
  if (p.y > floorY) {
    float d = p.y - floorY, w = noise(vec2(p.x*9., d*46. - t*.5))-.5, w2 = noise(vec2(p.x*30., d*120. + t*.8))-.5;
    vec2 q = vec2(p.x + (w*.016 + w2*.005)*(.25+d*2.6), floorY - d*1.18 + w*.02*d);
    vec4 a = metal(q);
    col *= .55; col = mix(col, a.rgb, a.a*.7*exp(-d*7.));
  } else { vec4 a = metal(p); col = mix(col, a.rgb, a.a); }
  // one red line where the floor starts
  col += vec3(.9,.03,.07)*(exp(-abs(p.y-floorY)*1400.)*.8 + exp(-abs(p.y-floorY)*60.)*.10)*smoothstep(.52,.0,abs(uv.x-.5));
  // the lights come on from left to right
  float on = smoothstep(0., .34, up*1.5 - uv.x - .02); col *= mix(.0, 1., on);
  col += (hash(gl_FragCoord.xy + fract(t))-.5)*.008;
  gl_FragColor = vec4(pow(max(col, 0.), vec3(.86)), 1.);
}`;
  const shader = (kind, text) => { const x = gl.createShader(kind); gl.shaderSource(x, text); gl.compileShader(x); gl.attachShader(prog, x); return x; };
  const prog = gl.createProgram();
  shader(gl.VERTEX_SHADER, 'attribute vec2 p; void main(){ gl_Position = vec4(p, 0., 1.); }');
  const fs = shader(gl.FRAGMENT_SHADER, frag);
  gl.linkProgram(prog);
  if (!gl.getProgramParameter(prog, gl.LINK_STATUS)) { console.warn(gl.getShaderInfoLog(fs)); return; }
  gl.useProgram(prog);
  gl.bindBuffer(gl.ARRAY_BUFFER, gl.createBuffer());
  gl.bufferData(gl.ARRAY_BUFFER, new Float32Array([-1, -1, 3, -1, -1, 3]), gl.STATIC_DRAW);
  gl.enableVertexAttribArray(0); gl.bindAttribLocation(prog, 0, 'p'); gl.vertexAttribPointer(gl.getAttribLocation(prog, 'p'), 2, gl.FLOAT, false, 0, 0);
  const at = Object.fromEntries(['r', 'm', 't', 'up'].map(k => [k, gl.getUniformLocation(prog, k)]));
  const mouse = [-.35, .35], aim = [-.35, .35];
  // An old laptop draws fewer points, and fewer still if frames come late.
  let scale = Math.min(devicePixelRatio || 1, 1.25), seen = false, start = 0, last = 0, slow = 0, odd = false;
  const size = () => { const k = Math.min(scale, 1900 / c.clientWidth); c.width = Math.max(1, c.clientWidth * k); c.height = Math.max(1, c.clientHeight * k); gl.viewport(0, 0, c.width, c.height); };
  const paint = (time, up) => { gl.uniform2f(at.r, c.width, c.height); gl.uniform2f(at.m, ...mouse); gl.uniform1f(at.t, time); gl.uniform1f(at.up, up); gl.drawArrays(gl.TRIANGLES, 0, 3); };
  const frame = now => {
    if (!seen || still.matches) { last = 0; return; }
    start ||= now;
    if (last) { slow = slow * .92 + (now - last) * .08; if (slow > 30 && scale > .75 && now - start > 1500) { scale = Math.max(.75, scale * .8); slow = 16; size(); } }
    last = now;
    requestAnimationFrame(frame);
    if (odd = !odd) return; // 30 pictures a second is plenty
    for (const i of [0, 1]) mouse[i] += (aim[i] - mouse[i]) * .11;
    const s = (now - start) / 1000;
    paint(s + 12, Math.min(1, s / 1.5) ** .8);
  };
  const pic = new Image();
  pic.onload = () => {
    gl.bindTexture(gl.TEXTURE_2D, gl.createTexture());
    gl.pixelStorei(gl.UNPACK_COLORSPACE_CONVERSION_WEBGL, gl.NONE);
    gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGB, gl.RGB, gl.UNSIGNED_BYTE, pic);
    for (const k of [gl.TEXTURE_WRAP_S, gl.TEXTURE_WRAP_T]) gl.texParameteri(gl.TEXTURE_2D, k, gl.CLAMP_TO_EDGE);
    for (const k of [gl.TEXTURE_MIN_FILTER, gl.TEXTURE_MAG_FILTER]) gl.texParameteri(gl.TEXTURE_2D, k, gl.LINEAR);
    c.parentNode.classList.add('live');
    new ResizeObserver(() => { size(); if (still.matches) paint(12, 1); }).observe(c);
    new IntersectionObserver(es => { const was = seen; seen = es[0].isIntersecting; if (seen && !was) requestAnimationFrame(frame); }).observe(c);
  };
  pic.src = 'img/gold-shape.webp?0aca9221';
  addEventListener('pointermove', e => { const b = c.getBoundingClientRect(); aim[0] = ((e.clientX - b.left) / b.width * 2 - 1) * .8; aim[1] = Math.max(-1, Math.min(1, (1 - (e.clientY - b.top) / b.height * 2) * .8)); }, { passive: true });
  window.gold = { paint, size, gl };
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
