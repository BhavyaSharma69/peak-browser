// Switches the theme of this page and of the browser window in it.
const themes = [
  ['standard', 'Standard', 'Mountains that follow the time of day. It is night here, always.'],
  ['basic', 'Basic', 'Flat, grey, and does not move. A personality type.'],
  ['antique', 'Antique', 'For browsing memes like it is 1887.'],
  ['brainfuck', 'Brainfuck', 'You will look like you are hacking. You are reading Reddit.'],
  ['chill', 'Chill', 'Breathe. The assignment is due tomorrow, not today.'],
  ['cool', 'Cool', 'Loud. The memes are in a file, so you can replace them when they get cringe.'],
  ['blueprint', 'Blueprint', 'Measure twice, load once.'],
  ['cockpit', 'Cockpit', 'This is your captain speaking. You have too many tabs.'],
  ['blackboard', 'Blackboard', 'A new equation each day. There will be a quiz.'],
];
const group = document.querySelector('.themes');
const page = document.querySelector('.page'), bar = document.querySelector('.bar');
const about = document.querySelector('.about'), view = document.querySelector('.window');

const show = (key, focus) => {
  const [, , text] = themes.find(t => t[0] === key);
  document.documentElement.dataset.theme = key;
  if (!page.src.endsWith(`/${key}.html`)) page.contentWindow.location.replace(new URL(`demo/${key}.html`, location.href));
  bar.src = `demo/${key}.svg`;
  about.textContent = text;
  for (const b of group.children) {
    const on = b.value === key;
    b.setAttribute('aria-checked', on);
    b.tabIndex = on ? 0 : -1;
    if (on && focus) b.focus();
  }
};
for (const [key, name] of themes) {
  const b = document.createElement('button');
  b.type = 'button';
  b.value = key;
  b.setAttribute('role', 'radio');
  const swatch = document.createElement('i');
  swatch.dataset.theme = key;
  b.append(swatch, name);
  b.addEventListener('click', () => show(key));
  group.append(b);
}
group.addEventListener('keydown', e => {
  const by = { ArrowRight: 1, ArrowDown: 1, ArrowLeft: -1, ArrowUp: -1 }[e.key];
  if (!by) return;
  e.preventDefault();
  const at = themes.findIndex(t => t[0] === document.documentElement.dataset.theme);
  show(themes[(at + by + themes.length) % themes.length][0], true);
});
const fit = () => view.style.setProperty('--k', view.clientWidth / 1180);
new ResizeObserver(fit).observe(view);
fit();
show('standard');
