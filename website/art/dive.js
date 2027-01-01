// The razorbill under water, swimming down. Body and wings are separate, so they can beat.
const W = 760, H = 1120, K = 1.5;
// Drawn head down, seen from the side: back to the right, belly to the left.
const bodyP = 'M392 1000C366 980 346 946 334 900C318 860 300 820 288 770C264 670 262 560 284 450C304 350 346 250 396 170C414 130 434 84 452 20C468 80 470 130 464 180C504 270 526 400 522 530C518 670 490 780 462 860C460 910 458 950 444 985C428 1006 410 1010 392 1000Z';
const bellyP = 'M288 770C264 670 262 560 284 450C304 350 346 250 396 170C384 250 366 300 372 350C350 400 374 430 356 480C376 520 348 570 362 620C346 660 372 700 356 744C366 780 352 810 340 838C316 838 300 812 288 770Z';
const flowB = follow([[446, 60, 268], [390, 230, 246], [470, 240, 282], [320, 450, 256], [500, 450, 272], [290, 650, 272], [510, 650, 264], [330, 830, 248], [470, 840, 286], [390, 950, 244], [446, 950, 290], [420, 600, 270]]);
// Wet, pointed feathers along an edge.
const spike = (x, y, d, l, w) => { const a = d * Math.PI / 180, c = Math.cos(a), s = Math.sin(a), px = -s * w / 2, py = c * w / 2; return `M${x + px} ${y + py}L${x + c * l} ${y + s * l}L${x - px} ${y - py}Z`; };
function body() {
  const a = art(W, H, K), { g, form, light, scratch, fill, line } = a;
  // hackles down the back of the neck
  for (let i = 0; i < 15; i++) { const t = i / 14, p = spike(mix(458, 514, t ** .7), mix(880, 640, t), 282 + (rnd() - .5) * 14 + (1 - t) * 14, 52 + rnd() * 44, 22); fill(p, '#000'); const q = form(p, [[4, .9]]); scratch(q, { n: 900, len: 20, wide: .9, loose: .05, flow: () => -1.3, color: t => cool(t), tone: (x, y, n) => light(n, [.95, .1, .1], 2) * .85 + .03 }); }
  fill(bodyP, '#000');
  const f = form(bodyP, [[10, .5], [34, .9], [80, .8]]);
  scratch(f, { n: 70000, len: 32, wide: 1, loose: .07, bend: .1, flow: flowB, color: t => cool(t, .95), tone: (x, y, n) => light(n, [.95, -.2, .06], 4.5) * 1 * (.6 + .4 * Math.sin(y * .07 + Math.sin(x * .06) * 2)) + light(n, [-.7, .6, .1], 6) * .2 + .012 });
  const b = form(bellyP, [[14, .6], [40, .9]]);
  fill(bellyP, '#000');
  scratch(b, { n: 52000, len: 38, wide: 1.2, loose: .09, flow: flowB, color: t => warm(t), tone: (x, y, n) => light(n, [-.95, -.15, .25], 1.9) * 1.25 + .03 });
  for (const p of ['M424 180C404 130 384 86 352 44L372 58L366 32L384 58L388 36L398 64C414 100 432 140 440 176Z']) { fill(p, '#0b0e10'); const q = form(p, [[7, .7]]); scratch(q, { n: 5000, len: 14, flow: () => -2.1, color: t => cool(t, .8), tone: (x, y, n) => light(n, [-.8, -.3, .2], 2) * .8 }); }
  // the bill: a long hook, edge lit
  const bp = 'M344 930C334 972 336 1014 352 1050C360 1066 366 1076 366 1086C360 1098 346 1106 328 1108C352 1120 388 1112 410 1086C434 1056 446 1010 446 962C414 984 368 968 344 930Z';
  fill(bp, '#030405'); const c = form(bp, [[6, .7], [18, .9]]);
  scratch(c, { n: 14000, len: 16, wide: .9, loose: .05, flow: () => .14, color: t => cool(t), tone: (x, y, n) => light(n, [.92, .2, .12], 3) * 1.05 + light(n, [-1, .1, .1], 5) * .25 + .02 });
  g.save(); g.clip(new Path2D(bp)); for (const d of ['M330 972C366 994 410 992 452 974', 'M332 988C366 1010 408 1008 450 990', 'M336 1040C368 1056 404 1054 440 1036']) line(d, '#000', 5); fill('M330 1006C366 1026 410 1024 452 1004L452 1018C410 1038 366 1038 330 1018Z', '#f6f4ec'); for (let i = 0; i < 50; i++) line(`M${336 + rnd() * 106} ${1010 + rnd() * 22}l${8 + rnd() * 9} ${1 + rnd() * 3}`, 'rgba(0,0,0,.45)', 1); g.restore();
  line('M446 962C446 1010 434 1056 410 1086C388 1112 352 1120 328 1108', 'rgba(235,244,250,.85)', 1.5); line('M384 962C370 1000 366 1040 366 1086', 'rgba(190,205,214,.6)', 1.3);
  // the eye, and its cut of white
  fill('M424 884C434 916 436 944 430 978C422 948 416 918 408 890Z', '#f6f4ec');
  const ey = 'M396 872L436 846C446 860 438 884 416 888C406 888 398 882 396 872Z'; fill(ey, '#000'); g.save(); g.clip(new Path2D(ey)); const i = g.createRadialGradient(420, 868, 1, 420, 868, 20); i.addColorStop(0, '#fff3b0'); i.addColorStop(.4, '#ffc61c'); i.addColorStop(1, '#9a4a00'); g.fillStyle = i; g.fillRect(380, 830, 80, 70); g.restore(); g.beginPath(); g.arc(420, 869, 4.6, 0, 7); g.fillStyle = '#000'; g.fill();
  line('M388 878C404 862 424 848 446 840', 'rgba(150,170,184,.8)', 2.2);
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
    scratch(f, { n: 2600, len: 20, wide: .9, loose: .1, flow: () => an + .22, color: c => cool(c, .85), tone: (x, y, n) => light(n, [-.2, -.95, .1], 3) * .7 + .02 });
    line(`M${sx} ${sy}L${ex} ${ey}`, 'rgba(170,188,200,.35)', 1);
  }
  // white edge on the inner feathers, which razorbills do have
  line('M54 232C112 222 180 200 256 172', '#e9e7df', 4);
  // covert feathers and the front edge
  const cov = 'M20 318C60 352 130 352 196 326C290 300 380 236 470 150C410 180 330 214 260 236C170 262 90 262 34 262C12 276 10 300 20 318Z';
  fill(cov, '#000'); const f = form(cov, [[10, .6], [34, .9]]);
  scratch(f, { n: 26000, len: 20, wide: 1.05, flow: follow([[40, 300, 340], [180, 290, 330], [330, 230, 318], [450, 160, 312]]), color: t => cool(t, .95), tone: (x, y, n) => light(n, [.3, .95, .1], 3.4) * 1.05 + .02 });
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
