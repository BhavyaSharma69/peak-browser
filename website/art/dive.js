// The razorbill under water, swimming down. Body and wings are separate, so they can beat.
const W = 760, H = 1120, K = 1.5;
// Drawn head down, seen from the side: back to the right, belly to the left.
const bodyP = 'M372 1010C344 1000 322 972 312 930C300 900 284 868 268 820C232 720 222 600 244 480C262 372 308 262 372 180C396 148 424 110 452 60C470 90 474 140 470 190C520 280 548 420 546 560C544 700 510 810 474 890C470 930 464 964 448 990C428 1014 398 1018 372 1010Z';
const bellyP = 'M268 820C232 720 222 600 244 480C262 372 308 262 372 180C366 300 352 420 356 540C360 660 372 760 380 830C352 860 300 870 268 820Z';
const flowB = follow([[440, 90, 268], [380, 250, 250], [480, 250, 284], [300, 450, 256], [520, 450, 272], [270, 650, 272], [530, 650, 262], [320, 850, 244], [480, 850, 292], [380, 960, 240], [450, 960, 296], [400, 600, 270]]);
function body() {
  const a = art(W, H, K), { g, form, light, scratch, fill, line } = a;
  fill(bodyP, '#000');
  const f = form(bodyP, [[14, .5], [44, .8], [110, .9]]);
  scratch(f, { n: 60000, len: 22, wide: 1, flow: flowB, color: t => cool(t, .9), tone: (x, y, n) => light(n, [.9, -.35, .1], 2.4) * .8 + light(n, [-.7, .6, .2], 4) * .2 + .03 });
  const b = form(bellyP, [[20, .5], [60, .9]]);
  fill(bellyP, 'rgba(0,0,0,.8)');
  scratch(b, { n: 46000, len: 28, wide: 1.2, loose: .2, flow: flowB, color: t => warm(t), tone: (x, y, n) => light(n, [-.8, -.35, .5], 1.2) * 1.05 + .05 });
  // feet, tucked under the tail
  for (const p of ['M404 190C392 150 372 110 344 78C352 74 360 76 366 82C364 74 370 68 378 72C394 104 414 150 424 186Z']) { fill(p, '#0b0e10'); const q = form(p, [[8, .7]]); scratch(q, { n: 5000, len: 14, flow: () => -2.1, color: t => cool(t, .7), tone: (x, y, n) => light(n, [-.7, -.4, .3], 2) * .7 }); }
  // the bill
  const bp = 'M326 972C316 1006 320 1046 340 1072C346 1080 352 1086 354 1092C350 1100 340 1104 332 1102C348 1116 378 1112 398 1092C420 1066 430 1030 428 990C396 1008 352 998 326 972Z';
  fill(bp, '#050607'); const c = form(bp, [[8, .7], [20, .8]]);
  scratch(c, { n: 9000, len: 13, wide: .9, loose: .07, flow: () => .12, color: t => cool(t), tone: (x, y, n) => light(n, [.9, -.1, .3], 2) * .6 + .05 });
  g.save(); g.clip(new Path2D(bp)); line('M314 1038C348 1056 388 1052 432 1034', '#f6f4ec', 9); for (const d of ['M312 1018C348 1036 388 1034 434 1016', 'M318 1056C350 1072 384 1070 424 1054', 'M322 1002C352 1018 392 1016 434 1000']) line(d, '#000', 4.5); g.restore();
  line('M366 996C356 1030 352 1062 354 1092', 'rgba(190,205,214,.6)', 1.5);
  // eye and its line
  fill('M406 932C412 956 414 984 410 1010L402 1010C404 984 402 958 398 934Z', '#f4f2ea');
  g.beginPath(); g.arc(402, 918, 10, 0, 7); g.fillStyle = '#25140a'; g.fill(); g.strokeStyle = 'rgba(170,186,196,.7)'; g.lineWidth = 1.5; g.stroke(); g.beginPath(); g.arc(406, 914, 2.8, 0, 7); g.fillStyle = '#fff'; g.fill();
  return a.out;
}
// A wing, shoulder at (40, 300), tip to the right and up: long narrow feathers from a thick front edge.
function wing() {
  const a = art(620, 380, K), { g, form, light, scratch, fill, line } = a;
  const all = 'M20 318C60 352 130 352 196 326C290 300 380 236 470 150C520 104 566 62 600 26C556 34 500 52 440 78C380 104 330 128 280 150C200 170 110 200 40 244C14 264 8 296 20 318Z';
  fill(all, '#000');
  // flight feathers
  for (let i = 0; i < 17; i++) {
    const t = i / 16, sx = mix(70, 400, t), sy = mix(312, 196, t ** 1.3), ex = mix(64, 598, t ** .8), ey = mix(178, 28, t ** 1.1), dx = ex - sx, dy = ey - sy, l = Math.hypot(dx, dy), nx = -dy / l, ny = dx / l, w = mix(34, 13, t ** .6);
    const p = `M${sx - nx * w} ${sy - ny * w}Q${sx + dx * .6 - nx * w} ${sy + dy * .6 - ny * w} ${ex} ${ey}Q${sx + dx * .7 + nx * w} ${sy + dy * .7 + ny * w} ${sx + nx * w} ${sy + ny * w}Z`;
    fill(p, '#020303'); const f = form(p, [[7, .8]]), an = Math.atan2(dy, dx);
    scratch(f, { n: 2600, len: 20, wide: .9, loose: .1, flow: () => an + .22, color: c => cool(c, .85), tone: (x, y, n) => light(n, [-.2, -.9, .25], 2.2) * .62 + .04 });
    line(`M${sx} ${sy}L${ex} ${ey}`, 'rgba(170,188,200,.35)', 1);
  }
  // white edge on the inner feathers, which razorbills do have
  line('M54 232C112 222 180 200 256 172', '#e9e7df', 4);
  // covert feathers and the front edge
  const cov = 'M20 318C60 352 130 352 196 326C290 300 380 236 470 150C410 180 330 214 260 236C170 262 90 262 34 262C12 276 10 300 20 318Z';
  fill(cov, '#000'); const f = form(cov, [[10, .6], [34, .9]]);
  scratch(f, { n: 26000, len: 20, wide: 1.05, flow: follow([[40, 300, 340], [180, 290, 330], [330, 230, 318], [450, 160, 312]]), color: t => cool(t, .95), tone: (x, y, n) => light(n, [.25, .9, .3], 1.8) * .85 + .05 });
  return a.out;
}
const gold = (t, a = 1) => `rgba(${mix(150, 255, t) | 0},${mix(96, 205, t) | 0},${mix(4, 60, t) | 0},${clamp(mix(.15, 1, t) * a)})`;
function goldfish() { return fish(gold); }
function fish(ink = cool) {
  const a = art(220, 64, 2), { g, form, light, scratch, fill, line } = a, p = 'M6 33C34 14 84 8 130 18C156 24 174 29 184 31C194 20 206 12 216 8C208 24 208 42 216 58C204 52 194 42 184 36C160 44 130 52 96 52C58 52 26 46 6 33Z';
  fill(p, '#050607'); const f = form(p, [[6, .6], [16, .9]]);
  scratch(f, { n: 9000, len: 11, wide: .9, loose: .1, flow: (x, y) => x > 184 ? (y < 33 ? -.7 : .7) : (y - 32) * -.004, color: t => ink(t), tone: (x, y, n) => light(n, [-.1, .9, .4], 1.5) * .95 + light(n, [0, -1, .1], 4) * .35 + .06 });
  line('M34 29C80 24 130 27 182 33', 'rgba(0,0,0,.7)', 2); g.beginPath(); g.arc(24, 30, 4.4, 0, 7); g.fillStyle = '#e9edf0'; g.fill(); g.beginPath(); g.arc(24, 30, 2.5, 0, 7); g.fillStyle = '#000'; g.fill(); line('M40 20C46 30 46 40 40 48', 'rgba(0,0,0,.6)', 1.6);
  return a.out;
}
