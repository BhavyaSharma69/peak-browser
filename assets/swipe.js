// Two-finger swipes that know what a page is. From a list, such as search
// results, you open one item and swipe on to the next. Lists also swipe to their
// next page. A label shows what will happen before it does.
(() => {
  const say = m => { try { webkit.messageHandlers.peak.postMessage(m); } catch {} };
  const host = location.hostname.replace(/^www\./, '');
  // Where items are, on sites whose lists are known: [site, its items, the link in
  // one, a word for it, what its address looks like, and that of the list]
  const lists = [
    [/^google\.[a-z.]+$/, '#rso h3, #search h3', null, 'result'],
    [/^scholar\.google\./, '.gs_rt', 'a', 'paper'],
    [/(^|\.)bing\.com$/, '#b_results > li.b_algo', 'h2 a', 'result'],
    [/(^|\.)duckduckgo\.com$/, 'article[data-testid=result], .result', 'a[data-testid=result-title-a], a.result__a', 'result'],
    [/^search\.brave\.com$/, '.snippet[data-type=web]', 'a:not(.deep-link)', 'result'],
    [/(^|\.)reddit\.com$/, 'shreddit-post, .thing.link', 'a[slot=full-post-link], a[slot=title], a.title', 'post'],
    [/^news\.ycombinator\.com$/, '.titleline', 'a', 'story'],
    [/(^|\.)amazon\.[a-z.]+$/, '[data-component-type=s-search-result]', 'a[href*="/dp/"]', 'product'],
    [/(^|\.)flipkart\.com$/, 'div[data-id]', 'a[href*="/p/"]', 'product'],
    [/(^|\.)arxiv\.org$/, 'dl#articles > dt, li.arxiv-result', 'a[title=Abstract], .list-title a', 'paper'],
    [/(^|\.)(stackoverflow|stackexchange|superuser|serverfault)\.com$/, '.s-post-summary', '.s-post-summary--content-title a, h3 a', 'question'],
    [/^github\.com$/, 'main a[href*="/issues/"], main a[href*="/pull/"]', null, 'item', /\/(issues|pull)\/\d+$/, /\/(issues|pulls)\/?$/],
  ].find(l => l[0].test(host));
  const id = u => {
    const dp = u.pathname.match(/\/dp\/(\w{10})/);
    if (u.pathname.startsWith('/go/')) return u.href; // Brave keeps the address after the #
    return dp ? dp[1] : u.origin + u.pathname + (u.pathname.length > 14 ? '' : u.search);
  };
  const items = () => {
    if (!lists || lists[5] && !lists[5].test(location.pathname)) return [];
    const seen = new Set(), out = [];
    for (const box of document.querySelectorAll(lists[1])) {
      const a = lists[2] ? box.querySelector(lists[2]) : box.closest('a');
      if (!a || !/^https?:$/.test(a.protocol) || lists[4] && !lists[4].test(a.pathname) || out.length > 99) continue;
      const key = id(a);
      if (!seen.has(key)) { seen.add(key); out.push({ key, url: a.href }); }
    }
    return out;
  };
  // A click on one item tells Peak about the others.
  const clicked = e => {
    if (e.button > 1 || !e.isTrusted) return;
    const a = e.composedPath().find(n => n.tagName === 'A' && n.href);
    if (!a || !/^https?:$/.test(a.protocol)) return;
    const all = items(), key = id(a), at = all.findIndex(i => i.key === key);
    say('trail|' + (at >= 0 && all.length > 1 ? JSON.stringify({ urls: all.map(i => i.url), at, what: lists[3] }) : ''));
  };
  addEventListener('click', clicked, true);
  addEventListener('auxclick', clicked, true);

  // The next page, where a site has one: search pages, articles in parts, docs, comics.
  const nextPage = () => {
    const good = a => a && /^https?:$/.test(a.protocol || new URL(a.href, location).protocol) && new URL(a.href).host === location.host
      && a.href.split('#')[0] !== location.href.split('#')[0] ? a.href : null;
    for (const q of ['#pnnext', 'a.sb_pagN', 'a.morelink', 'a.s-pagination-next', 'a.pagination-next', 'link[rel~=next]', 'a[rel~=next]']) {
      const found = good(document.querySelector(q));
      if (found) return found;
    }
    for (const a of document.links) {
      const t = a.textContent.length < 24 && a.textContent.trim();
      if (t && /^(next( page| chapter| part)?|older posts)\s*[→»›>]*$/i.test(t) && a.getClientRects().length && good(a)) return a.href;
    }
    return null;
  };

  // What moves sideways by itself keeps its swipes: tables, rows of pictures, maps.
  const sideways = e => {
    for (const n of e.composedPath()) {
      if (n === document.body || n === document.documentElement || !n.tagName) continue;
      if (/^(CANVAS|IFRAME|MODEL-VIEWER)$/.test(n.tagName) || n.isContentEditable) return true;
      if (n.scrollWidth > n.clientWidth + 2 && n.clientWidth && /auto|scroll/.test(getComputedStyle(n).overflowX)) return true;
    }
    const r = document.scrollingElement;
    return !!r && r.scrollWidth > innerWidth + 4 && getComputedStyle(r).overflowX !== 'hidden' && getComputedStyle(document.body).overflowX !== 'hidden';
  };

  const FAR = 190;
  let dx = 0, dy = 0, n = 0, mine = null, answer = null, over = false, idle = 0, page = null;
  const root = document.createElement('peak-swipe');
  const shadow = root.attachShadow({ mode: 'closed' });
  const pill = document.createElement('div');
  pill.style.cssText = 'position:fixed;z-index:2147483647;top:50%;padding:11px 18px;border-radius:24px;color:#fff;font:600 15px/1.3 system-ui,sans-serif;box-shadow:0 6px 24px #0005;pointer-events:none;white-space:nowrap;transition:opacity .16s,background-color .12s';
  shadow.append(pill);
  const show = (text, forward, part) => {
    if (!root.isConnected) (document.body || document.documentElement).append(root);
    const arrow = forward ? ' →' : '← ';
    pill.textContent = forward ? text + arrow : arrow + text;
    pill.style.left = forward ? 'auto' : '18px';
    pill.style.right = forward ? '18px' : 'auto';
    pill.style.opacity = Math.min(1, .7 + part);
    pill.style.transform = `translate(${(forward ? 1 : -1) * (1 - part) * 60}px,-50%)`;
    pill.style.backgroundColor = part >= 1 ? '#1f6feb' : '#16202a';
  };
  const hide = () => { pill.style.opacity = 0; setTimeout(() => { if (!n) root.remove(); }, 200); };
  const reset = () => { dx = dy = n = 0; mine = null; over = false; hide(); };

  // Peak's answer: what lies ahead and behind, in words, if anything does.
  globalThis.peakSwipe = a => { answer = a; };

  addEventListener('wheel', e => {
    if (e.deltaMode || e.shiftKey || e.altKey || e.ctrlKey && !e.deltaX) return; // Ctrl and up or down is zoom
    clearTimeout(idle);
    idle = setTimeout(reset, 180); // a swipe ends when nothing comes any more, coasting included
    if (over) return;
    n++;
    dx += e.deltaX;
    dy += Math.abs(e.deltaY);
    if (mine === null) {
      if (Math.abs(dx) + dy < 14) return;
      mine = Math.abs(dx) > dy * 2 && !e.defaultPrevented && !sideways(e);
      if (!mine) { over = true; return; }
      answer = null;
      page = nextPage();
      say('swipe?|' + (items().length > 2 ? 1 : 0));
    }
    if (e.defaultPrevented || dy > Math.abs(dx)) { over = true; hide(); return; }
    if (!answer) return;
    const forward = dx > 0;
    const close = !forward && (e.metaKey || e.ctrlKey) && answer.up && answer.close;
    const text = forward ? answer.next || (answer.own && page && 'Next page') : close ? 'Close and go back' : answer.up;
    if (!text) { hide(); return; }
    const part = Math.min(1, Math.abs(dx) / FAR);
    show(text, forward, part);
    if (part < 1 || n < 4) return;
    over = true;
    if (forward && !answer.next) location.assign(page);
    else say('swipe|' + (forward ? 'next' : close ? 'close' : 'back'));
  }, { passive: true });
  addEventListener('pageshow', reset);

  // On Windows, a video that waits because another one plays. Space swaps them.
  addEventListener('keydown', e => {
    if (!globalThis.peakWaiting || e.code !== 'Space' || e.ctrlKey || e.altKey || e.metaKey || e.repeat) return;
    if (/^(INPUT|TEXTAREA)$/.test(e.target.tagName) || e.target.isContentEditable) return;
    e.preventDefault();
    e.stopImmediatePropagation();
    globalThis.peakWaiting = false;
    say('swipe|play');
  }, true);
})();
