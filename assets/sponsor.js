// Skips sponsor messages inside YouTube videos. Peak looks the times up in
// SponsorBlock, which viewers fill in, and sends them here.
(() => {
  if (!/^(www\.|m\.)?youtube(-nocookie)?\.com$/.test(location.hostname)) return;
  const post = m => webkit.messageHandlers.peak.postMessage(m);
  const now = () => (location.pathname.match(/^\/embed\/([\w-]{11})/) || [])[1] || (location.pathname === '/watch' ? new URLSearchParams(location.search).get('v') : '') || '';
  let id = '', parts = [], skipped = new Set();
  const check = () => { const n = now(); if (n && n !== id) { id = n; parts = []; skipped = new Set(); post('sponsors?|' + n); } };
  globalThis.peakSponsors = (video, list) => { if (video === id) parts = list; };
  document.addEventListener('playing', check, true);
  document.addEventListener('timeupdate', e => {
    const v = e.target;
    if (!(v instanceof HTMLVideoElement)) return;
    check();
    for (const [a, b] of parts) {
      // Once per part, so you can go back and watch it if you want.
      if (v.currentTime >= a && v.currentTime < b - 0.4 && !skipped.has(a)) {
        skipped.add(a);
        v.currentTime = Math.min(b, v.duration || b);
        post('skipped|' + Math.round(b - a));
      }
    }
  }, true);
})();
