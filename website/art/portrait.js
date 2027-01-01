// The portrait, in pieces: the eye, the bird, its lower jaw and the inside of its mouth.
const W = 1000, H = 1100, K = 1.8;
const TOP = [-.35, -.93, .1], BACK = [.9, -.42, .02], LOW = [-.75, .62, .1];
// A line of wet, pointed feathers along an edge. Each [x, y, angle in degrees, length, width].
const spike = ([x, y, d, l, w]) => { const a = d * Math.PI / 180, c = Math.cos(a), s = Math.sin(a), px = -s * w / 2, py = c * w / 2, k = .16 * l; return `M${x + px} ${y + py}Q${x + c * l * .5 + px * .8 - s * k} ${y + s * l * .5 + py * .8 + c * k} ${x + c * l} ${y + s * l}Q${x + c * l * .5 - px - s * k * .4} ${y + s * l * .5 - py + c * k * .4} ${x - px} ${y - py}Z`; };
const row = (pts, n, d0, d1, l0, l1, w) => { const o = []; for (let i = 0; i < n; i++) { const t = i / (n - 1) * (pts.length - 1), j = Math.min(pts.length - 2, Math.floor(t)), f = t - j, u = i / (n - 1); o.push([mix(pts[j][0], pts[j + 1][0], f), mix(pts[j][1], pts[j + 1][1], f), mix(d0, d1, u) + (rnd() - .5) * 16, mix(l0, l1, u) * mix(.6, 1.25, rnd()), w * mix(.7, 1.2, rnd())]); } return o; };
const skull = 'M196 300C260 290 312 286 348 282C384 262 420 246 462 238C540 222 640 222 712 254C780 286 822 352 858 430C900 520 952 620 1000 700L1000 1110L560 1110C600 960 560 820 500 716C476 676 452 640 440 600C440 560 436 530 424 500L432 446L330 424L214 404Z';
const chest = 'M468 640C486 700 474 716 500 742C494 762 516 776 528 800C520 822 552 838 562 868C552 890 588 920 594 950C584 976 612 1010 616 1110L372 1110C374 1000 392 900 420 810C438 752 456 700 468 640Z';
const flow = follow([[260, 300, 2], [350, 300, -12], [440, 250, -16], [560, 228, 4], [690, 250, 24], [790, 330, 50], [860, 440, 62], [940, 600, 58], [990, 720, 62], [420, 400, 22], [540, 360, 20], [640, 400, 38], [720, 500, 54], [470, 520, 62], [560, 620, 60], [660, 720, 58], [520, 720, 66], [800, 860, 62], [640, 950, 74]]);
function head() {
  const a = art(W, H, K), { g, form, light, scratch, fill, line } = a;
  const nape = [...row([[640, 236], [760, 300], [850, 420], [960, 620]], 26, 8, 44, 62, 120, 24), ...row([[700, 270], [800, 380], [900, 560]], 16, 20, 48, 70, 120, 26)];
  const throat = row([[432, 520], [446, 600], [474, 690]], 9, 112, 84, 46, 96, 20);
  for (const s of [...nape, ...throat]) fill(spike(s), '#000');
  fill(skull, '#000');
  // Chest: a torn white blade, lit only along one side
  fill(chest, '#000');
  const c = form(chest, [[16, .6], [60, .9]]);
  scratch(c, { n: 60000, len: 44, wide: 1.25, loose: .1, bend: .12, flow: follow([[470, 660, 100], [420, 820, 104], [380, 1050, 94], [520, 820, 74], [590, 1000, 80]]), color: t => warm(t), tone: (x, y, n) => (light(n, [-.95, -.1, .22], 2.3) * 1.35 + .03) * (1 - smooth(850, 1085, y)) });
  const fade = (x, y) => 1 - smooth(780, 1080, y);
  const h = form(skull, [[10, .5], [34, .9], [90, .9]]);
  scratch(h, { n: 70000, len: 34, wide: 1, loose: .07, bend: .1, flow, color: t => cool(t, .95), tone: (x, y, n) => {
    const clump = .55 + .45 * Math.sin(x * .09 + Math.sin(y * .05) * 2.4 + y * .03);
    return ((light(n, TOP, 5) * .75 + light(n, BACK, 4.5) * .95) * clump + light(n, LOW, 6) * .22 + .012) * fade(x, y);
  } });
  // the spikes get their own hard edge light
  for (const s of [...nape, ...throat]) {
    const p = spike(s), q = form(p, [[4, .9]]), an = s[2] * Math.PI / 180, front = s[0] < 500;
    scratch(q, { n: 1100, len: 24, wide: .9, loose: .05, flow: () => an, color: t => cool(t), tone: (x, y, n) => (light(n, front ? [-.8, -.2, .1] : [.5, -.85, .1], 2) * (front ? .5 : .9) + .03) * fade(x, y) });
  }
  // brow: a hard shelf over the eye
  const brow = 'M396 352C430 326 480 302 540 290C574 284 604 290 622 306C596 308 566 318 536 334C500 346 450 360 420 372C410 368 402 362 396 352Z';
  fill(brow, '#000'); const b = form(brow, [[7, .9]]);
  scratch(b, { n: 9000, len: 26, wide: 1.1, loose: .06, flow: follow([[400, 350, -34], [470, 318, -22], [560, 296, -6], [610, 300, 18]]), color: t => cool(t), tone: (x, y, n) => light(n, [-.35, -.93, .08], 3.6) * .9 + .02 });
  // hollow under the eye
  const pit = g.createRadialGradient(470, 378, 4, 470, 378, 90); pit.addColorStop(0, 'rgba(0,0,0,.85)'); pit.addColorStop(1, 'rgba(0,0,0,0)'); g.fillStyle = pit; g.fillRect(360, 343, 240, 120);
  // the white line, as a cut
  g.save(); g.shadowColor = 'rgba(225,238,248,.5)'; g.shadowBlur = 16; fill('M426 366C372 322 300 302 206 304C290 313 352 332 404 364Z', '#f6f4ec'); g.restore();
  for (let i = 0; i < 90; i++) { const t = rnd(), x = mix(240, 420, t), y = mix(308, 347, t * t) + (rnd() - .5) * 6; line(`M${x} ${y}l${16 + rnd() * 10} ${2 + t * 9}`, 'rgba(0,0,0,.4)', .8); }
  upper(a);
  return a.out;
}
// Saw edge between two points.
const saw = (x0, y0, x1, y1, n, d) => { let s = ''; for (let i = 0; i < n; i++) { const a = i / n, b = (i + .62) / n, c = (i + 1) / n; s += `L${mix(x0, x1, a)} ${mix(y0, y1, a)}L${mix(x0, x1, b)} ${mix(y0, y1, b) + d * Math.sin(Math.PI * (.25 + .7 * a))}L${mix(x0, x1, c)} ${mix(y0, y1, c)}`; } return s; };
function upper(a) {
  const { g, form, light, scratch, fill, line } = a;
  const p = 'M236 290C176 276 112 286 72 326C40 360 28 416 34 486C48 454 62 430 88 414' + saw(88, 414, 262, 410, 13, 9) + 'C268 372 262 326 236 290Z';
  fill(p, '#030405'); const f = form(p, [[7, .7], [26, .9]]);
  scratch(f, { n: 26000, len: 20, wide: .9, loose: .04, bend: .06, flow: follow([[60, 400, 100], [90, 320, 130], [150, 290, 96], [150, 380, 92], [240, 350, 86]]), color: t => cool(t), tone: (x, y, n) => light(n, [-.55, -.82, .12], 3.2) * 1.05 + light(n, [.1, 1, .1], 6) * .25 + .015 });
  g.save(); g.clip(new Path2D(p));
  for (const d of ['M206 276C236 318 244 366 236 420', 'M180 274C208 318 216 368 210 420', 'M112 284C140 326 146 372 138 420', 'M88 304C108 340 114 378 108 416']) { line(d, '#000', 7); g.save(); g.translate(-4.4, 0); line(d, 'rgba(205,220,230,.75)', 1.3); g.restore(); }
  fill('M142 270C178 320 184 372 176 424L162 424C170 372 162 322 132 276Z', '#f6f4ec');
  for (let i = 0; i < 130; i++) { const y = mix(276, 420, rnd()), x = mix(140, 170, smooth(270, 360, y)) + (rnd() - .5) * 20; line(`M${x} ${y}l${2 + rnd() * 5} ${8 + rnd() * 12}`, 'rgba(0,0,0,.45)', 1); }
  g.restore();
  // glints: along the ridge, and down the hook
  line('M232 288C176 276 114 286 74 326C44 358 30 412 34 480', 'rgba(235,244,250,.85)', 1.6);
  line('M88 414C64 428 48 452 36 484', 'rgba(235,244,250,.55)', 1.2);
  line('M262 410C330 416 390 428 432 446', 'rgba(190,205,214,.5)', 1.3);
}
function jaw() {
  const a = art(W, H, K), { g, form, light, scratch, fill, line } = a;
  const chin = 'M214 404L432 446L520 470L540 660L452 640C446 580 436 540 410 516C370 492 300 486 220 486Z';
  fill(chin, '#000'); const c = form(chin, [[9, .6], [28, .9]]);
  scratch(c, { n: 26000, len: 30, wide: 1, loose: .07, bend: .1, flow: follow([[250, 450, 10], [340, 470, 16], [420, 520, 50], [450, 600, 76]]), color: t => cool(t, .95), tone: (x, y, n) => light(n, [-.45, .88, .1], 4) * .5 + .012 });
  const p = 'M70 424C78 420 84 418 92 417' + saw(92, 417, 262, 412, 12, -7) + 'C270 440 262 468 240 488C196 500 164 494 138 478C108 462 84 446 70 424Z';
  fill(p, '#030405'); const f = form(p, [[6, .7], [18, .9]]);
  scratch(f, { n: 18000, len: 16, wide: .9, loose: .05, bend: .06, flow: follow([[110, 440, 70], [180, 460, 88], [250, 450, 92]]), color: t => cool(t), tone: (x, y, n) => light(n, [-.55, .82, .12], 3) * .7 + .015 });
  g.save(); g.clip(new Path2D(p));
  for (const d of ['M236 410C240 440 232 468 220 500', 'M210 410C214 440 206 470 196 500', 'M138 410C142 436 140 460 132 486']) { line(d, '#000', 6); g.save(); g.translate(-4, 0); line(d, 'rgba(190,206,216,.6)', 1.2); g.restore(); }
  fill('M176 410C180 440 174 470 164 500L152 500C160 470 164 440 161 410Z', '#f6f4ec'); for (let i = 0; i < 50; i++) line(`M${150 + rnd() * 28} ${412 + rnd() * 80}l${-1 - rnd() * 3} ${7 + rnd() * 9}`, 'rgba(0,0,0,.45)', 1);
  g.restore(); line('M70 424C84 446 108 462 138 478C164 494 196 500 240 488', 'rgba(215,228,236,.55)', 1.3);
  return a.out;
}
// Inside: hot yellow going to black at the back, with the backward spines that real ones have.
function mouth() {
  const a = art(W, H, K), { g, form, light, scratch, fill, line } = a, p = 'M140 412L264 408L434 446L238 522C240 486 222 440 140 412Z';
  const y = g.createRadialGradient(300, 470, 10, 330, 480, 190); y.addColorStop(0, '#ffcf3a'); y.addColorStop(.4, '#f0a205'); y.addColorStop(.75, '#8a4a00'); y.addColorStop(1, '#1c0c00'); fill(p, y);
  const f = form(p, [[12, .9]]);
  scratch(f, { n: 16000, len: 30, loose: .06, flow: follow([[200, 420, 8], [340, 440, 12], [300, 560, -60], [380, 500, -40]]), color: t => rnd() < .45 ? `rgba(255,226,130,${t * .8})` : `rgba(40,16,0,${t * .8})`, tone: () => .55 });
  const throatHole = g.createRadialGradient(392, 468, 2, 392, 468, 66); throatHole.addColorStop(0, '#000'); throatHole.addColorStop(.5, 'rgba(0,0,0,.85)'); throatHole.addColorStop(1, 'rgba(0,0,0,0)'); g.save(); g.clip(new Path2D(p)); g.fillStyle = throatHole; g.fillRect(300, 400, 150, 160); g.restore();
  for (let i = 0; i < 11; i++) { const x = 200 + i * 19, y0 = 410 + Math.max(0, x - 264) * .21; fill(`M${x} ${y0}Q${x + 8} ${y0 + 16} ${x + 20} ${y0 + 34 - i * 1.2}Q${x + 15} ${y0 + 10} ${x + 12} ${y0 + 1}Z`, '#ffe9a0'); line(`M${x} ${y0}Q${x + 8} ${y0 + 16} ${x + 20} ${y0 + 34 - i * 1.2}`, 'rgba(60,26,0,.8)', 1.2); }
  // tongue: thin and pointed
  const t = 'M196 486C250 474 320 458 396 450C356 484 300 504 232 506C222 498 210 492 196 486Z'; fill(t, '#3a1700'); const q = form(t, [[6, .9]]); scratch(q, { n: 4000, len: 20, loose: .05, flow: () => -.2, color: v => `rgba(255,190,70,${v})`, tone: (x, y, n) => light(n, [-.1, -1, .2], 2) });
  return a.out;
}
// Drawn apart from the head, so it can be the first thing you see.
function eye() {
  const a = art(W, H, K), { g, fill, line } = a, p = 'M414 374L516 332C528 348 504 386 456 387C436 387 422 382 414 374Z';
  fill(p, '#000'); g.save(); g.clip(new Path2D(p));
  const i = g.createRadialGradient(472, 364, 3, 472, 362, 38); i.addColorStop(0, '#fff3b0'); i.addColorStop(.35, '#ffc61c'); i.addColorStop(.75, '#c46a00'); i.addColorStop(1, '#2a0f00'); g.beginPath(); g.arc(472, 362, 36, 0, 7); g.fillStyle = i; g.fill();
  for (let k = 0; k < 90; k++) { const r = rnd() * 7, c = Math.cos(r), s = Math.sin(r); line(`M${472 + c * 9} ${362 + s * 9}L${472 + c * 35} ${362 + s * 35}`, rnd() < .5 ? 'rgba(70,24,0,.5)' : 'rgba(255,240,170,.4)', .8); }
  const sh = g.createLinearGradient(458, 350, 467, 372); sh.addColorStop(0, 'rgba(0,0,0,.9)'); sh.addColorStop(1, 'rgba(0,0,0,0)'); g.fillStyle = sh; g.fillRect(400, 325, 140, 70); g.restore();
  line(p, 'rgba(0,0,0,1)', 3); line('M414 374C422 382 436 387 456 387C504 386 528 348 516 332', 'rgba(210,190,140,.5)', 1.3);
  return a.out;
}
