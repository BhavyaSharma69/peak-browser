// The portrait, in two pieces so the bill can open: the bird, and its lower jaw.
const W = 1000, H = 1100, K = 1.8;
const L = [-.55, -.8, .25], back = [.85, -.5, .05];
const hoodPath = 'M196 262C250 264 300 262 338 246C392 206 462 178 540 184C640 192 704 262 724 360C738 440 748 520 786 604C828 690 900 770 948 880C980 960 990 1040 996 1110L700 1110C760 980 742 850 690 760C640 676 560 622 470 604C430 596 398 600 380 612C388 566 396 520 400 474L386 402L210 372Z';
const breastPath = 'M380 612C398 600 430 596 470 604C560 622 640 676 690 760C742 850 760 980 700 1110L330 1110C296 1000 292 880 322 760C338 700 362 650 380 612Z';
const flowHead = follow([[260, 290, 8], [340, 270, -12], [430, 200, -14], [540, 195, 14], [640, 240, 42], [710, 340, 72], [735, 470, 80], [790, 600, 60], [880, 740, 52], [950, 900, 68], [430, 300, 4], [520, 320, 24], [600, 420, 58], [600, 540, 62], [460, 420, 38], [300, 430, 12], [400, 520, 62], [480, 580, 58], [680, 650, 52], [800, 800, 58], [800, 1000, 74]]);
const flowBreast = follow([[390, 640, 104], [340, 760, 100], [318, 900, 92], [340, 1050, 84], [470, 640, 84], [560, 720, 72], [640, 820, 74], [690, 980, 84], [480, 850, 88], [500, 1040, 88]]);
function head() {
  const a = art(W, H, K), { g, form, light, scratch, fill, line } = a;
  fill(hoodPath, '#000'); fill(breastPath, '#000');
  // Chest
  const b = form(breastPath, [[26, .5], [70, .8], [150, .9]]);
  const fade = (x, y) => 1 - smooth(820, 1090, y);
  scratch(b, { n: 52000, len: 34, wide: 1.25, loose: .2, flow: flowBreast, color: t => warm(t), tone: (x, y, n) => (light(n, [-.85, -.35, .45], 1.9) * 1.25 + .05 - smooth(500, 740, x) * .4) * fade(x, y) });
  scratch(b, { n: 9000, len: 46, wide: 1.5, loose: .26, flow: flowBreast, color: t => `rgba(0,0,0,${.35 * (1 - t * .5)})`, tone: () => .5 });
  // Hood and back: almost nothing but the edge light
  const h = form(hoodPath, [[14, .55], [42, .8], [110, .8]]);
  const dim = (x, y) => (1 - smooth(780, 1090, y));
  scratch(h, { n: 60000, len: 21, wide: 1, flow: flowHead, color: t => cool(t, .9), tone: (x, y, n) => {
    const top = light(n, L, 3.2) * .62, rim = light(n, back, 2.6) * .85, cheek = .1 * Math.exp(-(((x - 520) / 130) ** 2 + ((y - 400) / 110) ** 2));
    return (top + rim + cheek + .035) * dim(x, y);
  } });
  // longer hairs over the nape and crown, which break the outline
  scratch(h, { n: 9000, len: 30, wide: 1.05, clip: false, loose: .1, flow: flowHead, color: t => cool(t, .75), tone: (x, y, n) => x < 360 ? 0 : (light(n, back, 5) + light(n, L, 7) * .5) * dim(x, y) });
  // The line from the eye to the bill
  g.save(); g.shadowColor = 'rgba(220,235,245,.35)'; g.shadowBlur = 14;
  fill('M424 306C372 280 300 268 216 274C216 281 217 284 219 287C300 282 366 292 420 314Z', '#f4f2ea'); g.restore();
  for (let i = 0; i < 170; i++) { const t = rnd(), x = mix(226, 418, t), y = mix(278, 306, t ** 1.7) + (rnd() - .5) * 9; line(`M${x} ${y}l${14 + rnd() * 9} ${1 + t * 7}`, rnd() < .5 ? 'rgba(255,255,255,.8)' : 'rgba(0,0,0,.32)', .8); }
  // Eye
  fill('M424 316C430 296 462 292 476 314C464 336 436 338 424 316Z', '#000');
  g.beginPath(); g.arc(450, 314, 17, 0, 7); g.fillStyle = '#1b0f08'; g.fill();
  const iris = g.createRadialGradient(447, 322, 2, 450, 314, 17); iris.addColorStop(0, '#7a4a22'); iris.addColorStop(.7, '#2e190b'); iris.addColorStop(1, '#000'); g.fillStyle = iris; g.fill();
  g.beginPath(); g.arc(450, 313, 9, 0, 7); g.fillStyle = '#000'; g.fill();
  g.beginPath(); g.ellipse(444, 306, 4.6, 3.4, -.5, 0, 7); g.fillStyle = '#fff'; g.fill();
  line('M420 312C430 292 466 288 480 314', 'rgba(150,168,180,.75)', 1.6); line('M426 322C438 338 464 336 476 320', 'rgba(150,168,180,.35)', 1.2);
  bill(a, 'M210 262C170 250 126 258 98 292C78 318 70 352 76 392C84 394 90 388 96 378C140 368 190 366 244 374C246 336 234 296 210 262Z', 'top');
  // edge of the mouth, back to the gape
  line('M96 378C160 366 260 372 374 398', 'rgba(170,186,196,.5)', 1.5);
  return a.out;
}
function bill({ g, form, light, scratch, fill, line }, path, part) {
  fill(path, '#040506');
  const f = form(path, [[8, .6], [24, .9]]), P = new Path2D(path), up = part === 'top';
  scratch(f, { n: 15000, len: 15, wide: .9, loose: .07, bend: .1, flow: up ? follow([[90, 330, 98], [150, 290, 82], [210, 310, 84]]) : follow([[120, 410, 84], [200, 430, 88]]), color: t => cool(t, .95), tone: (x, y, n) => light(n, up ? [-.5, -.85, .3] : [-.8, .1, .3], 2.4) * (up ? .6 : .4) + .035 });
  g.save(); g.clip(P);
  // grooves, then the broken white band
  const arcs = up ? ['M186 250C212 292 218 334 212 376', 'M166 246C186 290 188 334 182 376', 'M126 250C140 292 138 338 126 384'] : ['M212 376C212 404 204 430 190 458', 'M180 376C186 402 184 428 176 452', 'M126 380C132 398 132 414 128 430'];
  for (const d of arcs) { line(d, '#000', 6); g.save(); g.translate(-3.6, 0); line(d, 'rgba(188,204,214,.6)', 1.4); g.restore(); }
  const band = up ? 'M150 246C166 290 164 334 153 378' : 'M153 378C160 400 158 424 151 446';
  line(band, '#f6f4ec', 11);
  for (let i = 0; i < 90; i++) { const y = mix(up ? 250 : 380, up ? 374 : 446, rnd()), x = 158 + (rnd() - .5) * 14; line(`M${x} ${y}l${(rnd() - .5) * 3} ${6 + rnd() * 8}`, 'rgba(0,0,0,.3)', .8); }
  g.restore();
  line(path, 'rgba(150,170,184,.28)', 1.2);
}
function jaw() {
  const a = art(W, H, K), { form, light, scratch, fill } = a;
  // chin: fades out, so nothing shows where it meets the head
  const chin = 'M200 380L386 402L480 420L480 580L384 606C388 550 376 508 346 482C322 462 280 450 200 448Z';
  fill(chin, '#000');
  const c = form(chin, [[10, .6], [30, .8]]);
  scratch(c, { n: 16000, len: 18, flow: follow([[240, 430, 8], [330, 450, 26], [385, 500, 66], [460, 520, 62]]), color: t => cool(t, .8), tone: (x, y, n) => light(n, [-.5, .9, .2], 3) * .26 + .05 });
  bill(a, 'M96 384C140 374 190 372 246 380C244 404 232 428 210 447C194 452 160 446 132 430C112 418 98 402 96 384Z', 'low');
  return a.out;
}
function mouth() {
  const a = art(W, H, K), { g, form, light, scratch, fill } = a, p = 'M120 380C200 366 300 380 384 396C372 430 300 486 196 500C250 440 220 400 120 380Z';
  const y = g.createLinearGradient(150, 0, 384, 0); y.addColorStop(0, '#c98a06'); y.addColorStop(.55, '#f7b916'); y.addColorStop(1, '#8a5600'); fill(p, y);
  const f = form(p, [[14, .8]]); scratch(f, { n: 5000, len: 26, loose: .08, flow: follow([[200, 400, 6], [330, 400, 8], [260, 470, -22]]), color: t => rnd() < .5 ? `rgba(255,225,120,${t * .7})` : `rgba(90,50,0,${t * .6})`, tone: () => .5 });
  return a.out;
}
