// Says no to cookie pop-ups by pressing their own "reject" button.
// Only the exact buttons of well-known pop-ups are pressed, never by their text.
(() => {
  const NO = ['#onetrust-reject-all-handler', '.onetrust-close-btn-handler.ot-close-link', '#CybotCookiebotDialogBodyButtonDecline',
    '.didomi-continue-without-agreeing', '#didomi-notice-disagree-button', '.cky-btn-reject', '.cmplz-deny',
    '.osano-cm-denyAll', '.osano-cm-deny', '.iubenda-cs-reject-btn', '#truste-consent-required', '.fc-cta-do-not-consent',
    '.cc-deny', '.klaro .cn-decline', '[data-cky-tag="reject-button"]', '#axeptio_btn_dismiss', '.t-declineAllButton',
    '.termly-styles-decline', '[data-tid="banner-decline"]', '#cookiescript_reject', '.qc-cmp2-summary-buttons button[aria-label="DISAGREE"]',
    '#wt-cli-reject-btn', '#cookie_action_close_header_reject', '.sp_choice_type_13'].join();
  let left = 20;
  const look = () => {
    const shadow = document.querySelector('#usercentrics-root')?.shadowRoot;
    const all = [...document.querySelectorAll(NO), shadow?.querySelector('[data-testid="uc-deny-all-button"]')];
    const b = all.find(x => x && x.getClientRects().length && getComputedStyle(x).visibility !== 'hidden');
    if (b) { b.click(); return; }
    if (--left > 0) setTimeout(look, 500);
  };
  if (document.readyState === 'loading') addEventListener('DOMContentLoaded', look); else look();
})();
