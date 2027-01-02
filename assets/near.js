// Tells Peak which website the mouse is resting on, so it can connect early.
// Only the name of the server is used, and nothing loads before you click.
(() => {
  if (!/^https?:$/.test(location.protocol)) return;
  let timer = 0, over = null;
  const told = new Map();
  addEventListener('pointerover', e => {
    const a = e.isTrusted && e.target instanceof Element ? e.target.closest('a[href^="http"],a[href^="/"],area[href]') : null;
    if (a === over) return;
    over = a;
    clearTimeout(timer);
    if (!a || a.protocol !== 'https:') return;
    timer = setTimeout(() => {
      const to = a.origin, now = performance.now();
      if (!to || now - (told.get(to) ?? -1e9) < 20000) return;
      told.set(to, now);
      webkit.messageHandlers.peak.postMessage('near|' + to);
    }, 80);
  }, { capture: true, passive: true });
})();
