(()=>{
const still=matchMedia('(prefers-reduced-motion:reduce)');
/* Pause twinkle and fire when off screen. */
const io=new IntersectionObserver(es=>es.forEach(e=>e.target.classList.toggle('sc-off',!e.isIntersecting)));
document.querySelectorAll('.sc-summit,.sc-camp').forEach(el=>io.observe(el));
/* Far layers lag behind on scroll. The peak never moves, so the perch stays true. */
const hero=document.querySelector('.sc-summit');
if(!hero)return;
const layers=[['.sc-stars',.22],['.sc-moon',.18],['.sc-far',.1],['.sc-left',.05]].map(([s,k])=>[hero.querySelector(s),k]);
let queued=false;
const draw=()=>{queued=false;
  const y=still.matches?0:Math.min(Math.max(0,-hero.getBoundingClientRect().top),hero.offsetHeight);
  layers.forEach(([el,k])=>{el.style.transform=y?`translateY(${(y*k).toFixed(1)}px)`:''});
};
const ask=()=>{if(!queued){queued=true;requestAnimationFrame(draw)}};
addEventListener('scroll',ask,{passive:true});
still.addEventListener('change',ask);
ask();
})();
