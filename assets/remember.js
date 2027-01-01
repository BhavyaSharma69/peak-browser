// Gives Peak the words of a page you read, for searching later. Skips pages
// with a password box. Peak leaves out mail, banks and private tabs.
(() => {
  if (window !== top || !/^https?:$/.test(location.protocol)) return;
  addEventListener('load', () => setTimeout(() => {
    if (document.querySelector('input[type=password]')) return;
    const main = document.querySelector('article') || document.querySelector('main,[role=main]') || document.body;
    const text = (main?.innerText || '').replace(/\s+/g, ' ').trim().slice(0, 6000);
    if (text.length > 200) webkit.messageHandlers.peak.postMessage('read|' + text);
  }, 4000));
})();
