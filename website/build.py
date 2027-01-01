# Puts the website together: python3 website/build.py writes docs/index.html, site.css and site.js.
# tour.html is the app's own tour page (PEAK_PREVIEW=. cargo test tour makes it as tour-standard.html).
import re,os
P=os.path.dirname(os.path.abspath(__file__))+'/'; OUT=P+'../docs/'; parts=P+'parts/'
def rd(p): return open(p).read() if os.path.exists(p) else ''
h=rd(P+'page.html'); css=rd(P+'base.css'); js=''
# the gestures come from the app's own tour
t=rd(P+'tour.html'); tc=rd(P+'../assets/tour.css'); tc=tc[tc.index('/* the small browser window */'):]
def scope(m):
    sel=m.group(1)
    return ','.join('.demo '+s.strip() for s in sel.split(','))+'{'
kf=re.findall(r'@keyframes \w+\{(?:[^{}]*\{[^{}]*\})*\}',tc); rest=re.sub(r'@keyframes \w+\{(?:[^{}]*\{[^{}]*\})*\}','',re.sub(r'/\*.*?\*/','',tc,flags=re.S))
# selectors may hold commas inside :is(), none here
css+=re.sub(r'([^{}]+)\{',scope,rest)+''.join(kf)
css+='.demo{--card:var(--panel);--strip:var(--sky);--fg:var(--ink);--accent:var(--action);--on:var(--on-action);--soft:var(--mid)}.demo .win{max-width:none;font-size:clamp(11px,1.1vw,14px)}.demo .win[hidden]{display:none}.demo:not(.on) *,.demo:not(.on) *::before,.demo:not(.on) *::after{animation-play-state:paused!important}@media(prefers-reduced-motion:reduce){.demo *,.demo *::before,.demo *::after{animation:none!important}}'
css=css.replace('#0002','transparent').replace('system-ui}','system-ui}')
def demo(n):
    s=t.index(f'<section class=p{n}>'); i=t.index('<div class=win',s); return t[i:t.index('</section>',i)]
pick=[(5,'Swipe back','Home page. The video keeps playing.'),(6,'Swipe forward','A look at the next one. Space plays it.'),(7,'<kbd>⌘</kbd> or <kbd>Ctrl</kbd> and swipe back','Close it. You were never here.'),(4,'Click the YouTube tab','It takes you to the video that is playing. Again for the home page.'),(3,'<kbd>⌘</kbd> or <kbd>Ctrl</kbd> and click a video','It waits in line and plays next.')]
art=lambda n:f'<svg viewBox="0 0 160 100" preserveAspectRatio="xMidYMid slice"><use href="#th{n}"/></svg>'
def drawn(x):
    x=re.sub(r'<u class=c(\d)></u>',lambda m:f'<u>{art(m[1])}</u>',x)
    return re.sub(r'<div class="(vid [^"]*?)c(\d)([^"]*)">',lambda m:f'<div class="{m[1]}c{m[2]}{m[3]}">{art(m[2])}',x)
h=h.replace('<!--yt-->',rd(P+'thumbs.html')+''.join(drawn(demo(n)) for n,_,_ in pick)).replace('<!--moves-->',''.join(f'<button type="button" role="radio" value="{i}"><b>{a}</b><span>{b}</span></button>' for i,(_,a,b) in enumerate(pick)))
for n in ('scene','naps','swipe'):
    css+=rd(parts+n+'.css'); js+=rd(parts+n+'.js')+'\n'
    f=rd(parts+n+'.html')
    if n=='naps':
        f=re.sub(r'<h2 class="np-h".*?</h2>\s*(<p class="np-(?:lead|intro|p|sub)".*?</p>)?','',f,flags=re.S).replace('aria-labelledby="np-h"','aria-label="Try it: 47 tabs"')
    if n!='scene': h=h.replace(f'<!--{n}-->',f)
def el(f,cls):
    i=f.find(f'<div class="{cls}'); 
    if i<0: return ''
    d=0
    for m in re.finditer(r'<div\b|</div>',f[i:]):
        d+=1 if m.group()!='</div>' else -1
        if d==0: return f[i:i+m.end()]
s=rd(parts+'scene.html')
defs=''.join(re.findall(r'<svg[^>]*\bsc-defs\b.*?</svg>',s,flags=re.S))
h=h.replace('<!--scene:summit-->',defs+el(s,'sc-summit'))
for k,a,b in (('a','ground','near'),('b','near','ground'),('c','ground','near')):
    r=el(s,f'sc-ridge sc-ridge-{k}'); r=re.sub(r' style="[^"]*"','',r,count=1) if '--from' in r[:300] else r
    h=h.replace(f'<!--scene:ridge-{k}-->',r.replace('<div ',f'<div style="--from:var(--{a});--to:var(--{b})" ',1))
for k,a,z in (('top','ground','cave'),('bottom','cave','ground')):
    r=re.sub(r' style="[^"]*"','',el(s,f'sc-cave sc-cave-{k}'),count=1)
    h=h.replace(f'<!--scene:cave-{k}-->',r.replace('<div ',f'<div style="--cave:#0b1016;--from:var(--{a});--to:var(--{z})" ',1))
h=h.replace('<!--scene:camp-->',el(s,'sc-camp'))
js+=rd(P+'page.js')
css+=rd(P+'page.css')
# Every file is asked for by what is in it, so a browser never mixes an old picture with a new page.
import hashlib
def stamp(x):
    def one(m):
        f=OUT+m[1]
        return f'{m[1]}?{hashlib.sha1(open(f,"rb").read()).hexdigest()[:8]}' if os.path.exists(f) else m[0]
    return re.sub(r'(?<![\w/])(img/[\w.-]+\.(?:webp|png|woff2))(?![\w?])',one,x)
h,css,js=stamp(h),stamp(css),stamp(js)
for f,x in (('site.css',css),('site.js',js)): h=h.replace(f'"{f}"',f'"{f}?{hashlib.sha1(x.encode()).hexdigest()[:8]}"')
open(OUT+'index.html','w').write(h); open(OUT+'site.css','w').write(css); open(OUT+'site.js','w').write(js)
print({f:os.path.getsize(OUT+f) for f in ('index.html','site.css','site.js')}, 'left:',re.findall(r'<!--[\w:-]+-->',h))
