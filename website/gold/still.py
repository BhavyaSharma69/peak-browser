# A still of the gold for browsers that can't draw it live: docs/img/gold.webp, and the sharing picture.
import functools,http.server,io,os,threading
from PIL import Image
from playwright.sync_api import sync_playwright as P
R=os.path.dirname(os.path.abspath(__file__))+'/../../docs'
class H(http.server.SimpleHTTPRequestHandler):
    def log_message(s,*a):pass
srv=http.server.ThreadingHTTPServer(('127.0.0.1',0),functools.partial(H,directory=R)); threading.Thread(target=srv.serve_forever,daemon=True).start()
with P() as p:
    b=p.chromium.launch(executable_path=os.environ.get('CHROME','/usr/bin/google-chrome'),args=['--no-sandbox','--use-gl=angle','--use-angle=swiftshader','--enable-unsafe-swiftshader','--ignore-gpu-blocklist'])
    def shot(w,h,css=''):
        g=b.new_page(viewport={'width':w,'height':h},reduced_motion='reduce'); g.goto(f'http://127.0.0.1:{srv.server_port}/'); g.add_style_tag(content='.hero{min-height:0!important;height:100vh}body{overflow:hidden}'+css); g.wait_for_timeout(2500)
        return Image.open(io.BytesIO(g.screenshot())).convert('RGB')
    shot(1800,1008,'.hero nav,.hero .wrap{visibility:hidden}').save(R+'/img/gold.webp',quality=82,method=6)
    shot(1200,630,'.hero nav,.hero .wrap>div{display:none!important}.hero .wrap{padding-bottom:34px!important;width:1120px!important;display:block!important}h1{font-size:92px!important}h1 br{display:none}').quantize(230).save(R+'/img/share.png',optimize=True)
print({f:os.path.getsize(R+'/img/'+f) for f in ('gold.webp','share.png','gold-shape.webp')})
