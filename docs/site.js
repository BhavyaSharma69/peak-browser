// Switches the theme of this page and of the browser window in it.
const themes = [
  ['standard', 'Standard', 'Mountains that follow the time of day.'],
  ['basic', 'Basic', 'Flat, grey and perfectly still.'],
  ['antique', 'Antique', 'Paper, ink and a brass orrery.'],
  ['brainfuck', 'Brainfuck', 'A terminal that also runs the programming language.'],
  ['chill', 'Chill', 'A slow sunset by the sea.'],
  ['cool', 'Cool', 'Loud, with memes you can edit.'],
  ['blueprint', 'Blueprint', 'Peak, drawn up by an engineer.'],
  ['cockpit', 'Cockpit', 'Gauges for memory and battery.'],
  ['blackboard', 'Blackboard', 'Chalk, and a new equation each day.'],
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
