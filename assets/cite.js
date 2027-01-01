// Collects what a citation needs from the page's own description of itself.
(() => {
  const meta = (...names) => {
    for (const n of names) {
      const v = document.querySelector(`meta[name="${n}" i],meta[property="${n}" i]`)?.content?.trim();
      if (v) return v;
    }
    return '';
  };
  const all = n => [...document.querySelectorAll(`meta[name="${n}" i]`)].map(m => m.content.trim()).filter(Boolean);
  let ld = {};
  for (const s of document.querySelectorAll('script[type="application/ld+json"]')) {
    try {
      const j = JSON.parse(s.textContent);
      const found = [j, ...(Array.isArray(j) ? j : []), ...(j['@graph'] || [])].find(x => /Article|Posting|Report|WebPage/.test(String(x['@type'])) && (x.headline || x.datePublished));
      if (found) { ld = found; break; }
    } catch (e) {}
  }
  const people = [].concat(ld.author || []).map(a => typeof a === 'string' ? a : a.name).filter(x => typeof x === 'string');
  let authors = all('citation_author');
  if (!authors.length) authors = all('dc.creator');
  if (!authors.length) authors = people;
  if (!authors.length) authors = [meta('author', 'article:author')].filter(a => a && !/^https?:/.test(a));
  return JSON.stringify({
    title: meta('citation_title', 'dc.title') || (typeof ld.headline === 'string' && ld.headline) || meta('og:title') || document.title,
    authors: authors.slice(0, 50),
    date: meta('citation_publication_date', 'citation_date', 'citation_online_date', 'article:published_time', 'dc.date', 'date') || String(ld.datePublished || '') || document.querySelector('time[datetime]')?.getAttribute('datetime') || '',
    site: meta('og:site_name') || location.hostname.replace(/^www\./, ''),
    journal: meta('citation_journal_title', 'citation_conference_title'),
    volume: meta('citation_volume'), issue: meta('citation_issue'),
    first: meta('citation_firstpage'), last: meta('citation_lastpage'),
    doi: meta('citation_doi').replace(/^(doi:|https?:\/\/(dx\.)?doi\.org\/)/i, ''),
    url: document.querySelector('link[rel=canonical]')?.href || location.href,
  });
})();
