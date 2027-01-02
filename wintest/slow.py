# A server that sends slowly, to watch a download on its way.
import http.server, time
class H(http.server.BaseHTTPRequestHandler):
    def do_GET(self):
        n = 24_000_000; a = 0
        r = self.headers.get('Range')
        if r: a = int(r.split('=')[1].split('-')[0])
        self.send_response(206 if r else 200)
        if r: self.send_header('Content-Range', f'bytes {a}-{n-1}/{n}')
        self.send_header('Content-Type', 'application/octet-stream'); self.send_header('Accept-Ranges', 'bytes'); self.send_header('ETag', '"1"')
        self.send_header('Content-Disposition', f'attachment; filename="{self.path.strip("/")}"'); self.send_header('Content-Length', str(n - a)); self.end_headers()
        try:
            while a < n:
                k = min(200_000, n - a); self.wfile.write(b'x' * k); a += k; time.sleep(.08)
        except OSError: pass
    def log_message(self, *a): pass
http.server.ThreadingHTTPServer(('127.0.0.1', 8124), H).serve_forever()
