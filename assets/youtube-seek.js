// Click the YouTube timeline to jump there. On this older WebKit the player can
// miss a plain click, though dragging works. This runs beside the page, in
// Peak's own JavaScript world, and moves the video itself. It looks again a few
// times, because the player can also jump and then go back.
(() => {
  if (!/^(www\.|m\.)?youtube(-nocookie)?\.com$/.test(location.hostname)) return;
  const post = m => { try { webkit.messageHandlers.peak.postMessage(m); } catch {} };
  const heard = [];
  let from = null, done = { t: -1e9, x: 0 }, job = 0;

  const biggest = root => [...root.querySelectorAll('video')].sort((a, b) => b.clientWidth * b.clientHeight - a.clientWidth * a.clientHeight)[0];
  const name = n => n.localName + '.' + String(n.getAttribute('class') || '').trim().split(/\s+/).slice(0, 4).join('.') + (n.getAttribute('role') ? `[${n.getAttribute('role')}]` : '');
  const path = e => e.composedPath().filter(n => n instanceof Element);

  // The timeline under the pointer, whatever YouTube calls it this year.
  const find = e => {
    const way = path(e);
    if (way.some(n => n.matches('button,a[href],input,.ytp-volume-area'))) return null;
    const roots = [document, ...way.map(n => n.shadowRoot).filter(Boolean), ...way.map(n => n.getRootNode()).filter(r => r instanceof ShadowRoot)];
    for (const root of roots)
      for (const bar of root.querySelectorAll('.ytp-progress-bar,[role=slider],[class*="progress-bar" i],[class*="ProgressBar"]')) {
        const r = bar.getBoundingClientRect();
        if (bar.closest('.ytp-volume-area') || r.width < 120 || r.height > 60) continue;
        // You can click a little above and below the line that you see.
        if (e.clientX < r.left - 2 || e.clientX > r.right + 2 || e.clientY < r.top - 12 || e.clientY > r.bottom + 10) continue;
        const player = bar.closest('.html5-video-player');
        if (player && player.classList.contains('ytp-autohide') && !way.includes(bar)) continue;
        const video = (player && biggest(player)) || biggest(document);
        if (video) return { video, r, bar, player };
      }
    return null;
  };

  const seek = (f, x) => {
    const { video, r, bar, player } = f, length = video.duration;
    if (!isFinite(length) || length <= 0) return; // live
    // During an ad the line belongs to the ad, and can't be moved.
    const shown = +bar.getAttribute('aria-valuemax');
    if (player && player.classList.contains('ad-showing') && !(shown > 0 && Math.abs(shown - length) < 2)) return;
    const to = Math.max(0, Math.min(0.999, (x - r.left) / r.width)) * length;
    const mine = ++job, start = performance.now(), was = video.currentTime, log = [];
    const there = () => {
      const gone = video.paused ? 0 : (performance.now() - start) / 1000 * (video.playbackRate || 1);
      const off = video.currentTime - to;
      return off > -Math.max(1.5, length * 0.004) && off < gone + Math.max(1.5, length * 0.004);
    };
    for (const wait of [60, 250, 700, 1400])
      setTimeout(() => {
        if (mine !== job) return;
        log.push(Math.round(video.currentTime));
        if (!there()) video.currentTime = to;
      }, wait);
    setTimeout(() => {
      if (mine === job && !there()) post('seekfail|' + JSON.stringify({ was, to, now: video.currentTime, length, log, ready: video.readyState, bar: name(bar), heard: heard.slice(-12) }));
    }, 2600);
  };

  const down = e => {
    heard.push(e.type);
    if (e.button !== 0) return;
    if (from && performance.now() - from.t < 400 && from.x === e.clientX) return; // the same press again
    ++job;
    const f = find(e);
    from = { x: e.clientX, t: performance.now(), f };
  };
  const up = e => {
    heard.push(e.type);
    if (e.button !== 0) return;
    const now = performance.now();
    let a = from;
    from = null;
    if (!a) {
      // Already handled, or a click whose press never reached this page.
      if (e.type !== 'click' || now - done.t < 600) return;
      a = { x: e.clientX, f: find(e) };
    }
    done = { t: now, x: e.clientX };
    if (Math.abs(e.clientX - a.x) > 4) return; // dragging already works
    if (a.f) { seek(a.f, a.x); return; }
    // A click low in the player that hit nothing known. Kept for finding out why.
    const video = biggest(document), v = video && video.getBoundingClientRect();
    const way = path(e);
    if (v && v.height > 150 && e.clientY > v.bottom - 90 && e.clientY <= v.bottom + 20 && !way.some(n => n.matches('button,a[href],input,video')))
      post('seekmiss|' + JSON.stringify({ way: way.slice(0, 9).map(name), y: Math.round(v.bottom - e.clientY), heard: heard.slice(-6) }));
  };
  for (const t of ['pointerdown', 'mousedown']) addEventListener(t, down, true);
  for (const t of ['pointerup', 'mouseup', 'click']) addEventListener(t, up, true);
  addEventListener('keydown', () => { ++job; }, true);
})();
