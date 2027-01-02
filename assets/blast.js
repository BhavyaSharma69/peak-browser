// A tiny ship over the page. Arrows or WASD fly it, Space shoots, and what it
// hits breaks apart. Nothing is lost: Esc or a reload brings the page back.
(() => {
  if (window !== top) return;
  let end = null;
  globalThis.peakBlast = look => {
    if (end) { end(); return; }
    const C = look || { ship: '#ffb627', fire: '#ff5d3a' };
    const host = document.createElement('div');
    host.style.cssText = 'all:initial;position:fixed;inset:0;z-index:2147483647;pointer-events:none';
    const cv = document.createElement('canvas');
    cv.style.cssText = 'position:absolute;inset:0;width:100%;height:100%';
    host.attachShadow({ mode: 'closed' }).append(cv);
    document.documentElement.append(host);
    const g = cv.getContext('2d'), dpr = Math.min(2, devicePixelRatio || 1);
    let W = 0, H = 0;
    const size = () => { W = innerWidth; H = innerHeight; cv.width = W * dpr; cv.height = H * dpr; };
    size();

    const ship = { x: W / 2, y: H * .7, vx: 0, vy: 0, a: -Math.PI / 2 };
    const keys = new Set(), shots = [], bits = [], gone = [];
    let score = 0, last = performance.now(), ready = 0, frame = 0, hint = 7, scroll = 0, tap = false;

    // Whole things that can be hit: pictures, buttons, lines of text. Never the page itself.
    const SOLID = 'img,svg,video,canvas,button,input,textarea,select,iframe,hr,picture';
    const target = (x, y) => {
      let el = document.elementFromPoint(x, y);
      if (!el || el === document.documentElement || el === document.body) return null;
      const solid = el.closest(SOLID);
      if (solid) el = solid;
      const r = el.getBoundingClientRect();
      if (r.width * r.height > W * H * .3 || r.width < 2) return null;
      // An empty box is only hit when you can see it.
      if (!solid && ![...el.childNodes].some(n => n.nodeType === 3 && n.data.trim())) {
        const c = getComputedStyle(el);
        if (!/url|gradient/.test(c.backgroundImage) && /^rgba\(.*, 0\)$|^transparent$/.test(c.backgroundColor)) return null;
      }
      return el;
    };
    const color = el => {
      const c = getComputedStyle(el), bg = c.backgroundColor;
      return [c.color, /, 0\)$|transparent/.test(bg) ? c.color : bg];
    };
    const spray = (r, colors, n, text) => {
      for (let i = 0; i < n && bits.length < 700; i++) {
        const a = Math.random() * 7, v = 40 + Math.random() * 260;
        bits.push({
          x: r.left + Math.random() * r.width, y: r.top + Math.random() * r.height, vx: Math.cos(a) * v, vy: Math.sin(a) * v - 60,
          a: Math.random() * 7, w: (Math.random() - .5) * 12, s: 3 + Math.random() * 7, t: .8 + Math.random() * 1.1,
          c: colors[i % colors.length], ch: text ? text[i % text.length] : '',
        });
      }
    };
    const hide = el => { gone.push([el, el.style.getPropertyValue('visibility'), el.style.getPropertyPriority('visibility')]); el.style.setProperty('visibility', 'hidden', 'important'); };
    // Long text breaks word by word, so there is always more to shoot.
    const wordAt = (el, x, y) => {
      const range = document.caretRangeFromPoint?.(x, y), node = range?.startContainer;
      if (!node || node.nodeType !== 3 || !el.contains(node) || node.data.trim().length < 40) return null;
      let a = range.startOffset, b = a;
      const s = node.data;
      for (let n = 0; n < 3 && a > 0; n++) a = Math.max(0, s.lastIndexOf(' ', a - 2) + 1);
      for (let n = 0; n < 3 && b < s.length; n++) { const k = s.indexOf(' ', b + 1); b = k < 0 ? s.length : k; }
      if (b <= a || !s.slice(a, b).trim()) return null;
      return [node, a, b];
    };
    const hit = (x, y) => {
      const el = target(x, y);
      if (!el) return false;
      const words = wordAt(el, x, y);
      if (words) {
        const [node, a, b] = words, text = node.data.slice(a, b), range = document.createRange();
        range.setStart(node, a); range.setEnd(node, b);
        const r = range.getBoundingClientRect(), old = node.data;
        if (r.width && r.height && r.height < 200) {
          spray(r, color(el), 16, text.replace(/\s/g, ''));
          // Spaces that are as wide as what was there, so that the rest stays where it is.
          const hole = document.createElement('span');
          range.surroundContents(hole);
          hole.style.setProperty('visibility', 'hidden', 'important');
          gone.push([hole, null, node, old, hole.nextSibling]);
          score += 5;
          return true;
        }
      }
      const r = el.getBoundingClientRect(), text = (el.innerText || '').replace(/\s/g, '').slice(0, 60);
      spray(r, color(el), Math.min(90, 14 + r.width * r.height / 900), text);
      hide(el);
      score += 10 + Math.round(Math.min(90, r.width * r.height / 2000));
      return true;
    };

    const KEY = { ArrowLeft: 'l', KeyA: 'l', ArrowRight: 'r', KeyD: 'r', ArrowUp: 'u', KeyW: 'u', ArrowDown: 'd', KeyS: 'd', Space: 'f' };
    const key = e => {
      if (!e.isTrusted || e.metaKey || e.ctrlKey || e.altKey) return;
      const k = KEY[e.code] || KEY[e.key] || KEY['Key' + e.key.toUpperCase()] || (e.key === ' ' ? 'f' : '');
      if (e.key === 'Escape' && e.type === 'keydown') { stopIt(e); end(); return; }
      if (!k) return;
      stopIt(e);
      if (e.type === 'keydown') { keys.add(k); if (k === 'f' && !e.repeat) tap = true; hint = Math.min(hint, 2); } else keys.delete(k);
    };
    const stopIt = e => { e.preventDefault(); e.stopImmediatePropagation(); };
    const blur = () => keys.clear();

    const step = t => {
      if (keys.has('l')) ship.a -= 4.4 * t;
      if (keys.has('r')) ship.a += 4.4 * t;
      const push = (keys.has('u') ? 520 : 0) - (keys.has('d') ? 260 : 0);
      ship.vx += Math.cos(ship.a) * push * t; ship.vy += Math.sin(ship.a) * push * t;
      const slow = Math.pow(.42, t); ship.vx *= slow; ship.vy *= slow;
      ship.x = (ship.x + ship.vx * t + W) % W; ship.y += ship.vy * t;
      // At the edge of the window the page scrolls, so that you can fly all of it.
      const room = 90;
      if (ship.y < room) scroll = ship.y - room; else if (ship.y > H - room) scroll = ship.y - H + room; else scroll = 0;
      if (scroll) {
        const was = scrollY; scrollBy({ top: scroll, behavior: 'instant' }); const by = scrollY - was;
        ship.y -= by; for (const b of bits) b.y -= by; for (const s of shots) s.y -= by;
      }
      ship.y = Math.min(H - 14, Math.max(14, ship.y));
      ready -= t;
      if ((keys.has('f') || tap) && ready <= 0) {
        tap = false; // a quick tap counts too
        ready = .13;
        shots.push({ x: ship.x + Math.cos(ship.a) * 15, y: ship.y + Math.sin(ship.a) * 15, vx: Math.cos(ship.a) * 820 + ship.vx, vy: Math.sin(ship.a) * 820 + ship.vy, t: 1.3 });
      }
      for (let i = shots.length; i--;) {
        const s = shots[i]; s.t -= t;
        let out = s.t <= 0;
        // Small steps, so a fast shot doesn't jump over a line of text.
        for (let k = 0; k < 3 && !out; k++) { s.x += s.vx * t / 3; s.y += s.vy * t / 3; out = s.x < 0 || s.y < 0 || s.x > W || s.y > H || hit(s.x, s.y); }
        if (out) shots.splice(i, 1);
      }
      for (let i = bits.length; i--;) { const b = bits[i]; b.t -= t; b.x += b.vx * t; b.y += b.vy * t; b.vy += 320 * t; b.a += b.w * t; if (b.t <= 0) bits.splice(i, 1); }
      hint -= t;
    };
    const draw = () => {
      g.setTransform(dpr, 0, 0, dpr, 0, 0); g.clearRect(0, 0, W, H);
      g.textAlign = 'center'; g.textBaseline = 'middle';
      for (const b of bits) {
        g.save(); g.globalAlpha = Math.min(1, b.t * 1.6); g.translate(b.x, b.y); g.rotate(b.a); g.fillStyle = b.c;
        if (b.ch) { g.font = `600 ${9 + b.s}px system-ui`; g.fillText(b.ch, 0, 0); } else g.fillRect(-b.s / 2, -b.s / 2, b.s, b.s * .7);
        g.restore();
      }
      g.lineCap = 'round';
      for (const s of shots) { for (const [c, w] of [['rgba(0,0,0,.5)', 6], [C.fire, 3.2]]) { g.strokeStyle = c; g.lineWidth = w; g.beginPath(); g.moveTo(s.x, s.y); g.lineTo(s.x - s.vx * .016, s.y - s.vy * .016); g.stroke(); } }
      g.save(); g.translate(ship.x, ship.y); g.rotate(ship.a);
      if (keys.has('u')) { g.fillStyle = C.fire; g.beginPath(); g.moveTo(-7, -5); g.lineTo(-15 - Math.random() * 13, 0); g.lineTo(-7, 5); g.fill(); }
      // Dark and light outlines, so it shows on any page.
      g.beginPath(); g.moveTo(17, 0); g.lineTo(-11, -11); g.lineTo(-6, 0); g.lineTo(-11, 11); g.closePath(); g.lineJoin = 'round';
      g.lineWidth = 6; g.strokeStyle = 'rgba(0,0,0,.65)'; g.stroke(); g.lineWidth = 2; g.strokeStyle = '#fff'; g.stroke(); g.fillStyle = C.ship; g.fill();
      g.restore();
      const note = (text, y, px, a) => { g.globalAlpha = a; g.font = `600 ${px}px system-ui,sans-serif`; const w = g.measureText(text).width + 28; g.fillStyle = 'rgba(12,16,22,.86)'; g.beginPath(); g.roundRect ? g.roundRect(W / 2 - w / 2, y - px, w, px * 2, px) : g.rect(W / 2 - w / 2, y - px, w, px * 2); g.fill(); g.fillStyle = '#fff'; g.fillText(text, W / 2, y + 1); g.globalAlpha = 1; };
      if (score) note(String(score), 30, 15, 1);
      if (hint > 0) note('Arrows to fly, Space to shoot, Esc to put it all back', H - 40, 14, Math.min(1, hint));
    };
    const go = now => { const t = Math.min(.033, (now - last) / 1000); last = now; step(t); draw(); frame = requestAnimationFrame(go); };

    const on = [[window, 'keydown', key], [window, 'keyup', key], [window, 'keypress', e => (KEY[e.code] || e.key === ' ') && stopIt(e)], [window, 'blur', blur], [window, 'resize', size]];
    on.forEach(([o, t, f]) => o.addEventListener(t, f, true));
    end = () => {
      cancelAnimationFrame(frame);
      on.forEach(([o, t, f]) => o.removeEventListener(t, f, true));
      host.remove();
      for (const [el, v, p, old, tail] of gone.reverse()) {
        // The page may still hold on to its own piece of text, so that one gets its words back.
        if (v === null) { if (el.isConnected) { el.remove(); tail?.remove(); p.data = old; } }
        else if (v) el.style.setProperty('visibility', v, p); else el.style.removeProperty('visibility');
      }
      end = null;
      globalThis.peakBlasting = false;
    };
    document.activeElement?.blur?.();
    globalThis.peakBlasting = true;
    frame = requestAnimationFrame(go);
  };
})();
