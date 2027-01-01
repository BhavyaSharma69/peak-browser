// Runs in every frame, in a private JavaScript world that the page cannot see.
(() => {
  const post = m => { try { webkit.messageHandlers.peak.postMessage(m); } catch (e) {} };
  const id = Math.random().toString(36).slice(2);

  // Tell the browser when sound is playing, so that tab is never put to sleep.
  const media = new Set();
  let last = '', allowed = false;

  // One sound at a time. peakBusy is true while another tab is playing. A page
  // may then only start by itself if you pressed play, or if it was already
  // playing a moment ago, as between two songs.
  let pressed = -1e9, granted = false, stopped = 0, holds = 0;
  for (const ev of ['pointerdown', 'pointerup', 'keydown'])
    addEventListener(ev, e => {
      // Opening a video is not the same as pressing play on it.
      if (e.isTrusted && !(e.target instanceof Element && e.target.closest('a[href]'))) pressed = performance.now();
    }, true);
  const loud = m => !m.muted && m.volume > 0;
  const playing = () => [...media].some(m => !m.paused && !m.ended && !m.error && loud(m));
  const byHand = () => performance.now() - pressed < 2000;
  const mayPlay = () => byHand() || granted && (stopped === 0 || performance.now() - stopped < 30000);
  const hold = m => {
    m.pause();
    // A page that keeps starting again gets silence instead of a fight.
    if (++holds > 15) m.muted = true;
    post('held');
  };
  globalThis.peakHold = () => { for (const m of media) if (!m.paused && loud(m)) hold(m); granted = false; };
  const report = () => {
    const on = [...media].filter(m => !m.paused && !m.ended && !m.error);
    const sound = on.some(m => mute || loud(m));
    const msg = `media|${id}|${on.length ? 1 : 0}|${sound ? 1 : 0}|${sound && allowed ? 1 : 0}`;
    if (msg !== last) post(last = msg);
  };
  for (const ev of ['play', 'playing', 'pause', 'ended', 'emptied', 'error', 'volumechange'])
    document.addEventListener(ev, e => {
      if (!(e.target instanceof HTMLMediaElement)) return;
      media.add(e.target);
      // Long enough to be a song or video, not a click sound.
      if (ev === 'ended' && loud(e.target) && e.target.duration > 20) post('ended');
      if (mute) e.target.muted = true;
      if (ev === 'play' || ev === 'playing' || ev === 'volumechange') {
        const m = e.target;
        if (!m.paused && loud(m) && !mute) {
          allowed = mayPlay();
          if (globalThis.peakBusy && !allowed) { hold(m); return; }
          granted = true;
          stopped = 0;
        }
      } else if (granted && !playing()) stopped = performance.now();
      if (rate !== 1 && (ev === 'play' || ev === 'playing')) e.target.playbackRate = rate;
      report();
    }, true);
  addEventListener('pagehide', () => post(`media|${id}|0|0|0`));

  // Mute this tab.
  let mute = false;
  globalThis.peakMute = v => {
    mute = v;
    for (const m of document.querySelectorAll('video,audio')) { m.muted = v; media.add(m); }
    report();
  };

  // Video speed.
  let rate = 1;
  globalThis.peakSpeed = r => {
    rate = r;
    for (const m of document.querySelectorAll('video,audio')) m.playbackRate = r;
  };

  // Typed text protects a tab from sleeping. Search boxes don't count.
  let dirty = false;
  const searchy = el => el.type === 'search' || el.type === 'password' ||
    /^(searchbox|combobox)$/.test(el.getAttribute('role') || '') || /^(q|query|search.*)$/i.test(el.name || '');
  document.addEventListener('input', e => {
    const el = e.target;
    if (dirty || !e.isTrusted || !(el instanceof Element) || searchy(el)) return;
    if (el.isContentEditable || el.matches('textarea,input:not([type=checkbox]):not([type=radio]):not([type=range])')) {
      dirty = true;
      post('dirty|1');
    }
  }, true);
  document.addEventListener('submit', () => { if (dirty) { dirty = false; post('dirty|0'); } }, true);

  // The site's icon, for its tab.
  if (window === top) addEventListener('load', () => {
    const size = l => parseInt(l.getAttribute('sizes')) || (/apple/.test(l.rel) ? 60 : 16);
    const all = [...document.querySelectorAll('link[rel~="icon"],link[rel="apple-touch-icon"]')]
      .filter(l => l.href && !/svg/.test(l.type + l.href) && !/^data:/.test(l.href));
    // The smallest that is still sharp on a 46 pixel tile.
    all.sort((a, b) => (size(a) < 32) - (size(b) < 32) || size(a) - size(b));
    post('icon|' + (all[0]?.href || new URL('/favicon.ico', location.href).href));
  });
})();
