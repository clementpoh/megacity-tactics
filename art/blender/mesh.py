"""One vertex-painted primitive per fitting, in (across, depth, height) tile units."""

from math import cos, sin, tau

import bpy
from mathutils import Vector


class Model:
    def __init__(self, name):
        self.name = name
        self.points, self.faces, self.paint = [], [], []

    def face(self, points, color, reverse=False):
        """Accept one sRGB tint or a colour per corner for baked gradients."""
        start = len(self.points)
        self.points.extend((x, -d, h) for x, d, h in points)
        indices = tuple(range(start, len(self.points)))
        colors = [color] * len(points) if isinstance(color, int) else color
        # Changing handedness reverses winding.
        self.faces.append(indices if reverse else indices[::-1])
        self.paint.extend(colors if reverse else colors[::-1])

    def box(self, center, size, color):
        a, b, c = (s / 2 for s in size)
        x, d, h = center
        path = [(x - a, d - b), (x + a, d - b), (x + a, d + b), (x - a, d + b)]
        base, top = [[(u, v, z) for u, v in path] for z in (h - c, h + c)]
        self.face(top, color)
        self.face(base, color, reverse=True)
        for i in range(4):
            self.face([base[i - 1], base[i], top[i], top[i - 1]], color)

    def rod(self, start, end, radius, color, sides=5):
        a, b = Vector(start), Vector(end)
        axis = (b - a).normalized()
        u = axis.orthogonal().normalized() * radius
        v = axis.cross(u)
        ring = [
            u * cos(tau * j / sides) + v * sin(tau * j / sides) for j in range(sides)
        ]
        for j, r in enumerate(ring):
            self.face([a + ring[j - 1], a + r, b + r, b + ring[j - 1]], color)

    def export(self, folder, budget):
        mesh = bpy.data.meshes.new(self.name)
        mesh.from_pydata(self.points, [], self.faces)
        mesh.update()
        if mesh.validate() or len(mesh.loop_triangles) > budget:
            raise ValueError(f"{self.name} invalid or over {budget} triangles")
        uv = mesh.uv_layers.new()
        tint = mesh.color_attributes.new("Tint", "BYTE_COLOR", "CORNER")
        mesh.color_attributes.active_color = tint
        for face in mesh.polygons:
            # Tile-space UVs reuse Bevy's material maps.
            axes = sorted(range(3), key=lambda i: abs(face.normal[i]))[:2]
            for i in face.loop_indices:
                p = mesh.vertices[mesh.loops[i].vertex_index].co
                uv.data[i].uv = tuple(p[k] for k in sorted(axes))
                rgb = tuple(
                    ((self.paint[i] >> shift) & 255) / 255 for shift in (16, 8, 0)
                )
                tint.data[i].color_srgb = (*rgb, 1.0)
        obj = bpy.data.objects.new(self.name, mesh)
        bpy.context.scene.collection.objects.link(obj)
        bpy.ops.object.select_all(action="DESELECT")
        obj.select_set(True)
        bpy.context.view_layer.objects.active = obj
        bpy.ops.export_scene.gltf(
            filepath=str(folder / (self.name + ".glb")),
            use_selection=True,
            export_vertex_color="ACTIVE",
            export_tangents=True,
            export_yup=True,
            export_format="GLB",
        )
        print(f"{self.name}: {len(mesh.loop_triangles)} triangles")
