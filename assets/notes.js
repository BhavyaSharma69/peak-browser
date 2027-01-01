// Highlights with notes. A highlight is found again by its words and what
// stands around them, so it survives small changes to the page.
(() => {
  if (window !== top || !/^https?:$/.test(location.protocol)) return;
  const post = m => webkit.messageHandlers.peak.postMessage(m);
  const SKIP = /^(SCRIPT|STYLE|NOSCRIPT|TEXTAREA|SELECT|OPTION|TITLE)$/;
  const nodes = () => {
    const w = document.createTreeWalker(document.body, NodeFilter.SHOW_TEXT, { acceptNode: n => SKIP.test(n.parentElement?.tagName) ? 2 : 1 });
    const list = [];
    for (let n, at = 0; (n = w.nextNode()); at += n.length) list.push({ n, at });
    return list;
  };
  const mark = (id, list, from, to, note) => {
    for (const { n, at } of list) {
      const a = Math.max(from - at, 0), b = Math.min(to - at, n.length);
      if (a >= b || !n.data.slice(a, b).trim()) continue;
      const r = document.createRange();
      r.setStart(n, a); r.setEnd(n, b);
      const m = document.createElement('mark');
      m.dataset.peak = id;
      m.style.cssText = 'background:#ffe27a!important;color:#1d1a10!important;border-radius:2px;cursor:pointer;' + (note ? 'border-bottom:2px solid #c98a00' : '');
      r.surroundContents(m);
    }
  };
  const find = (text, k) => {
    let best = -1, top = -1;
    for (let i = text.indexOf(k.quote); i >= 0; i = text.indexOf(k.quote, i + 1)) {
      let s = 0;
      while (s < k.before.length && text[i - 1 - s] === k.before[k.before.length - 1 - s]) s++;
      let e = 0;
      while (e < k.after.length && text[i + k.quote.length + e] === k.after[e]) e++;
      if (s + e > top) { top = s + e; best = i; }
    }
    return best;
  };
  const notes = new Map();
  globalThis.peakMarks = all => {
    for (const k of all) {
      if (notes.has(k.id)) continue;
      const list = nodes(), i = find(list.map(x => x.n.data).join(''), k);
      if (i >= 0) { notes.set(k.id, k.note); mark(k.id, list, i, i + k.quote.length, k.note); }
    }
  };
  globalThis.peakMark = id => {
    const sel = getSelection();
    if (!sel.rangeCount || sel.isCollapsed) return 'none';
    const r = sel.getRangeAt(0), list = nodes();
    const inside = list.filter(x => r.intersectsNode(x.n));
    if (!inside.length) return 'none';
    const first = inside[0], last = inside[inside.length - 1];
    let from = first.at + (first.n === r.startContainer ? r.startOffset : 0);
    let to = last.at + (last.n === r.endContainer ? r.endOffset : last.n.length);
    const text = list.map(x => x.n.data).join('');
    while (from < to && /\s/.test(text[from])) from++;
    while (to > from && /\s/.test(text[to - 1])) to--;
    if (to - from < 1 || to - from > 5000) return 'none';
    const k = { id, quote: text.slice(from, to), before: text.slice(Math.max(0, from - 40), from), after: text.slice(to, to + 40), note: '' };
    sel.removeAllRanges();
    notes.set(id, '');
    mark(id, list, from, to, '');
    post('mark|' + JSON.stringify(k));
    return 'ok';
  };
  // Click a highlight to write a note or remove it.
  let card = null;
  const close = () => { card?.remove(); card = null; };
  document.addEventListener('click', e => {
    if (card && e.composedPath().includes(card)) return;
    close();
    const m = e.target instanceof Element && e.target.closest('mark[data-peak]');
    if (!m || m.closest('a')) return;
    const id = Number(m.dataset.peak), box = m.getBoundingClientRect();
    card = document.createElement('div');
    card.style.cssText = `all:initial;position:absolute;z-index:2147483646;left:${Math.max(8, Math.min(box.left, innerWidth - 276)) + scrollX}px;top:${box.bottom + 8 + scrollY}px`;
    const root = card.attachShadow({ mode: 'closed' });
    root.innerHTML = `<style>div{width:260px;box-sizing:border-box;padding:10px;border-radius:12px;background:#fff;color:#17222d;box-shadow:0 8px 28px rgba(8,18,30,.28);font:13px -apple-system,sans-serif}
      textarea{width:100%;box-sizing:border-box;height:72px;border:1px solid #dbe3ea;border-radius:8px;padding:8px;font:inherit;resize:vertical;background:#fff;color:#17222d}
      p{display:flex;justify-content:space-between;margin:8px 0 0}button{font:600 12px -apple-system,sans-serif;border:0;border-radius:8px;padding:6px 12px;cursor:pointer;background:#2468a8;color:#fff}button.x{background:#e6edf3;color:#9b2c2c}</style>
      <div><textarea placeholder="Your note" aria-label="Your note"></textarea><p><button class=x>Remove</button><button class=ok>Save</button></p></div>`;
    const t = root.querySelector('textarea');
    t.value = notes.get(id) || '';
    root.querySelector('.ok').onclick = () => { notes.set(id, t.value); post(`markset|${id}|${t.value.slice(0, 5000)}`); close(); };
    root.querySelector('.x').onclick = () => {
      for (const x of document.querySelectorAll(`mark[data-peak="${id}"]`)) { const p = x.parentNode; x.replaceWith(...x.childNodes); p.normalize(); }
      notes.delete(id); post(`markdel|${id}`); close();
    };
    document.documentElement.append(card);
    t.focus();
  }, true);
  addEventListener('load', () => post('marks?'));
})();
