// Keyboard mode, for the Brainfuck theme: the web without a mouse.
// f puts letters on every link. Press ? for the rest.
(() => {
  if (!PEAK_KEYS || window !== top || !/^(https?|peak):$/.test(location.protocol)) return;
  // These have keys of their own, which people know by heart.
  if (/(^|\.)youtube(-nocookie)?\.com$|^(mail|docs|sheets|slides|drive|calendar|keep)\.google\.com$|(^|\.)(figma|notion|overleaf|geogebra|desmos|discord|slack|outlook|office|netflix|twitch)\.(com|so|org|tv)$/.test(location.hostname)) return;
  const say = m => webkit.messageHandlers.peak.postMessage('keys|' + m);
  const LETTERS = 'fjdkslaghrueiwo';
  let hints = null, typed = '', behind = false, g = 0, help = null;

  const MARK = 'position:absolute;padding:1px 5px;background:#001a08;color:#37ff7c;border:1px solid #37ff7c;font:700 12px/16px Menlo,Consolas,monospace;text-transform:uppercase;box-shadow:0 1px 5px rgba(0,0,0,.6)';
  const SHEET = 'position:absolute;left:50%;top:50%;transform:translate(-50%,-50%);margin:0;padding:22px 28px;background:#000;color:#37ff7c;border:1px solid #37ff7c;font:14px/1.7 Menlo,Consolas,monospace;box-shadow:0 10px 50px rgba(0,0,0,.6);max-width:92vw;box-sizing:border-box;white-space:pre-wrap';
  const layer = () => {
    const host = document.createElement('div');
    host.style.cssText = 'all:initial;position:fixed;inset:0;z-index:2147483647;pointer-events:none';
    const root = host.attachShadow({ mode: 'closed' });
    // No style sheet, because many sites don't allow one.
    document.documentElement.append(host);
    return [host, root];
  };
  const editing = () => {
    let a = document.activeElement;
    while (a?.shadowRoot?.activeElement) a = a.shadowRoot.activeElement;
    return a && (a.isContentEditable || a.tagName === 'TEXTAREA' || a.tagName === 'SELECT' || a.tagName === 'IFRAME' || a.tagName === 'INPUT' && !/^(button|submit|reset|checkbox|radio|image|file)$/.test(a.type)) ? a : null;
  };
  const close = () => { hints?.host.remove(); hints = null; typed = ''; help?.remove(); help = null; };

  const names = n => {
    // As short as they can be while none begins like another.
    let list = [''], i = 0;
    while (list.length - i < n || list.length === 1) { const p = list[i++]; for (const c of LETTERS) list.push(p + c); }
    return list.slice(i, i + n).map(s => s);
  };
  const show = back => {
    close(); behind = back;
    const seen = new Set(), found = [];
    for (const el of document.querySelectorAll('a[href],button,input:not([type=hidden]),select,textarea,summary,label[for],video,[role=button],[role=link],[role=tab],[role=menuitem],[role=checkbox],[role=option],[onclick],[contenteditable=""],[contenteditable=true]')) {
      if (found.length >= 400) break;
      if (el.disabled) continue;
      const r = [...el.getClientRects()].find(r => r.width > 3 && r.height > 3 && r.bottom > 0 && r.right > 0 && r.top < innerHeight && r.left < innerWidth);
      if (!r) continue;
      const x = Math.min(innerWidth - 2, Math.max(1, r.left + Math.min(r.width / 2, 12))), y = Math.min(innerHeight - 2, Math.max(1, r.top + r.height / 2));
      const on = document.elementFromPoint(x, y);
      // Only what can really be seen there.
      if (on && on !== el && !el.contains(on) && !on.contains(el) && !on.shadowRoot) continue;
      if (getComputedStyle(el).visibility === 'hidden') continue;
      const spot = Math.round(r.left / 6) + ',' + Math.round(r.top / 6);
      if (seen.has(spot)) continue;
      seen.add(spot); found.push([el, r]);
    }
    if (!found.length) return;
    const [host, root] = layer(), marks = names(found.length);
    hints = { host, at: performance.now(), list: found.map(([el, r], i) => {
      const b = document.createElement('b');
      b.style.cssText = MARK;
      b.style.left = Math.max(0, Math.min(innerWidth - 40, r.left - 4)) + 'px'; b.style.top = Math.max(0, Math.min(innerHeight - 20, r.top - 5)) + 'px';
      b.textContent = marks[i]; root.append(b);
      return { el, b, key: marks[i] };
    }) };
  };
  const press = el => {
    if (/^(INPUT|TEXTAREA|SELECT)$/.test(el.tagName) && !/^(button|submit|reset|checkbox|radio|image)$/.test(el.type) || el.isContentEditable) { el.focus(); return; }
    const a = el.closest('a[href]');
    if (behind && a && /^https?:/.test(a.href)) { say('behind|' + a.href); return; }
    el.focus({ preventScroll: true }); el.click();
  };
  const pick = k => {
    typed += k;
    const left = hints.list.filter(h => h.key.startsWith(typed));
    if (!left.length) { close(); return; }
    if (left.length === 1 && left[0].key === typed) { const el = left[0].el; close(); press(el); return; }
    for (const h of hints.list) { const ok = h.key.startsWith(typed); h.b.style.display = ok ? '' : 'none'; if (ok) { const i = document.createElement('i'); i.style.cssText = 'font-style:normal;opacity:.4'; i.textContent = typed; h.b.replaceChildren(i, h.key.slice(typed.length)); } }
  };

  const scroller = () => {
    const ok = e => e && e.scrollHeight > e.clientHeight + 8 && /auto|scroll|overlay/.test(getComputedStyle(e).overflowY);
    const main = document.scrollingElement;
    if (main && main.scrollHeight > main.clientHeight + 8) return main;
    for (let e = document.elementFromPoint(innerWidth / 2, innerHeight / 2); e; e = e.parentElement) if (ok(e)) return e;
    return main;
  };
  const scroll = (by, soft) => scroller()?.scrollBy({ top: by, behavior: soft ? 'smooth' : 'instant' });
  const HELP = `KEYBOARD MODE

f        letters on links, type them to click
F        the same, in a tab behind
j  k     down, up
d  u     half a page down, up
gg  G    top, bottom
H  L     back, forward
J  K     tab to the left, to the right
t  x     new tab, close this one
i        go to the first text box
/        find on this page
r        reload
Esc      leave a text box

Any key closes this.`;
  const DO = {
    f: () => show(false), F: () => show(true), j: () => scroll(90), k: () => scroll(-90), d: () => scroll(innerHeight / 2, true), u: () => scroll(-innerHeight / 2, true),
    G: () => scroll(1e7, true), H: () => history.back(), L: () => history.forward(), r: () => location.reload(),
    J: () => say('left'), K: () => say('right'), t: () => say('new'), x: () => say('close'), '/': () => say('find'),
    i: () => [...document.querySelectorAll('input:not([type=hidden]),textarea,[contenteditable=true]')].find(e => e.getClientRects().length && !e.disabled && !/^(button|submit|reset|checkbox|radio|image|file)$/.test(e.type))?.focus(),
    '?': () => { const [host, root] = layer(), p = document.createElement('pre'); p.style.cssText = SHEET; p.textContent = HELP; root.append(p); help = host; },
  };
  addEventListener('keydown', e => {
    if (!e.isTrusted || e.ctrlKey || e.metaKey || e.altKey || e.isComposing || globalThis.peakBlasting) return;
    const eat = () => { e.preventDefault(); e.stopImmediatePropagation(); };
    if (/^(Shift|CapsLock)$/.test(e.key)) return;
    if (help) { eat(); close(); return; }
    if (hints) { eat(); if (e.key === 'Escape' || e.key === 'Backspace') close(); else if (e.key.length === 1) pick(e.key.toLowerCase()); return; }
    const at = editing();
    if (at) { if (e.key === 'Escape') at.blur(); return; }
    if (e.key === 'g') { eat(); if (performance.now() - g < 700) { scroll(-1e7, true); g = 0; } else g = performance.now(); return; }
    const go = DO[e.key];
    if (go && !(e.repeat && !'jkdu'.includes(e.key))) { eat(); go(); }
  }, true);
  for (const t of ['scroll', 'resize', 'pointerdown', 'blur']) addEventListener(t, () => hints && performance.now() - hints.at > 250 && close(), { capture: true, passive: true });
})();
