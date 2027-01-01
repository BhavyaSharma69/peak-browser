// Finds which Google accounts are signed in, so Peak can list them under the
// Gmail tab. Asks Gmail itself for the small inbox feed of account 0, 1, 2…
// until there are no more. The list goes to Peak on this Mac and nowhere else.
(() => {
  if (location.hostname !== 'mail.google.com' || !/^\/mail\//.test(location.pathname)) return;
  addEventListener('load', async () => {
    const found = [];
    for (let n = 0; n < 8; n++) {
      try {
        const r = await fetch(`/mail/u/${n}/feed/atom`, { credentials: 'include' });
        if (!r.ok) break;
        const text = (await r.text()).slice(0, 3000);
        const email = (text.match(/<title>[^<]*?([^\s<>"|]+@[^\s<>"|]+)<\/title>/) || [])[1];
        // Gmail answers with the first account again when there is no such one.
        if (!email || found.some(a => a[1] === email)) break;
        found.push([n, email]);
      } catch { break; }
    }
    if (found.length) webkit.messageHandlers.peak.postMessage('accounts|' + JSON.stringify(found));
  });
})();
