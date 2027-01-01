// Hides page parts you have zapped, and lets you pick new ones.
// peakZapped = { site: [selectors] }
(() => {
  const host = location.hostname.replace(/^www\./, '');
  const list = (globalThis.peakZapped || {})[host] || [];
  const css = s => s === '!scroll' ? 'html,body{overflow:auto!important;position:static!important}' : `${s}{display:none!important}`;
  const hide = s => {
    const el = document.createElement('style');
    el.className = 'peak-zap';
    el.textContent = css(s);
    (document.head || document.documentElement).append(el);
  };
  list.forEach(hide);
  if (window !== top) return;
  globalThis.peakUnzap = () => document.querySelectorAll('.peak-zap').forEach(e => e.remove());

  const name = el => {
    if (el.id && !/\d{3}/.test(el.id) && document.querySelectorAll('#' + CSS.escape(el.id)).length === 1) return '#' + CSS.escape(el.id);
    const cls = [...el.classList].filter(c => !/\d{3}|hover|active|open|show/.test(c)).slice(0, 3).map(c => '.' + CSS.escape(c)).join('');
    return el.tagName.toLowerCase() + cls;
  };
  const selector = el => {
    let s = name(el);
    for (let p = el.parentElement, n = 0; p && p !== document.documentElement && n < 4 && document.querySelectorAll(s).length > 1; p = p.parentElement, n++)
      s = name(p) + '>' + s;
    if (document.querySelectorAll(s).length > 1) {
      const same = [...el.parentElement.children].filter(c => c.tagName === el.tagName);
      s += `:nth-of-type(${same.indexOf(el) + 1})`;
    }
    return s;
  };
  let stop = null;
  globalThis.peakZap = () => {
    if (stop) { stop(); return; }
    const box = document.createElement('div');
    box.style.cssText = 'all:initial;position:fixed;z-index:2147483647;pointer-events:none;border:2px solid #e5484d;background:rgba(229,72,77,.18);border-radius:3px;display:none';
    document.documentElement.append(box);
    let el = null;
    const move = e => {
      const t = document.elementFromPoint(e.clientX, e.clientY);
      if (!t || t === document.body || t === document.documentElement) { el = null; box.style.display = 'none'; return; }
      el = t;
      const r = el.getBoundingClientRect();
      Object.assign(box.style, { display: 'block', left: r.x - 2 + 'px', top: r.y - 2 + 'px', width: r.width + 'px', height: r.height + 'px' });
    };
    const quiet = e => { e.preventDefault(); e.stopImmediatePropagation(); };
    const click = e => {
      quiet(e);
      if (!el) return;
      const found = [selector(el)];
      const locked = [document.body, document.documentElement].some(x => getComputedStyle(x).overflowY === 'hidden');
      if (locked) found.push('!scroll');
      stop();
      for (const s of found) { hide(s); webkit.messageHandlers.peak.postMessage(`zap|${host}|${s}`); }
    };
    const key = e => { if (e.key === 'Escape') { quiet(e); stop(); } };
    const on = [['mousemove', move], ['mousedown', quiet], ['mouseup', quiet], ['click', click], ['keydown', key]];
    on.forEach(([t, f]) => addEventListener(t, f, true));
    stop = () => { on.forEach(([t, f]) => removeEventListener(t, f, true)); box.remove(); stop = null; };
  };
})();
