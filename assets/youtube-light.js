// Light YouTube: YouTube changes pages without loading them, which would keep
// its whole site in memory. This makes a click on a video a normal page load,
// which the browser then swaps for the small player. See `light_video` in core.rs.
(() => {
  if (!/^(www\.|m\.)?youtube\.com$/.test(location.hostname)) return;
  addEventListener('click', e => {
    if (globalThis.peakFullYouTube || e.button !== 0 || e.metaKey || e.ctrlKey || e.shiftKey || e.altKey) return;
    const a = e.composedPath().find(n => n instanceof Element && n.matches('a[href]'));
    if (!a) return;
    const u = new URL(a.href, location.href);
    if (!/(^|\.)youtube\.com$/.test(u.hostname) || !(u.pathname === '/watch' && u.searchParams.get('v') || /^\/(shorts|live)\/[\w-]{11}/.test(u.pathname))) return;
    // Links inside a page that is already playing this video, such as 1:23.
    if (location.pathname === '/watch' && new URLSearchParams(location.search).get('v') === u.searchParams.get('v')) return;
    e.preventDefault();
    e.stopImmediatePropagation();
    location.assign(u.href);
  }, true);
})();
