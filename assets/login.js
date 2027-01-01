// Notices sign-in forms. Passwords go only to Peak on this Mac, and only after
// you submitted the form yourself. Filling happens only when you ask for it.
(() => {
  if (location.protocol !== 'https:') return;
  const post = m => { try { webkit.messageHandlers.peak.postMessage(m); } catch (e) {} };
  const shown = el => el.getClientRects().length > 0 && !el.disabled && !el.readOnly;
  const secrets = root => [...root.querySelectorAll('input[type=password]')].filter(shown);
  // The box for the name: the last text box before the password.
  const nameBox = pw => {
    const all = [...(pw.form || document).querySelectorAll('input')].filter(i => /^(text|email|tel|)$/.test(i.getAttribute('type') || '') && shown(i));
    const before = all.filter(i => i.compareDocumentPosition(pw) & Node.DOCUMENT_POSITION_FOLLOWING);
    return before.find(i => /user|email|login/i.test(i.autocomplete + i.name + i.id)) || before.pop() || null;
  };

  let told = false;
  const look = () => {
    const has = secrets(document).length > 0;
    if (has !== told) post('loginform|' + ((told = has) ? 1 : 0));
  };
  addEventListener('load', () => { look(); setTimeout(look, 1500); });
  document.addEventListener('focusin', look);

  // Two-step sign-ins ask for the name on an earlier screen.
  let lastName = '';
  document.addEventListener('input', e => {
    const i = e.target;
    if (i instanceof HTMLInputElement && (i.type === 'email' || /username|email/.test(i.autocomplete))) lastName = i.value;
  }, true);

  let sent = '';
  const submitted = () => {
    const pws = secrets(document).filter(p => p.value);
    if (!pws.length) return;
    // With two or three boxes (change or choose a password), the last is the new one.
    const pw = pws[pws.length - 1];
    const msg = JSON.stringify({ user: (nameBox(pws[0])?.value || lastName).slice(0, 200), password: pw.value.slice(0, 500) });
    if (msg !== sent) post('login|' + (sent = msg));
  };
  document.addEventListener('submit', e => { if (e.isTrusted) submitted(); }, true);
  document.addEventListener('keydown', e => { if (e.isTrusted && e.key === 'Enter' && e.target.type === 'password') submitted(); }, true);
  document.addEventListener('click', e => {
    if (e.isTrusted && e.target instanceof Element && e.target.closest('button,input[type=submit],[role=button]')) submitted();
  }, true);

  // `origin` is where the password belongs. If this frame has moved on, do nothing.
  globalThis.peakFill = (origin, user, password) => {
    if (location.origin !== origin) return 'moved';
    const pw = secrets(document)[0];
    const put = (el, v) => {
      el.focus();
      Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, 'value').set.call(el, v);
      el.dispatchEvent(new Event('input', { bubbles: true }));
      el.dispatchEvent(new Event('change', { bubbles: true }));
    };
    const name = pw ? nameBox(pw) : [...document.querySelectorAll('input[type=email],input[autocomplete~=username]')].find(shown);
    if (name && user) put(name, user);
    if (pw) put(pw, password);
    return pw || name ? 'ok' : 'none';
  };
})();
