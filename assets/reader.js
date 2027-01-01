// Reader mode. Shows the article over the page; run again to close it.
(keep => {
  const HOST = 'peak-reader';
  const open = document.getElementById(HOST);
  if (open && !keep) { open.remove(); document.documentElement.style.overflow = ''; globalThis.peakDark?.(globalThis.peakDarkCfg?.on); return 'off'; }

  const BAD = /comment|sidebar|footer|nav|menu|share|social|promo|related|newsletter|subscribe|cookie|banner|advert|breadcrumb/i;
  const label = el => (typeof el.className === 'string' ? el.className : '') + ' ' + el.id;
  const scores = new Map();
  for (const p of document.querySelectorAll('p,pre,blockquote')) {
    const n = p.textContent.trim().length;
    if (n < 40 || p.closest('nav,footer,aside,form,header')) continue;
    const links = [...p.querySelectorAll('a')].reduce((s, a) => s + a.textContent.length, 0);
    const pts = (1 + Math.min(n / 100, 5)) * (1 - Math.min(links / n, 1));
    let el = p.parentElement;
    for (let w = 1; el && el !== document.documentElement && w > 0.1; el = el.parentElement, w /= 2)
      scores.set(el, (scores.get(el) || 0) + pts * w);
  }
  let best = null, top = 0;
  for (const [el, s] of scores) {
    const v = BAD.test(label(el)) && el !== document.body ? s * 0.3 : s;
    if (v > top) { top = v; best = el; }
  }
  if (!best || best.textContent.trim().length < 400) return 'none';

  // Copy only plain content, so no scripts, styles or event handlers come along.
  const KEEP = new Set('P H2 H3 H4 UL OL LI BLOCKQUOTE PRE CODE A EM STRONG B I SUB SUP BR IMG FIGURE FIGCAPTION TABLE THEAD TBODY TR TD TH DL DT DD HR'.split(' '));
  const SKIP = new Set('SCRIPT STYLE NOSCRIPT IFRAME FORM BUTTON INPUT SELECT TEXTAREA NAV ASIDE FOOTER SVG VIDEO AUDIO CANVAS OBJECT EMBED TEMPLATE'.split(' '));
  const web = u => { try { const x = new URL(u, location.href); return /^https?:$/.test(x.protocol) ? x.href : null; } catch { return null; } };
  const heading = (document.querySelector('article h1,main h1,h1')?.textContent || document.title).trim();
  const copy = (from, to, depth) => {
    for (const n of from.childNodes) {
      if (n.nodeType === 3) { to.append(n.data); continue; }
      if (n.nodeType !== 1 || depth > 60) continue;
      const tag = n.tagName.toUpperCase();
      if (SKIP.has(tag) || n.hidden || n.getAttribute('aria-hidden') === 'true') continue;
      if (!/^(P|LI|A|H2|H3|H4)$/.test(tag) && BAD.test(label(n)) && n.textContent.length < 1500) continue;
      if (tag === 'H1') {
        if (n.textContent.trim() !== heading) { const h = document.createElement('h2'); h.textContent = n.textContent; to.append(h); }
        continue;
      }
      if (!KEEP.has(tag)) { copy(n, to, depth + 1); continue; }
      const el = document.createElement(tag);
      if (tag === 'A') { const h = web(n.getAttribute('href')); if (h) el.href = h; }
      if (tag === 'IMG') {
        const s = web(n.currentSrc || n.src || n.dataset.src);
        if (!s || (n.naturalWidth && n.naturalWidth < 80)) continue;
        el.src = s; el.alt = n.alt; el.loading = 'lazy';
      }
      copy(n, el, depth + 1);
      to.append(el);
    }
  };
  if (keep) {
    // For the offline list: text only, as HTML with none of the page's own code.
    const box = document.createElement('div');
    copy(best, box, 0);
    box.querySelectorAll('img').forEach(i => i.remove());
    return JSON.stringify({ title: heading, html: box.innerHTML.slice(0, 2e6) });
  }
  const host = document.createElement('div');
  host.id = HOST;
  host.style.cssText = 'all:initial;position:fixed;inset:0;z-index:2147483647';
  const root = host.attachShadow({ mode: 'closed' });
  const css = document.createElement('style');
  css.textContent = `
    .r{position:absolute;inset:0;overflow:auto;background:#faf9f5;color:#22261f;font:19px/1.65 Charter,Georgia,serif;-webkit-font-smoothing:antialiased}
    article{max-width:680px;margin:0 auto;padding:56px 24px 96px;overflow-wrap:break-word}
    h1{font-size:34px;line-height:1.2;margin:0 0 8px}h2{font-size:25px;margin:1.6em 0 .5em}h3,h4{font-size:20px;margin:1.5em 0 .4em}
    .s{color:#6b7065;font:14px -apple-system,sans-serif;margin:0 0 32px}a{color:#0b6e63}
    img{max-width:100%;height:auto;border-radius:4px}figure{margin:1.5em 0}figcaption{font-size:15px;color:#6b7065}
    pre{overflow:auto;background:#efede5;padding:14px;border-radius:6px;font:14px/1.5 Menlo,monospace}code{font:.85em Menlo,monospace}
    blockquote{margin:1.2em 0;padding-left:18px;border-left:3px solid #c9ccc0}table{border-collapse:collapse;display:block;overflow:auto;font-size:16px}td,th{border:1px solid #d5d6cb;padding:6px 10px}
    @media(prefers-color-scheme:dark){.r{background:#181c1a;color:#dfe3dc}.s,figcaption{color:#95a09a}a{color:#6fd0c1}pre{background:#232926}td,th{border-color:#3a423e}blockquote{border-color:#3a423e}}`;
  const wrap = document.createElement('div');
  wrap.className = 'r';
  const art = document.createElement('article');
  const h1 = document.createElement('h1');
  h1.textContent = heading;
  const src = document.createElement('p');
  src.className = 's';
  src.textContent = location.hostname.replace(/^www\./, '');
  art.append(h1, src);
  copy(best, art, 0);
  wrap.append(art);
  root.append(css, wrap);
  document.getElementById('peak-dark')?.remove();
  document.documentElement.append(host);
  document.documentElement.style.overflow = 'hidden';
  return 'on';
})(globalThis.peakKeep);
