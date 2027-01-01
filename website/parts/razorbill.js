// The razorbill: 47 fish, one for each tab. It dives through them and keeps three.
(() => {
  const sea = document.querySelector('.sea');
  if (!sea) return;
  const titles = ['Untitled document (14)', 'how to start an essay', 'lab report FINAL', 'lab report FINAL 2', 'is 2 am late', 'PDF, page 1 of 412', 'flights I won’t book', 'bus times, missed it', 'recipe I won’t cook', 'what day is it', 'group work (just me)', 'wrong timetable', 'how to read faster', 'notes from week 1', 'week 2 notes (none)', 'panic playlist', 'citation generator', 'how to cite a dream', 'laptop fan loud why', 'laptop fan louder why', 'quiz, closed at 11:59', 'email to professor, draft 9', 'synonyms for very', 'half an essay', 'map of campus, still lost', 'one more episode', 'graph paper to print', 'printer not found', 'why is the printer angry', 'free fonts, 900 of them', 'how to fold a fitted sheet', 'budget (sad)', 'jobs that involve naps', 'course I forgot I took', 'alarm sounds, gentle', 'alarm sounds, not gentle', 'crumbs under space bar', 'deadline countdown', 'used xylophone, cheap', 'zebra facts for a friend', 'Untitled document (15)', 'can you fail gym', 'attendance calculator', '75 percent of 42', 'how long is a semester', 'is water wet pdf', 'the tab you actually need'];
  const keep = { 'panic playlist': 0, 'half an essay': 1, 'the tab you actually need': 2 };
  const mix = (a, b, t) => a + (b - a) * t, span = (x, a, b) => Math.min(1, Math.max(0, (x - a) / (b - a))), ease = t => t * t * (3 - 2 * t);
  const bird = sea.querySelector('.diver'), caught = [...sea.querySelectorAll('.caught img')];
  // A shoal: rows of fish in a rounded cloud, each a little out of line.
  const fish = titles.map((tab, i) => {
    const a = i * 2.39996, r = Math.sqrt((i + .6) / titles.length), e = document.createElement('div');
    const gold = tab in keep;
    e.className = 'fish' + (gold ? ' gold' : '');
    e.dataset.tab = tab;
    e.innerHTML = `<img src="img/rb-${gold ? 'goldfish' : 'fish'}.webp" alt="" draggable="false" style="animation-delay:${-(i * .73) % 4}s">`;
    sea.insertBefore(e, bird);
    return { e, gold, n: keep[tab], x: 50 + Math.cos(a) * r * 44, y: 51 + Math.sin(a) * r * 40, size: .78 + (i * .618 % 1) * .5, lag: (i * .382) % 1 };
  });
  // p: 0 before the fish, 1 after the bird has gone.
  const swim = p => {
    const bite = ease(span(p, .3, .62)), leave = span(p, .74, 1) ** 2, y = mix(-95, 0, bite) + leave * 150;
    bird.style.transform = `translate(-50%,-50%) translateY(${y.toFixed(1)}vh) rotate(7deg)`;
    const bill = 50 + y + 41;
    let awake = 0;
    for (const f of fish) {
      const come = ease(span(p, f.lag * .1, .16 + f.lag * .1)), met = span(bill, f.y - 8, f.y + 10), side = f.x < 50 ? -1 : 1;
      const taken = f.gold && met > .55, near = Math.max(0, 1 - Math.abs(f.x - 50) / 34);
      const asleep = !f.gold && met > .5;
      if (!asleep) awake++;
      f.e.classList.toggle('asleep', asleep);
      f.e.style.opacity = taken ? 0 : come;
      const x = f.x + (1 - come) * 60 + side * near * met * 17 - (f.gold ? (f.x - 50) * met * .8 + side * near * met * 17 : 0), yy = f.y + (asleep ? 5 : 0) + leave * 8;
      f.e.style.transform = `translate(${x.toFixed(2)}cqw,${yy.toFixed(2)}cqh) translate(-50%,-50%) rotate(${(asleep ? side * 14 : 0) + side * near * met * 24}deg) scale(${f.size.toFixed(2)})`;
      if (f.gold) caught[f.n].style.opacity = taken ? 1 : 0;
    }
    return awake;
  };
  window.razorbill = { sea, swim };
})();
