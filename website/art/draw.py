# Draws the pictures: python3 website/art/draw.py writes docs/img/rb-*.webp. Needs Playwright and Pillow.
import base64,io,os
from playwright.sync_api import sync_playwright as P
from PIL import Image
A=os.path.dirname(os.path.abspath(__file__))+'/'; OUT=A+'../../docs/img/'
rd=lambda f:open(A+f).read()
with P() as p:
    b=p.chromium.launch(executable_path=os.environ.get('CHROME','/usr/bin/google-chrome'),args=['--no-sandbox'])
    for js,w in (('portrait.js',{'head':1400,'jaw':1400,'mouth':1400,'eye':1400}),('dive.js',{'body':760,'wing':700,'fish':260,'goldfish':260})):
        g=b.new_page(); g.add_script_tag(content=rd('scratch.js')+rd(js)+';window.go=f=>eval(f+"().toDataURL()")')
        for f,x in w.items():
            m=Image.open(io.BytesIO(base64.b64decode(g.evaluate('f=>go(f)',f).split(',')[1]))).convert('RGBA'); m=m.resize((x,round(m.height*x/m.width)),Image.LANCZOS)
            m.save(OUT+f'rb-{f}.webp',quality=76,alpha_quality=80,method=6); print(f,m.size,os.path.getsize(OUT+f'rb-{f}.webp'))
