// Tells Peak when a page is ready to be looked at, so that the loading screen
// can go. "Loaded" comes too early on sites that build themselves afterwards,
// so for those this waits for the part you came for.
(() => {
  const host = location.hostname.replace(/^www\./, '');
  const want = [
    [/(^|\.)youtube(-nocookie)?\.com$/, () => location.pathname.startsWith('/embed/')
      ? [...document.querySelectorAll('video')].some(v => v.readyState > 2) || document.querySelector('.ytp-error')
      : document.querySelector('ytd-thumbnail img[src],yt-thumbnail-view-model img[src],ytd-watch-metadata,ytd-channel-renderer,yt-page-header-renderer,ytd-feed-nudge-renderer,ytm-rich-item-renderer img')],
    [/^mail\.google\.com$/, () => document.querySelector('[role=main],input[type=email],form')],
    [/^(x|twitter)\.com$/, () => document.querySelector('article,[role=progressbar]~*,input,[data-testid=loginButton],main [role=heading]')],
    [/(^|\.)reddit\.com$/, () => document.querySelector('shreddit-post,shreddit-app main,.thing,article')],
    [/^instagram\.com$/, () => document.querySelector('article,main img,input')],
    [/^web\.whatsapp\.com$/, () => document.querySelector('#pane-side,canvas,[role=grid]')],
    [/(^|\.)(discord\.com|slack\.com|telegram\.org)$/, () => document.querySelector('nav,main,form,canvas,input')],
    [/^(chatgpt\.com|claude\.ai|gemini\.google\.com)$/, () => document.querySelector('textarea,[contenteditable=true],main form,input')],
    [/(^|\.)netflix\.com$/, () => document.querySelector('.title-card,.profile,form,video,main')],
    [/(^|\.)spotify\.com$/, () => document.querySelector('main section,[role=main],form')],
  ].find(w => w[0].test(host));
  const start = performance.now();
  let done = false, since = 0;
  const say = () => { if (!done) { done = true; try { webkit.messageHandlers.peak.postMessage('ready'); } catch {} } };
  // Pictures you can see at once. The rest may come later.
  const seen = () => [...document.images].every(i => {
    if (i.complete || i.loading === 'lazy') return true;
    const r = i.getBoundingClientRect();
    return r.width < 40 || r.bottom < 0 || r.top > innerHeight || r.right < 0 || r.left > innerWidth;
  });
  const look = () => {
    if (done) return;
    const now = performance.now();
    if (document.readyState === 'complete' && document.body) {
      since ||= now;
      const here = !want || want[1]();
      const late = now - since;
      if (here && (document.fonts.status === 'loaded' && seen() || late > 1500) || late > (want ? 6000 : 2500)) {
        setTimeout(say, 90); // one more moment, so that it is on screen
        return;
      }
    }
    if (now - start < 20000) setTimeout(look, 80);
  };
  look();
  addEventListener('pageshow', e => { if (e.persisted) { done = false; say(); } });
})();
