# Puffs the word Peak up like a balloon and saves which way each point of it faces: docs/img/gold-shape.webp.
# Red and green are the direction, blue is the letters. Needs Playwright, numpy and Pillow.
import io,os,numpy as np
from PIL import Image,ImageFilter
from playwright.sync_api import sync_playwright as P
HERE=os.path.dirname(os.path.abspath(__file__))+'/'; OUT=HERE+'../../docs/img/'
W,H,S=1600,620,2
with P() as p:
    b=p.chromium.launch(executable_path=os.environ.get('CHROME','/usr/bin/google-chrome'),args=['--no-sandbox']); g=b.new_page(viewport={'width':W*S,'height':H*S}); g.goto('file://'+OUT+'archivo-OFL.txt')
    import base64; f=base64.b64encode(open(OUT+'archivo.woff2','rb').read()).decode()
    g.set_content(f'<style>@font-face{{font-family:A;src:url(data:font/woff2;base64,{f});font-weight:100 900;font-stretch:62% 125%}}body{{margin:0;background:#000;color:#fff;overflow:hidden}}div{{position:absolute;left:48.35%;top:44%;transform:translate(-50%,-50%);font:900 {552*S}px/1 A;font-stretch:112%;letter-spacing:-.045em;white-space:nowrap}}</style><div>Peak</div>'); g.wait_for_timeout(900)
    im=Image.open(io.BytesIO(g.screenshot())).convert('L')
# soften the corners first, so they look poured and not cut
im=im.filter(ImageFilter.GaussianBlur(9*S)).point(lambda v:max(0,min(255,(v-118)*14))).filter(ImageFilter.GaussianBlur(1.2*S))
cover=np.asarray(im.resize((W,H),Image.LANCZOS),float)/255
def solve(m,h,n):
    for _ in range(n):
        q=np.pad(h,1); h=np.where(m,(q[:-2,1:-1]+q[2:,1:-1]+q[1:-1,:-2]+q[1:-1,2:]+1)/4,0)
    return h
h=None
for d in (16,8,4,2,1):
    w,t=W//d,H//d; m=np.asarray(Image.fromarray((cover*255).astype('uint8')).resize((w,t),Image.BOX))>127
    h=np.zeros((t,w)) if h is None else np.asarray(Image.fromarray((h*4).astype('float32')).resize((w,t),Image.BILINEAR),float)
    h=solve(m,h,{16:1500,8:900,4:700,2:400,1:220}[d])
z=np.sqrt(np.maximum(h,0)*2)*1.15
k=np.exp(-.5*(np.arange(-9,10)/2.6)**2); k/=k.sum()
for ax in (0,1): z=np.apply_along_axis(lambda v:np.convolve(v,k,'same'),ax,z)
gy,gx=np.gradient(z); l=np.sqrt(gx*gx+gy*gy+1); nx,ny=-gx/l,-gy/l
a=np.stack([nx*.5+.5,ny*.5+.5,cover],-1); a[...,:2]+=(np.random.default_rng(1).random(a[...,:2].shape)-.5)/255*(cover[...,None]>0); Image.fromarray((a*255+.5).clip(0,255).astype('uint8')).save(OUT+'gold-shape.webp',lossless=True,method=6)
print(os.path.getsize(OUT+'gold-shape.webp'),z.max(),[int(v) for v in np.where(cover.max(0)>.5)[0][[0,-1]]],[int(v) for v in np.where(cover.max(1)>.5)[0][[0,-1]]])
