"""Paint the X1 in Misano Blue. Runs inside Blender (connector, or `blender -b -P tools/paint_car.py`).

Reads  assets/car-model/x1-original.glb   (never written)
Writes assets/car-model/x1-misano.blend, x1-misano.glb, x1-misano.png
"""
import math
import os

import bpy
from mathutils import Vector

ROOT = os.environ.get("BMW_ROOT", os.getcwd())  # Blender rarely starts in the project: set BMW_ROOT to it
DIR = os.path.join(ROOT, "assets", "car-model")
OUT = os.path.join(DIR, "x1-misano")


def lin(hex_):
    """sRGB hex -> the linear colour Blender wants."""
    c = [int(hex_[i:i + 2], 16) / 255 for i in (1, 3, 5)]
    return (*[x / 12.92 if x <= 0.04045 else ((x + 0.055) / 1.055) ** 2.4 for x in c], 1)


# name: (colour, metallic, roughness, extra Principled inputs)
GLASS = {"Transmission Weight": 1.0, "IOR": 1.45}
PARTS = {
    "body": ("#1560b0", 0.75, 0.32, {"Coat Weight": 1.0, "Coat Roughness": 0.03}),  # Misano Blue, approximate
    "black": ("#0a0a0b", 0, 0.45, {}),
    "black_shiny": ("#050506", 0, 0.12, {"Coat Weight": 1.0}),
    "black_matt": ("#121314", 0, 0.7, {}),
    "interior": ("#17181a", 0, 0.75, {}),
    "chrome": ("#d6d9dc", 1, 0.12, {}),
    "chrome_bump": ("#d6d9dc", 1, 0.2, {}),
    "silver": ("#b9bcc0", 1, 0.3, {}),
    "silver_d": ("#6e7276", 1, 0.35, {}),
    "rims": ("#a9adb2", 1, 0.28, {"Coat Weight": 0.6}),
    "brakes1": ("#7d8084", 1, 0.4, {}),
    "brake_caliper": ("#0c3f8f", 0, 0.3, {"Coat Weight": 1.0}),
    "tire_mat3": ("#0d0d0e", 0, 0.85, {}),
    "glass": ("#f2f6fa", 0, 0.03, {"Alpha": 0.12}),  # headlight, fog and reversing lenses; windows are d_glass
    "d_glass": ("#0b0e11", 0, 0.03, {"Alpha": 0.72}),
    "vd_glass": ("#050607", 0, 0.03, {"Alpha": 0.9}),
    "stripe_glass": ("#e8eef5", 0, 0.05, GLASS),
    "lights": ("#e6ebf0", 0.6, 0.12, {"Emission Color": (1, 1, 1, 1), "Emission Strength": 0.5}),
    "r_lights": ("#c3121c", 0, 0.15, {"Coat Weight": 1.0}),
    "r_glass": ("#9c0b14", 0, 0.05, {"Alpha": 0.8, "Coat Weight": 1.0}),
    "stripe_r_glass": ("#b30f19", 0, 0.05, {"Coat Weight": 1.0}),
    "d_red": ("#7c0a11", 0, 0.12, {"Coat Weight": 1.0}),
    "logo": ("#d6d9dc", 1, 0.2, {}),
    "navy": ("#0d2347", 0, 0.25, {}),
    "blue": ("#2f8fd8", 0, 0.25, {}),
    "mpower_logo": ("#d6d9dc", 1, 0.2, {}),
    "plate": ("#e9ebed", 0, 0.5, {}),
    "material": ("#c3121c", 0, 0.2, {"Coat Weight": 1.0}),  # the file's "red": rear lights and M stripes
}


def paint(mat, spec):
    colour, metallic, rough, extra = spec
    mat.use_nodes = True
    bsdf = next(n for n in mat.node_tree.nodes if n.type == "BSDF_PRINCIPLED")
    for name, value in {"Base Color": lin(colour), "Metallic": metallic, "Roughness": rough, **extra}.items():
        socket = bsdf.inputs[name]
        for link in list(socket.links):
            mat.node_tree.links.remove(link)
        socket.default_value = value
    if extra.get("Alpha", 1) < 1:
        mat.surface_render_method = "BLENDED"


def flakes(mat):
    """Metallic flakes under the clear coat. Blender only: the .glb keeps the plain paint."""
    nodes, links = mat.node_tree.nodes, mat.node_tree.links
    bsdf = next(n for n in nodes if n.type == "BSDF_PRINCIPLED")
    coord = nodes.new("ShaderNodeTexCoord")
    cells = nodes.new("ShaderNodeTexVoronoi")
    cells.inputs["Scale"].default_value = 900
    bump = nodes.new("ShaderNodeBump")
    bump.inputs["Strength"].default_value = 0.06
    links.new(coord.outputs["Object"], cells.inputs["Vector"])
    links.new(cells.outputs["Color"], bump.inputs["Height"])
    links.new(bump.outputs["Normal"], bsdf.inputs["Normal"])


def area(name, loc, target, size, watts):
    data = bpy.data.lights.new(name, "AREA")
    data.shape, data.size, data.size_y, data.energy = "RECTANGLE", size[0], size[1], watts
    obj = bpy.data.objects.new(name, data)
    obj.location = loc
    obj.rotation_euler = (Vector(target) - Vector(loc)).to_track_quat("-Z", "Y").to_euler()
    bpy.context.scene.collection.objects.link(obj)


def main():
    scene = bpy.context.scene
    names = {o.name for o in bpy.data.objects}
    if names - {"Cube", "Camera", "Light"}:
        raise RuntimeError("Blender has other work open; save it and start from an empty scene: %s" % sorted(names)[:5])
    for obj in list(bpy.data.objects):
        bpy.data.objects.remove(obj)

    bpy.ops.import_scene.gltf(filepath=os.path.join(DIR, "x1-original.glb"))
    meshes = [o for o in scene.objects if o.type == "MESH"]

    found = {m.name: m for o in meshes for m in o.data.materials if m}
    if missing := set(PARTS) ^ set(found):
        raise RuntimeError("parts without a colour, or colours without a part: %s" % sorted(missing))
    for name, mat in found.items():
        paint(mat, PARTS[name])

    bpy.context.view_layer.update()
    pts = [o.matrix_world @ Vector(c) for o in meshes for c in o.bound_box]
    low = Vector(min(p[i] for p in pts) for i in range(3))
    high = Vector(max(p[i] for p in pts) for i in range(3))
    mid = (low + high) / 2
    print("size m:", [round(x, 3) for x in high - low], "low z:", round(low.z, 3))

    # The glb is the painted car alone: no flakes, camera or lights.
    bpy.ops.export_scene.gltf(filepath=OUT + ".glb", export_format="GLB")
    flakes(found["body"])

    world = scene.world or bpy.data.worlds.new("World")
    scene.world = world
    world.use_nodes = True
    back = next(n for n in world.node_tree.nodes if n.type == "BACKGROUND")
    back.inputs["Color"].default_value = lin("#8fa3bd")
    back.inputs["Strength"].default_value = 0.25
    area("Top", (0, 0, 5), mid, (3, 7), 450)
    area("Left", (-5, -3, 2.2), mid, (5, 1.2), 300)
    area("Right", (5, -3, 2.2), mid, (5, 1.2), 300)

    cam = bpy.data.objects.new("Camera", bpy.data.cameras.new("Camera"))
    cam.data.lens = 60
    turn = math.radians(38)
    cam.location = mid + Vector((math.sin(turn) * 9.2, -math.cos(turn) * 9.2, 1.7))
    cam.rotation_euler = (mid - cam.location).to_track_quat("-Z", "Y").to_euler()
    scene.collection.objects.link(cam)
    scene.camera = cam

    scene.render.engine = "BLENDER_EEVEE"
    scene.eevee.use_raytracing = True
    scene.render.film_transparent = True  # the app draws its own background behind the car
    scene.render.resolution_x, scene.render.resolution_y = 1280, 720
    scene.render.filepath = OUT + ".png"

    bpy.ops.wm.save_as_mainfile(filepath=OUT + ".blend")
    bpy.ops.render.render(write_still=True)
    print("done", OUT)


if __name__ == "__main__":
    main()
