// The name in black glass. gold-shape.webp says which way each point of the letters faces,
// and this decides what they reflect: a dark room with two gold lines of light and one red one.
(() => {
  const c = document.querySelector('.gold canvas');
  const gl = c?.getContext('webgl', { alpha: false, antialias: false, powerPreference: 'low-power' });
  if (!gl) return;
  const still = matchMedia('(prefers-reduced-motion: reduce)');
  const frag = `precision highp float;
uniform sampler2D s; uniform vec2 r, m; uniform float t, up, tall;
float hash(vec2 p){ return fract(sin(dot(p, vec2(127.1, 311.7))) * 43758.5453); }
float noise(vec2 p){ vec2 i = floor(p), f = fract(p); f = f*f*f*(f*(f*6.-15.)+10.); return mix(mix(hash(i), hash(i+vec2(1,0)), f.x), mix(hash(i+vec2(0,1)), hash(i+vec2(1,1)), f.x), f.y); }
float flow(vec2 p){ return noise(p)*.62 + noise(p*2.03+7.)*.38; }
float lamp(float x, float a, float b, float soft){ return smoothstep(a-soft, a+soft, x) * (1. - smoothstep(b-soft, b+soft, x)); }
vec3 room(vec3 d, vec2 q, float calm){
  float wob = flow(q*1.1 + vec2(t*.045, -t*.03)) - .5;
  float y = d.y + wob*.34, x = d.x + (flow(q*.9 + 31. - t*.035) - .5)*.3;
  vec3 gold = vec3(1.,.70,.27), red = vec3(.95,.03,.07);
  // the room itself: barely there
  vec3 col = vec3(.60,.64,.72)*(.012 + .055*smoothstep(-.1,.95,y)*smoothstep(1.25,.5,y) + .03*lamp(x,.25,.7,.2));
  float a = lamp(y, .54, .61, .03)*calm, b = lamp(y, .295, .32, .02)*calm;
  col += gold*(a*1.15 + b*.5) + vec3(.35,.28,.16)*a*a;
  col += red*lamp(y, -.71, -.60, .035)*mix(.35, 1., calm);
  // your light
  vec2 k = d.xy - m; float l = dot(k,k); col += gold*(exp(-l*46.)*1.5 + exp(-l*7.)*.20);
  return col;
}
// One point of the letters: colour, and how much of it is there.
vec4 metal(vec2 uv){
  if (uv.x < 0. || uv.y < 0. || uv.x > 1. || uv.y > 1.) return vec4(0);
  vec3 k = texture2D(s, uv).rgb; float a = smoothstep(.35, .65, k.b); if (a <= 0.) return vec4(0);
  vec2 q = uv*vec2(1600./620., 1.)*2.2;
  vec2 n = vec2(k.r, 1.-k.g)*2.-1.; n.y += 0.;
  float e = .02; vec2 rip = vec2(flow(q*1.7+vec2(e,0)+t*.05)-flow(q*1.7-vec2(e,0)+t*.05), flow(q*1.7+vec2(0,e)+t*.05)-flow(q*1.7-vec2(0,e)+t*.05))/(2.*e);
  n = clamp(n + rip*.07, -.999, .999); float z = sqrt(max(.0, 1. - dot(n,n))); vec3 N = normalize(vec3(n, z + .02));
  vec3 R = vec3(2.*N.z*N.xy, 2.*N.z*N.z - 1.);
  vec3 col = room(R, q, smoothstep(.16, .5, N.z)); float f = pow(1. - N.z, 4.);
  col += f*vec3(.10,.10,.115)*smoothstep(-.6,.6,N.y); col *= smoothstep(.4, .95, k.b);
  return vec4(col, a);
}
void main(){
  vec2 f = gl_FragCoord.xy / r, uv = vec2(f.x, 1. - f.y);
  float h = r.x/r.y*(620./1600.); // the picture's height on this canvas
  vec2 p = vec2(uv.x, uv.y/h); // in the letters' own space
  float floorY = .752;
  vec3 col = vec3(0);
  if (p.y > floorY) {
    float d = p.y - floorY, w = noise(vec2(p.x*9., d*46. - t*.5))-.5, w2 = noise(vec2(p.x*30., d*120. + t*.8))-.5;
    vec2 q = vec2(p.x + (w*.016 + w2*.005)*(.25+d*2.6), floorY - d*1.18 + w*.02*d);
    vec4 a = metal(q);
    col *= .55; col = mix(col, a.rgb, a.a*.7*exp(-d*7.));
  } else { vec4 a = metal(p); col = mix(col, a.rgb, a.a); }
  // one red line where the floor starts
  col += vec3(.9,.03,.07)*(exp(-abs(p.y-floorY)*1400.)*.8 + exp(-abs(p.y-floorY)*60.)*.10)*smoothstep(.52,.0,abs(uv.x-.5));
  // the lights come on from left to right
  float on = smoothstep(0., .34, up*1.5 - uv.x - .02); col *= mix(.0, 1., on);
  col += (hash(gl_FragCoord.xy + fract(t))-.5)*.008;
  gl_FragColor = vec4(pow(max(col, 0.), vec3(.86)), 1.);
}`;
  const shader = (kind, text) => { const x = gl.createShader(kind); gl.shaderSource(x, text); gl.compileShader(x); gl.attachShader(prog, x); return x; };
  const prog = gl.createProgram();
  shader(gl.VERTEX_SHADER, 'attribute vec2 p; void main(){ gl_Position = vec4(p, 0., 1.); }');
  const fs = shader(gl.FRAGMENT_SHADER, frag);
  gl.linkProgram(prog);
  if (!gl.getProgramParameter(prog, gl.LINK_STATUS)) { console.warn(gl.getShaderInfoLog(fs)); return; }
  gl.useProgram(prog);
  gl.bindBuffer(gl.ARRAY_BUFFER, gl.createBuffer());
  gl.bufferData(gl.ARRAY_BUFFER, new Float32Array([-1, -1, 3, -1, -1, 3]), gl.STATIC_DRAW);
  gl.enableVertexAttribArray(0); gl.bindAttribLocation(prog, 0, 'p'); gl.vertexAttribPointer(gl.getAttribLocation(prog, 'p'), 2, gl.FLOAT, false, 0, 0);
  const at = Object.fromEntries(['r', 'm', 't', 'up'].map(k => [k, gl.getUniformLocation(prog, k)]));
  const mouse = [-.35, .35], aim = [-.35, .35];
  // An old laptop draws fewer points, and fewer still if frames come late.
  let scale = Math.min(devicePixelRatio || 1, 1.25), seen = false, start = 0, last = 0, slow = 0, odd = false;
  const size = () => { const k = Math.min(scale, 1900 / c.clientWidth); c.width = Math.max(1, c.clientWidth * k); c.height = Math.max(1, c.clientHeight * k); gl.viewport(0, 0, c.width, c.height); };
  const paint = (time, up) => { gl.uniform2f(at.r, c.width, c.height); gl.uniform2f(at.m, ...mouse); gl.uniform1f(at.t, time); gl.uniform1f(at.up, up); gl.drawArrays(gl.TRIANGLES, 0, 3); };
  const frame = now => {
    if (!seen || still.matches) { last = 0; return; }
    start ||= now;
    if (last) { slow = slow * .92 + (now - last) * .08; if (slow > 30 && scale > .75 && now - start > 1500) { scale = Math.max(.75, scale * .8); slow = 16; size(); } }
    last = now;
    requestAnimationFrame(frame);
    if (odd = !odd) return; // 30 pictures a second is plenty
    for (const i of [0, 1]) mouse[i] += (aim[i] - mouse[i]) * .11;
    const s = (now - start) / 1000;
    paint(s + 12, Math.min(1, s / 1.5) ** .8);
  };
  const pic = new Image();
  pic.onload = () => {
    gl.bindTexture(gl.TEXTURE_2D, gl.createTexture());
    gl.pixelStorei(gl.UNPACK_COLORSPACE_CONVERSION_WEBGL, gl.NONE);
    gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGB, gl.RGB, gl.UNSIGNED_BYTE, pic);
    for (const k of [gl.TEXTURE_WRAP_S, gl.TEXTURE_WRAP_T]) gl.texParameteri(gl.TEXTURE_2D, k, gl.CLAMP_TO_EDGE);
    for (const k of [gl.TEXTURE_MIN_FILTER, gl.TEXTURE_MAG_FILTER]) gl.texParameteri(gl.TEXTURE_2D, k, gl.LINEAR);
    c.parentNode.classList.add('live');
    new ResizeObserver(() => { size(); if (still.matches) paint(12, 1); }).observe(c);
    new IntersectionObserver(es => { const was = seen; seen = es[0].isIntersecting; if (seen && !was) requestAnimationFrame(frame); }).observe(c);
  };
  pic.src = 'img/gold-shape.webp';
  addEventListener('pointermove', e => { const b = c.getBoundingClientRect(); aim[0] = ((e.clientX - b.left) / b.width * 2 - 1) * .8; aim[1] = Math.max(-1, Math.min(1, (1 - (e.clientY - b.top) / b.height * 2) * .8)); }, { passive: true });
  window.gold = { paint, size, gl };
})();
