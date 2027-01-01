// Dark websites without touching each site's settings.
//  1. Sites that follow the system theme go dark by themselves, because Peak is dark.
//  2. Otherwise, switch on the site's own dark theme if it has one of the usual kinds.
//  3. Otherwise, recolour the page.
// peakDarkCfg = { on, skip: [sites], kind: { site: "own" | "theme" | "filter" } }
(() => {
  const cfg = globalThis.peakDarkCfg || { on: false, skip: [], kind: {} };
  const root = document.documentElement;
  const host = location.hostname.replace(/^www\./, '');
  const post = m => { try { webkit.messageHandlers.peak.postMessage(m); } catch (e) {} };
  const html = () => host !== 'youtube-nocookie.com' && /html/.test(document.contentType) && /^https?:$/.test(location.protocol);

  // ---- measuring
  const rgb = s => { const c = (s.match(/[\d.]+/g) || []).map(Number); return c.length < 3 ? null : c; };
  const lum = c => 0.3 * c[0] + 0.59 * c[1] + 0.11 * c[2];
  const solid = el => { const c = rgb(getComputedStyle(el).backgroundColor); return c && (c.length < 4 || c[3] > 0.5) ? lum(c) : null; };
  // Background brightness behind an element, or null over pictures.
  const behind = el => {
    for (; el; el = el.parentElement) {
      if (/^(IMG|VIDEO|CANVAS|IFRAME|OBJECT|EMBED|svg)$/.test(el.tagName)) return null;
      const l = solid(el);
      if (l !== null) return l;
      if (/url\(/.test(getComputedStyle(el).backgroundImage)) return null;
    }
    return /dark/.test(getComputedStyle(document.documentElement).colorScheme) && matchMedia('(prefers-color-scheme:dark)').matches ? 18 : 255;
  };
  const brightness = () => {
    const v = [];
    for (const y of [0.1, 0.3, 0.5, 0.7, 0.9]) for (const x of [0.1, 0.5, 0.9]) {
      const el = document.elementFromPoint(innerWidth * x, innerHeight * y);
      const l = el && behind(el);
      if (l !== null && l !== undefined) v.push(l);
    }
    v.sort((a, b) => a - b);
    return v.length ? v[v.length >> 1] : behind(document.body);
  };
  const readable = () => {
    let good = 0, all = 0;
    for (const el of document.querySelectorAll('h1,h2,h3,p,a,li,span,td')) {
      if (all >= 25) break;
      if (!el.offsetParent || ![...el.childNodes].some(n => n.nodeType === 3 && n.data.trim().length > 2)) continue;
      const bg = behind(el), fg = rgb(getComputedStyle(el).color);
      if (bg === null || !fg) continue;
      all++;
      if (Math.abs(lum(fg) - bg) > 50) good++;
    }
    return !all || good / all > 0.7;
  };

  // ---- the site's own dark theme
  const ATTRS = { 'data-theme': 'dark', 'data-bs-theme': 'dark', 'data-color-mode': 'dark', 'data-dark-theme': 'dark',
    'data-color-scheme': 'dark', 'data-mode': 'dark', theme: 'dark', dark: '' };
  const ADD = ['dark', 'dark-mode', 'dark-theme', 'theme-dark', 'skin-theme-clientpref-night'];
  const DROP = ['light', 'light-mode', 'light-theme', 'theme-light', 'skin-theme-clientpref-day'];
  let undo = null;
  const themeOn = () => {
    if (undo) return;
    const els = [root, document.body].filter(Boolean);
    const old = els.map(el => [el, el.getAttribute('class'), Object.keys(ATTRS).map(k => [k, el.getAttribute(k)])]);
    for (const el of els) {
      el.classList.remove(...DROP);
      el.classList.add(...ADD);
      for (const k in ATTRS) el.setAttribute(k, ATTRS[k]);
    }
    undo = () => {
      for (const [el, cls, attrs] of old) {
        cls === null ? el.removeAttribute('class') : el.setAttribute('class', cls);
        for (const [k, v] of attrs) v === null ? el.removeAttribute(k) : el.setAttribute(k, v);
      }
      undo = null;
    };
  };

  // ---- recolouring
  const style = (id, css) => {
    let s = document.getElementById(id);
    if (!css) { s?.remove(); return; }
    if (!s) { s = document.createElement('style'); s.id = id; (document.head || root).append(s); }
    if (s.textContent !== css) s.textContent = css;
  };
  const FILTER = 'html{filter:invert(.9) hue-rotate(180deg)!important;background-color:#fff!important}' +
    'img,video,canvas,iframe,embed,object,[style*="url("]{filter:invert(1) hue-rotate(180deg)!important}' +
    '[style*="url("] img,[style*="url("] video{filter:none!important}' +
    'html:-webkit-full-screen-ancestor{filter:none!important}video:-webkit-full-screen{filter:none!important}';
  const filtered = () => !!document.getElementById('peak-dark');

  // ---- deciding
  let on = cfg.on && !cfg.skip.includes(host), told = '';
  const tell = kind => { if (kind !== told && window === top) post(`dark|${host}|${told = kind}`); };
  const settle = () => {
    if (!document.body || !html() || document.getElementById('peak-reader')) return;
    style('peak-early', '');
    if (!on) { undo?.(); style('peak-dark', ''); return; }
    // Without this, colours that fade would be measured half way.
    style('peak-still', '*,*::before,*::after{transition:none!important}');
    const limit = 110;
    if (brightness() < limit && readable()) {
      style('peak-dark', '');              // dark by itself, or through its theme
      tell(undo ? 'theme' : 'own');
    } else if (!filtered()) {
      if (undo) undo();
      themeOn();
      if (brightness() < limit && readable()) tell('theme');
      else { undo(); style('peak-dark', FILTER); tell('filter'); }
    }
    style('peak-still', '');
  };
  globalThis.peakDark = v => { on = v && !cfg.skip.includes(host); settle(); };

  if (!on || !html()) return;
  // Start dark straight away, the way that worked last time.
  const kind = cfg.kind[host];
  if (kind === 'filter') style('peak-dark', FILTER);
  else style('peak-early', 'html{background-color:#181c1a!important;color-scheme:dark!important}');
  if (kind === 'theme') themeOn();
  const go = () => { if (on) settle(); };
  if (document.readyState !== 'loading') go(); else addEventListener('DOMContentLoaded', go);
  addEventListener('load', () => { go(); setTimeout(go, 1500); setTimeout(go, 5000); });
})();
