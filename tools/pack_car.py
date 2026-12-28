"""Pack the painted X1 for the design mockup: far fewer triangles, one script file.

Run:    blender --factory-startup -b assets/car-model/x1-misano.blend -P tools/pack_car.py
Writes: design/car/shared/x1-model.js   (kept out of git, like the model itself)
Axes there: x forward, y left, z up, metres, centred on the car.
"""
import base64
import json
import math
import os
import random
import runpy
import time
import zlib

import bmesh
import bpy
import numpy as np
from mathutils import Vector
from mathutils.bvhtree import BVHTree

HERE = os.path.dirname(os.path.abspath(__file__))
OUT = os.path.join(HERE, "..", "design", "car", "shared", "x1-model.js")
PAINT = runpy.run_path(os.path.join(HERE, "paint_car.py"), run_name="paint")
PARTS, lin = PAINT["PARTS"], PAINT["lin"]

# Triangles to keep per part; a part not listed keeps them all.
KEEP = {
    "body": 52000, "bonnet": 6000, "chrome": 20000, "chrome_bump": 1500, "black_shiny": 26000, "black_matt": 12000,
    "black": 5000, "rims": 24000, "silver": 9000, "silver_d": 4000, "tire_mat3": 9000, "brake_caliper": 4000,
    "brakes1": 2400, "interior": 9000, "lights": 12000, "glass": 7000, "d_glass": 3000, "vd_glass": 1500,
    "r_glass": 7000, "material": 8000, "d_red": 5000, "logo": 1500,
}
SPIN = {"rims", "silver", "tire_mat3"}  # parts that turn with the wheels; so does every small "<part>_hub"
SPAN = 2.4  # metres covered by a 16-bit position, each way
t0 = time.time()


def say(*a):
    print("[pack %5.1fs]" % (time.time() - t0), *a, flush=True)


def source():
    """Every triangle of the file, by part: positions and smooth normals of its three corners."""
    parts = {}
    for obj in bpy.context.scene.objects:
        if obj.type != "MESH":
            continue
        me = obj.data
        me.calc_loop_triangles()
        name = "bonnet" if "me_153_body" in obj.name else me.materials[0].name
        co = np.empty(len(me.vertices) * 3, np.float32)
        me.vertices.foreach_get("co", co)
        no = np.empty(len(me.loops) * 3, np.float32)
        me.corner_normals.foreach_get("vector", no)
        tv = np.empty(len(me.loop_triangles) * 3, np.int32)
        me.loop_triangles.foreach_get("vertices", tv)
        tl = np.empty(len(me.loop_triangles) * 3, np.int32)
        me.loop_triangles.foreach_get("loops", tl)
        m = np.array(obj.matrix_world)
        co = co.reshape(-1, 3) @ m[:3, :3].T + m[:3, 3]
        no = no.reshape(-1, 3) @ np.linalg.inv(m[:3, :3])
        no /= np.maximum(np.linalg.norm(no, axis=1, keepdims=True), 1e-9)
        size, mid = co.max(0) - co.min(0), (co.max(0) + co.min(0)) / 2
        off = min(np.hypot(mid[1] - y, mid[2] - 0.355) for y in (1.2865, -1.384))  # to the nearest axle, model axes
        if name not in SPIN and size.max() < 0.1 and abs(mid[0]) > 0.875 and off < 0.25:  # centre caps and the stripes on the rims
            name += "_hub"
        turn = np.array([[0, -1, 0], [1, 0, 0], [0, 0, 1]])  # the file's front is -Y
        parts.setdefault(name, []).append(((co @ turn.T)[tv].reshape(-1, 3, 3), (no @ turn.T)[tl].reshape(-1, 3, 3)))
    out = {k: (np.concatenate([a for a, _ in v]), np.concatenate([b for _, b in v])) for k, v in parts.items()}
    pts = np.concatenate([a.reshape(-1, 3) for a, _ in out.values()])
    mid = (pts.min(0) + pts.max(0)) / 2
    mid[2] = pts[:, 2].min()
    return {k: ((a - mid).astype(np.float32), b) for k, (a, b) in out.items()}


def fewer(name, tris):
    """Weld, then collapse edges down to the part's budget."""
    me = bpy.data.meshes.new(name)
    me.from_pydata(tris.reshape(-1, 3).tolist(), [], np.arange(len(tris) * 3).reshape(-1, 3).tolist())
    bm = bmesh.new()
    bm.from_mesh(me)
    bmesh.ops.remove_doubles(bm, verts=bm.verts, dist=1e-4)
    bm.to_mesh(me)
    bm.free()
    obj = bpy.data.objects.new(name, me)
    bpy.context.scene.collection.objects.link(obj)
    ratio = KEEP.get(name, len(tris)) / max(1, len(me.polygons))
    if ratio < 1:
        mod = obj.modifiers.new("fewer", "DECIMATE")
        mod.ratio, mod.use_collapse_triangulate = ratio, True
    done = obj.evaluated_get(bpy.context.evaluated_depsgraph_get()).to_mesh()
    done.calc_loop_triangles()
    co = np.empty(len(done.vertices) * 3, np.float32)
    done.vertices.foreach_get("co", co)
    tv = np.empty(len(done.loop_triangles) * 3, np.int32)
    done.loop_triangles.foreach_get("vertices", tv)
    return co.reshape(-1, 3)[tv].reshape(-1, 3, 3)


def smooth(tris, src, src_no):
    """Take the detailed model's smooth normals, so big panels still reflect like the original."""
    tree = BVHTree.FromPolygons(src.reshape(-1, 3).tolist(), np.arange(len(src) * 3).reshape(-1, 3).tolist())
    face = np.cross(tris[:, 1] - tris[:, 0], tris[:, 2] - tris[:, 0])
    face /= np.maximum(np.linalg.norm(face, axis=1, keepdims=True), 1e-12)
    ask = (tris * 0.97 + tris.mean(1, keepdims=True) * 0.03).reshape(-1, 3)
    hits = [tree.find_nearest(Vector(p)) for p in ask.tolist()]
    idx = np.array([h[2] for h in hits])
    loc = np.array([h[0][:] for h in hits])
    a, b, c = src[idx, 0], src[idx, 1], src[idx, 2]
    area = lambda p, q, r: np.linalg.norm(np.cross(q - p, r - p), axis=1)
    w = np.stack([area(loc, b, c), area(loc, a, c), area(loc, a, b)], 1)
    w /= np.maximum(w.sum(1, keepdims=True), 1e-15)
    no = (src_no[idx] * w[:, :, None]).sum(1)
    own = np.repeat(face, 3, 0)
    dot = (no * own).sum(1)
    own[dot < 0] *= -1
    bad = (np.abs(dot) < 0.3) | (np.linalg.norm(no, axis=1) < 0.2)
    no[bad] = own[bad]
    no /= np.maximum(np.linalg.norm(no, axis=1, keepdims=True), 1e-9)
    # corners that meet at one spot share a normal unless there is a real edge between them
    spots = {}
    for i, p in enumerate(map(tuple, np.round(tris.reshape(-1, 3), 5).tolist())):
        groups = spots.setdefault(p, [])
        for g in groups:
            if no[i] @ no[g[0]] > 0.88:
                g.append(i)
                break
        else:
            groups.append([i])
    for groups in spots.values():
        for g in groups:
            m = no[g].sum(0)
            no[g] = m / np.linalg.norm(m)
    return no


def shade(points, normals, tree, rays=20, reach=0.5):
    """How open each point is to the sky and floor: dark grilles, wheel arches, panel gaps."""
    rnd = random.Random(1)
    dirs = []
    for _ in range(rays):
        r, a = math.sqrt(rnd.random()), rnd.random() * 2 * math.pi
        dirs.append((r * math.cos(a), r * math.sin(a), math.sqrt(1 - r * r)))
    out = np.empty(len(points), np.float32)
    for i, (p, n) in enumerate(zip(points.tolist(), normals.tolist())):
        n = Vector(n)
        t = n.orthogonal().normalized()
        b = n.cross(t)
        o = Vector(p) + n * 0.004
        light = 0.0
        for x, y, z in dirs:
            d = tree.ray_cast(o, t * x + b * y + n * z, reach)[3]
            light += 1 if d is None else d / reach * 0.6
        out[i] = light / rays
    return out


def even(p, ao, axles, hub):
    """A turning part must not carry a shadow around with it: same distance from the axle, same shade."""
    x = np.where(p[:, 0] > 0, axles[0], axles[1])
    ring = np.round(np.stack([np.hypot(p[:, 0] - x, p[:, 2] - hub), np.abs(p[:, 1])], 1), 2)
    _, group = np.unique(ring, axis=0, return_inverse=True)
    group = group.reshape(-1)
    return (np.bincount(group, ao) / np.bincount(group))[group]


def octa(n):
    """A direction in two numbers."""
    n = n / np.abs(n).sum(1, keepdims=True)
    fold = (1 - np.abs(n[:, [1, 0]])) * np.where(n[:, :2] >= 0, 1, -1)
    return np.where(n[:, 2:3] < 0, fold, n[:, :2])


src = source()
say("read", sum(len(a) for a, _ in src.values()), "triangles")
mesh = {}
for name, (tris, no) in src.items():
    small = fewer(name, tris)
    n = smooth(small, tris, no)
    key = np.concatenate([np.round(small.reshape(-1, 3) / SPAN * 32767), np.round(octa(n) * 1023)], 1).astype(np.int32)
    _, first, index = np.unique(key, axis=0, return_index=True, return_inverse=True)
    assert len(first) < 65536, name
    mesh[name] = (small.reshape(-1, 3)[first], n[first], index.reshape(-1))
say("kept", sum(len(i) for *_, i in mesh.values()) // 3, "triangles,", sum(len(p) for p, *_ in mesh.values()), "points")

tyres = mesh["tire_mat3"][0]
front, back = tyres[tyres[:, 0] > 0], tyres[tyres[:, 0] < 0]
axles = [float((t[:, 0].min() + t[:, 0].max()) / 2) for t in (front, back)]
hub = float(tyres[:, 2].max() / 2)
say("axles", np.round(axles, 3).tolist(), "wheel radius", round(hub, 3))

clear = {k for k, v in PARTS.items() if v[3].get("Alpha", 1) < 1 or "Transmission Weight" in v[3]}
verts, polys = [[-9, -9, 0], [9, -9, 0], [9, 9, 0], [-9, 9, 0]], [[0, 1, 2], [0, 2, 3]]
for name, (p, _, i) in mesh.items():
    if name not in clear:
        polys += (i.reshape(-1, 3) + len(verts)).tolist()
        verts += p.tolist()
tree = BVHTree.FromPolygons(verts, polys)

points, index, table = [], [], []
for name, (p, n, i) in sorted(mesh.items(), key=lambda kv: kv[0] in clear):
    turns = name in SPIN or name.endswith("_hub")
    ao = np.ones(len(p)) if name in clear else shade(p, n, tree)
    if turns:
        ao = even(p, ao, axles, hub)
    row = np.concatenate([p / SPAN, ao[:, None], octa(n)], 1)
    colour, metal, rough, extra = PARTS["body" if name == "bonnet" else name.removesuffix("_hub")]
    table.append({
        "name": name, "from": sum(map(len, points)), "start": sum(map(len, index)), "count": len(i),
        "colour": None if name in ("body", "bonnet") else [round(x, 4) for x in lin(colour)[:3]],
        "metal": metal, "rough": rough, "alpha": 0.25 if "Transmission Weight" in extra else extra.get("Alpha", 1),
        "coat": extra.get("Coat Weight", 0), "spin": turns,
    })
    points.append(np.round(np.clip(row, -1, 1) * 32767).astype("<i2"))
    index.append(i.astype("<u2"))
say("shaded")

p, i = np.concatenate(points), np.concatenate(index)
size = np.abs(p[:, :3]).max(0) / 32767 * SPAN
raw = p.tobytes() + i.tobytes()
head = {"span": SPAN, "points": len(p), "axles": [round(a, 4) for a in axles], "hub": round(hub, 4), "parts": table}
with open(OUT, "w", encoding="ascii", newline="\n") as f:
    f.write("// Generated by tools/pack_car.py. Private: the 3D model's licence is unclear, never share or commit this file.\n")
    f.write("(self.DS = self.DS || []).push(async function (ds) {\n  const head = %s;\n" % json.dumps(head, separators=(",", ":")))
    f.write("  const zip = Uint8Array.from(atob('%s'), (c) => c.charCodeAt(0));\n" % base64.b64encode(zlib.compress(raw, 9)).decode())
    f.write("  const data = await new Response(new Blob([zip]).stream().pipeThrough(new DecompressionStream('deflate'))).arrayBuffer();\n")
    f.write("  ds.provide('carModel', { ...head, data });\n});\n")
say("wrote", os.path.getsize(OUT) // 1024, "KB; half length, half width, height:", size.round(3).tolist())
assert 2.1 < size[0] < 2.3 and 0.95 < size[1] < 1.1 and 1.55 < size[2] < 1.75, "the car's size is wrong"
