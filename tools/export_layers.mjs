// Makes the car pictures of the app with the approved design's own shaders, so both look the same.
//   node tools/export_layers.mjs x1        → assets/car/x1       (the real model; keep its maker's name, see README.md)
//   node tools/export_layers.mjs standin   → assets/car/standin  (the hand-made shape, free to share)
// It prints an address: open it once in Chrome or Edge. The program ends when the last file is written.
import http from 'node:http';
import fs from 'node:fs';
import path from 'node:path';
import zlib from 'node:zlib';
import { fileURLToPath } from 'node:url';

const root = path.join(path.dirname(fileURLToPath(import.meta.url)), '..'), set = process.argv[2];
if (!['x1', 'standin'].includes(set)) { console.error('say x1 or standin'); process.exit(2); }
const out = path.join(root, 'assets/car', set); fs.mkdirSync(out, { recursive: true });

const crcs = Array.from({ length: 256 }, (_, n) => { for (let k = 0; k < 8; k++) n = n & 1 ? 0xedb88320 ^ (n >>> 1) : n >>> 1; return n >>> 0; });
const crc = (b) => { let c = ~0; for (const x of b) c = crcs[(c ^ x) & 255] ^ (c >>> 8); return ~c >>> 0; };
function png(w, h, rgba) {
  const chunk = (type, d) => { const b = Buffer.alloc(d.length + 12); b.writeUInt32BE(d.length); b.write(type, 4, 'latin1'); d.copy(b, 8); b.writeUInt32BE(crc(b.subarray(4, d.length + 8)), d.length + 8); return b; };
  const head = Buffer.alloc(13); head.writeUInt32BE(w); head.writeUInt32BE(h, 4); head[8] = 8; head[9] = 6;
  const rows = Buffer.alloc((w * 4 + 1) * h); for (let y = 0; y < h; y++) rgba.copy(rows, y * (w * 4 + 1) + 1, y * w * 4, (y + 1) * w * 4);
  return Buffer.concat([Buffer.from([137, 80, 78, 71, 13, 10, 26, 10]), chunk('IHDR', head), chunk('IDAT', zlib.deflateSync(rows, { level: 9 })), chunk('IEND', Buffer.alloc(0))]);
}

// Runs in the browser. Pictures hold premultiplied colour, like the app's screen.
async function work(set) {
  const W = 1280, H = 480, S = 2, Car = customElements.get('ds-car').prototype, model = set === 'x1' ? DS.use('carModel') : null;
  const cv = document.createElement('canvas'); cv.width = W * S; cv.height = H * S;
  const gl = cv.getContext('webgl', { antialias: true, premultipliedAlpha: false, preserveDrawingBuffer: true });
  const program = (vs, fs) => {
    const pr = gl.createProgram(); for (const [t, s] of [[gl.VERTEX_SHADER, vs], [gl.FRAGMENT_SHADER, fs]]) { const o = gl.createShader(t); gl.shaderSource(o, s); gl.compileShader(o); if (!gl.getShaderParameter(o, gl.COMPILE_STATUS)) throw Error(gl.getShaderInfoLog(o)); gl.attachShader(pr, o); }
    gl.linkProgram(pr);
    const set = (o) => { for (const n in o) { const l = gl.getUniformLocation(pr, n), x = o[n]; if (!l || x == null) continue; if (typeof x === 'number') gl.uniform1f(l, x); else if (x.length === 16) gl.uniformMatrix4fv(l, false, x); else gl['uniform' + x.length + 'fv'](l, x); } };
    return { use(o) { gl.useProgram(pr); set(o); }, set, a: (n) => gl.getAttribLocation(pr, n) };
  };
  const arrays = [], buffer = (kind, d) => { arrays.push(d); const b = gl.createBuffer(); gl.bindBuffer(kind, b); gl.bufferData(kind, d, gl.STATIC_DRAW); return b; };
  const point = (at, b, n, type, norm, stride, off) => { if (at < 0) return; gl.bindBuffer(gl.ARRAY_BUFFER, b); gl.enableVertexAttribArray(at); gl.vertexAttribPointer(at, n, type, norm, stride, off); };
  const kit = { gl, program, buffer, point };
  gl.enable(gl.DEPTH_TEST); gl.blendFuncSeparate(gl.SRC_ALPHA, gl.ONE_MINUS_SRC_ALPHA, gl.ONE, gl.ONE_MINUS_SRC_ALPHA);
  const scene = model ? Car._real(kit, model) : Car._standIn(kit), first = arrays.length, fx = Car._effects(kit, model), lines = arrays[first + 2];
  const srgb = (c) => [1, 3, 5].map((i) => parseInt(c.slice(i, i + 2), 16) / 255), lin = (c) => srgb(c).map((x) => Math.pow(x, 2.2));

  // the camera of the design's frame(); src/camera.rs holds the same numbers
  const view = (cam, more) => {
    const { ang, el, zoom, lift } = cam, w = W, h = H, R = 8.6, mid = .74, eye = [R * Math.cos(ang) * Math.cos(el), R * Math.sin(ang) * Math.cos(el), mid + R * Math.sin(el)];
    const f = eye.map((x, i) => ([0, 0, mid][i] - x) / R), sd = [-Math.sin(ang), Math.cos(ang), 0], u = [sd[1] * f[2] - sd[2] * f[1], sd[2] * f[0] - sd[0] * f[2], sd[0] * f[1] - sd[1] * f[0]];
    const F = Math.min(h / 2.35, w / 4.9) / h * 2 * R * zoom, dot = (b) => -(b[0] * eye[0] + b[1] * eye[1] + b[2] * eye[2]), n = 1.5, z = 45, za = (z + n) / (n - z), zb = 2 * z * n / (n - z);
    const depth = [...f, dot(f)], row = [[...sd, dot(sd)].map((x) => x * F * h / w), [...u, dot(u)].map((x, i) => x * F + depth[i] * lift), depth.map((x, i) => -x * za + (i === 3 ? zb : 0)), depth], V = [];
    for (let i = 0; i < 4; i++) for (let j = 0; j < 4; j++) V.push(row[j][i]);
    const project = (p) => { const c = row.map((r) => r[0] * p[0] + r[1] * p[1] + r[2] * p[2] + r[3]); return [(c[0] / c[3] * .5 + .5) * W, (.5 - c[1] / c[3] * .5) * H, c[3]]; };
    return { V, eye, project, aspect: w / h, wide: 5 / h, ink: [1, 1, 1], red: [1, 0, 0], paint: lin('#1560b0'), lit: 0, over: null, travel: 0, wheel: 0, lean: 0, glide: 0, sweep: 0, road: 1, blur: 0, spun: 0, ...more };
  };
  const clear = () => { gl.bindFramebuffer(gl.FRAMEBUFFER, null); gl.viewport(0, 0, W * S, H * S); gl.clearColor(0, 0, 0, 0); gl.depthMask(true); gl.clear(gl.COLOR_BUFFER_BIT | gl.DEPTH_BUFFER_BIT); };
  // a region of the screen, halved with a box filter; `nearest` keeps one sample (for values that must not be averaged)
  const read = (x, y, w, h, nearest) => {
    const big = new Uint8Array(w * h * S * S * 4), o = new Uint8Array(w * h * 4); gl.readPixels(x * S, (H - y - h) * S, w * S, h * S, gl.RGBA, gl.UNSIGNED_BYTE, big);
    for (let j = 0; j < h; j++) for (let i = 0; i < w; i++) for (let c = 0; c < 4; c++) { const at = (a, b) => big[((h * S - 1 - j * S - b) * w * S + i * S + a) * 4 + c]; o[(j * w + i) * 4 + c] = nearest?.includes(c) ? at(0, 0) : (at(0, 0) + at(1, 0) + at(0, 1) + at(1, 1) + 2) >> 2; }
    return o;
  };
  const send = (name, body) => fetch('/save/' + name, { method: 'POST', body }).then((r) => { if (!r.ok) throw Error(name + ' ' + r.status); });

  const FRONT = { ang: .62, el: .2, zoom: .78, lift: .07 }, SIDE = { ang: 1.22, el: .13, zoom: .72, lift: .04 };
  const MODES = [['comfort', 'front', FRONT, .05, '#3d9bff'], ['sport', 'front', FRONT, .16, '#ff4a26'], ['eco', 'side', SIDE, .02, '#2fd6a0']];
  const axles = model ? model.axles : [1.335, -1.335], hub = model ? model.hub : .345, FRAMES = 12, layout = [`frames ${FRAMES}`, `axles ${axles.join(' ')}`, `hub ${hub}`];
  for (const [mode, place, cam, rim, accent] of MODES) {
    const v = view(cam, { glow: lin(accent), tint: srgb(accent), rim }), draw = (wheel, spun) => { clear(); gl.enable(gl.BLEND); const n = { ...v, wheel, spun }; scene.draw(n, () => fx.wheels(n)); };
    draw(0, 0); await send(`${mode}.png?w=${W}&h=${H}`, read(0, 0, W, H));
    const boxes = axles.map((x) => { const p = []; for (let i = 0; i < 48; i++) for (const y of [.63, .92]) p.push(v.project([x + .3 * Math.cos(i * Math.PI / 24), y, hub + .3 * Math.sin(i * Math.PI / 24)])); const xs = p.map((q) => q[0]), ys = p.map((q) => q[1]), x0 = Math.floor(Math.min(...xs)) - 2, y0 = Math.floor(Math.min(...ys)) - 2; return [x0, y0, Math.ceil(Math.max(...xs)) + 2 - x0, Math.ceil(Math.max(...ys)) + 2 - y0]; });
    // one tall picture: for every turn of the wheel the front wheel sharp and blurred, then the rear one
    const w = Math.max(...boxes.map((b) => b[2])), h = Math.max(...boxes.map((b) => b[3])), sheet = new Uint8Array(w * 4 * h * FRAMES * 4);
    for (let k = 0; k < FRAMES; k++) for (const spun of [0, 1]) {
      draw(k / FRAMES * 2 * Math.PI / 5, spun);
      boxes.forEach((b, i) => { const p = read(b[0], b[1], w, h); for (let y = 0; y < h; y++) sheet.set(p.subarray(y * w * 4, (y + 1) * w * 4), ((k * h + y) * w * 4 + (i * 2 + spun) * w) * 4); });
    }
    await send(`${mode}-wheels.png?w=${w * 4}&h=${h * FRAMES}`, sheet);
    layout.push(`${mode} ${w} ${h} ${boxes.map((b) => b[0] + ' ' + b[1]).join(' ')}`);
  }

  // light gliding over the paint: red = where along the light's wave a pixel sits, green = how much light it takes
  const v = view(FRONT), LAMP = 'float s=fract((P.x*1.7+P.y*.4)/6.2831853);gl_FragColor=vec4(s,k*smoothstep(-.15,.6,n.z),0.,1.);';
  const DEPTH = 'gl_FragColor=vec4(floor(1./gl_FragCoord.w*16.)/255.,fract(1./gl_FragCoord.w*16.),0.,1.);';
  const all = (fs) => {
    gl.disable(gl.BLEND); clear();
    if (model) {
      const p = program(`attribute vec4 p;attribute vec2 o;uniform mat4 V;uniform float span,coat;varying vec3 P,N;varying float k;void main(){P=p.xyz*span;k=clamp(p.w*1.4-.15,0.,1.)*coat;N=vec3(o,1.-abs(o.x)-abs(o.y));if(N.z<0.)N.xy=(1.-abs(N.yx))*vec2(N.x<0.?-1.:1.,N.y<0.?-1.:1.);gl_Position=V*vec4(P,1.);}`, `precision highp float;varying vec3 P,N;varying float k;void main(){vec3 n=normalize(N);${fs}}`);
      const pts = buffer(gl.ARRAY_BUFFER, new Uint8Array(model.data, 0, model.points * 12)), idx = buffer(gl.ELEMENT_ARRAY_BUFFER, new Uint8Array(model.data, model.points * 12));
      p.use({ V: v.V, span: model.span }); gl.bindBuffer(gl.ELEMENT_ARRAY_BUFFER, idx);
      for (const part of model.parts) { point(p.a('p'), pts, 4, gl.SHORT, true, 12, part.from * 12); point(p.a('o'), pts, 2, gl.SHORT, true, 12, part.from * 12 + 8); p.set({ coat: part.alpha < 1 ? 1 : part.coat }); gl.drawElements(gl.TRIANGLES, part.count, gl.UNSIGNED_SHORT, part.start * 2); }
    } else {
      const g = customElements.get('ds-car').mesh, p = program('attribute vec3 p,n;attribute float m;uniform mat4 V;varying vec3 P,N;varying float k;void main(){P=p;N=n;k=m<1.5?1.:0.;gl_Position=V*vec4(p,1.);}', `precision highp float;varying vec3 P,N;varying float k;void main(){vec3 n=normalize(N);${fs}}`);
      p.use({ V: v.V }); for (const [k, d, n] of [['p', g.pos, 3], ['n', g.nor, 3], ['m', g.mat, 1]]) point(p.a(k), buffer(gl.ARRAY_BUFFER, d), n, gl.FLOAT, false, 0, 0);
      gl.bindBuffer(gl.ELEMENT_ARRAY_BUFFER, buffer(gl.ELEMENT_ARRAY_BUFFER, g.idx)); gl.drawElements(gl.TRIANGLES, g.idx.length, gl.UNSIGNED_SHORT, 0);
    }
  };
  all(LAMP); await send(`front-paint.png?w=${W}&h=${H}`, read(0, 0, W, H, [0]));

  // air over the body: 11 lines of 81 points, each with its place on the screen and whether the car hides it
  all(DEPTH); const near = read(0, 0, W, H, [0, 1, 2, 3]), air = [], N = 80, L = lines.length / 9 / 6 / N;
  for (let l = 0; l < L; l++) for (let i = 0; i <= N; i++) {
    const at = i < N ? (l * N + i) * 54 : (l * N + N - 1) * 54 + 9, [x, y, d] = v.project([lines[at], lines[at + 1], lines[at + 2]]), px = (Math.min(H - 1, Math.max(0, Math.round(y))) * W + Math.min(W - 1, Math.max(0, Math.round(x)))) * 4;
    air.push(`${x.toFixed(1)} ${y.toFixed(1)} ${near[px + 3] && d > (near[px] + near[px + 1] / 255) / 16 + .02 ? 0 : 1}`);
  }
  layout.push(`air ${L} ${N + 1}`); await send('air.txt', air.join('\n') + '\n'); await send('layout.txt', layout.join('\n') + '\n');
  return fetch('/done', { method: 'POST' });
}

const page = `<!doctype html><meta charset="utf-8"><title>Exporting</title><script src="/design/ds/cockpit/components/bundle.js"></script>${set === 'x1' ? '<script src="/design/car/shared/x1-model.js"></script>' : ''}
<p>Working…</p><script>${work}
const go=()=>work('${set}').then(()=>{document.querySelector('p').textContent='Done'},(e)=>{document.querySelector('p').textContent=e.stack;fetch('/failed',{method:'POST',body:String(e.stack)})});
const wait=setInterval(()=>{if('${set}'!=='x1'||DS.use('carModel')){clearInterval(wait);go()}},100)</script>`;
const server = http.createServer((q, s) => {
  const u = new URL(q.url, 'http://x'), end = (code) => { s.writeHead(code).end(); };
  if (q.method === 'POST') {
    const parts = []; q.on('data', (d) => parts.push(d)); q.on('end', () => {
      const body = Buffer.concat(parts), name = path.basename(u.pathname);
      if (u.pathname === '/failed') { console.error(String(body)); end(200); process.exitCode = 1; server.close(); server.closeAllConnections(); return; }
      if (u.pathname === '/done') { end(200); server.close(); setTimeout(() => server.closeAllConnections(), 200); return; }
      const w = Number(u.searchParams.get('w')), file = w ? png(w, Number(u.searchParams.get('h')), body) : body;
      fs.writeFileSync(path.join(out, name), file); console.log(name, Math.round(file.length / 1024) + ' KB'); end(200);
    }); return;
  }
  if (u.pathname === '/') { s.writeHead(200, { 'content-type': 'text/html' }).end(page); return; }
  const f = path.join(root, decodeURIComponent(u.pathname)); if (!f.startsWith(path.join(root, 'design') + path.sep)) return end(404);
  fs.readFile(f, (e, d) => (e ? end(404) : s.writeHead(200, { 'content-type': 'text/javascript' }).end(d)));
}).listen(0, '127.0.0.1', () => console.log(`open http://127.0.0.1:${server.address().port}/`));
