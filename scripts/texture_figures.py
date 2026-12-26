#!/usr/bin/env python3
"""Bake base color and roughness atlases for the Sculta cast, after rigging."""

from copy import deepcopy
from math import atan2, cos, hypot, sin, tau
from pathlib import Path
import sys

from model_glb import read_glb
from texture_atlas import atlas_layout, atlas_pixels, bake_atlas, line, noise, png


# All recipes modulate the authored paint. The fourth channel multiplies
# roughness in linear space. Metal content stays with the original material.
def enamel(u, v, g):
    # Keep trim on the lower rim. Projecting it at every UV extreme draws
    # false panel seams over the crown and sides of rounded shells.
    edge = 1 - v - 0.075 * (2*u - 1)**4
    value = 0.98 - 0.135*v + 0.028*g
    value -= 0.50 * max(0., 1 - edge * 15) + 0.34 * line(edge, 0.082, 0.014)
    value += 0.13 * line(edge, 0.104, 0.020)
    return value, value, value + 0.025*v, 0.78 + 0.15*g


def mantle(u, v, g):
    # Broad crown and stepped return. Carry a dark arc around both sides.
    seam = v + 0.25 * (2*u-1)**2
    light = 0.99 - 0.14*v + 0.022*g
    light -= 0.64*line(seam, 0.65, 0.072) + 0.29*line(seam, 0.78, 0.029)
    light += 0.12*line(seam, 0.55, 0.04)
    return light, light, light+0.036*v, 0.72+0.17*g


def shawl(u, v, g):
    # A pair of woven petrol bands with a saffron selvedge, visible on the back too.
    hem = v - 0.10*(u-0.5) + 0.018*sin(10*u)
    ink = min(1., 3*line(hem, 0.295, 0.068)) + line(hem, 0.408, 0.022)
    gold = min(1., 2*line(hem, 0.187, 0.045)) + line(v, 0.91, 0.035)
    weave = 0.99 - 0.08*v + 0.043*g + 0.018*cos(45*tau*u)
    return weave-0.85*ink, weave-0.54*ink-0.33*gold, weave-0.36*ink-0.75*gold, 0.96


def breastplate(u, v, g):
    # Follow the ceramic's lower bevel and the underarm cutaways.
    x = abs(2*u-1)
    edge = min(0.90-v-0.38*max(0., x-0.32), 0.96-x-0.37*abs(v-0.50))
    panel = 0.88 + 0.10*line(x, 0., 0.86) - 0.10*v + 0.024*g
    panel -= 0.18*line(edge, 0., 0.14) + 0.44*line(edge, 0.025, 0.014)
    panel += 0.14*line(edge, 0.052, 0.019)
    # A pair of countersunk fasteners set in the wide part of the shell.
    r = hypot((x-0.69)*0.82, v-0.59)
    if r < 0.025:
        panel = 0.36 + 0.35*line(r, 0.016, 0.006)
    return panel, panel, panel+0.02, 0.83 + 0.09*g


def leg_shell(u, v, g):
    x = abs(2*u-1)
    inset = x + 0.21*v
    value = 0.98 - 0.18*v - 0.15*x*x + 0.026*g
    value -= 0.46*line(inset, 0.82, 0.032) + 0.25*line(v, 0.08, 0.020)
    value += 0.12*line(inset, 0.77, 0.036)
    return value, value, value+0.02, 0.78 + 0.15*g


def visor(u, v, g):
    # A cool sky band above a dark horizon and two narrow reflected windows.
    horizon = v + 0.33*(u-0.5)**2
    sky = min(1., max(0., (0.61-horizon)*10))
    streak = line(u+0.19*v, 0.38, 0.078) + 0.5*line(u+0.19*v, 0.49, 0.020)
    streak += 0.53 * line(u+0.19*v, 0.86, 0.061)
    edge = min(1-v, u, 1-u, v)
    value = 0.34 + 0.48*sky + 0.56*streak + 0.24*line(horizon, 0.82, 0.22)
    value += 0.20*line(horizon, 0.585, 0.013) + 0.33*line(edge, 0.081, 0.012)
    value *= 0.47 + 0.53*min(1., 10*edge)
    return value-0.09, value, value+0.12, 0.61


def eye(u, v, g):
    # Set the iris a little high, half under the lid. Shade the sclera towards
    # the corners. The eyeball is 1.64 times as wide as it is tall.
    x, y = 1.64*(u-0.5), v-0.47
    radius = hypot(x, y)
    if hypot(x+0.105, y+0.115) < 0.060:
        return 1., 1., 0.98, 0.5
    if radius < 0.155:
        return 0.070, 0.050, 0.042, 0.67
    if radius < 0.335:
        value = 0.34 + 0.42*(v-0.30) - 0.20*line(radius, 0.335, 0.06)
        return value, value*0.66, value*0.42, 0.70
    light = 0.97 - 0.42*abs(u-0.5) - 0.40*max(0., 0.42-v)
    return light, light*0.965, light*0.92, 0.81


def lips(u, v, g):
    # The mouth line follows the upturned corners of the lofted lips.
    crease = 0.60 - 0.50*(2*u-1)**2
    value = 0.98 - 0.42*line(v, crease, 0.10) - 0.08*max(0., crease-v)
    return value, value, value, 0.91


def face(u, v, g):
    # Bind-space landmarks, measured up from the chin to the hairline.
    cheek = line(abs(u-0.50), 0.27, 0.19)*line(v, 0.61, 0.15)
    orbit = line(abs(u-0.50), 0.21, 0.17)*line(v, 0.47, 0.095)
    under_nose = line(u, 0.50, 0.105)*line(v, 0.65, 0.041)
    value = 0.99 - 0.15*v**3 - 0.06*orbit - 0.10*under_nose + 0.03*g
    return value+0.03*cheek, value-0.085*cheek, value-0.075*cheek, 0.99


def canvas(u, v, g):
    # Flap seam and short broken stitches on the field pouches.
    fold = 0.36 + 0.065*line(u, 0.5, 0.5)
    flap = line(v, fold, 0.034)
    stitch = line(v, fold-0.054, 0.016)*max(0., sin(tau*10*u))
    value = 0.83 + 0.13*g - 0.36*flap + 0.19*stitch + (0.11 if v < fold else 0.)
    return value, value, value-0.025, 0.94


def twill(u, v, g):
    # Diagonal twill over wider, soft dye variations and a doubled hem.
    thread = 0.026*sin(tau*(31*u+22*v)) + 0.016*cos(tau*(43*v-15*u))
    edge = 1-v
    seam = 0.25*line(edge, 0.067, 0.017) - 0.14*line(edge, 0.087, 0.012)
    value = 0.93 + thread + 0.059*g + 0.10*noise(u*6, v*10) - seam - 0.10*v
    return value, value, value+0.018, 0.98 + 0.15*g


def crease(v, centre, width):
    # A shallow trough and a highlight on the lip facing the sky.
    return 0.09*line(v, centre-width, width) - 0.16*line(v, centre, width)


def trousers(u, v, g):
    r, green, b, rough = twill(u, v, g)
    x = u-0.5
    folds = crease(v, 0.45-0.08*x, 0.018) + crease(v, 0.51+0.12*x, 0.015)
    folds += crease(v, 0.62-0.045*cos(tau*x), 0.018) + crease(v, 0.83+0.05*x, 0.022)
    seam = line(abs(x), 0.272 - 0.08*v, 0.011)
    tint = folds - 0.17*seam - 0.17*max(0., 1-5*v)
    return r+tint, green+tint, b+tint, rough


def sleeve(u, v, g):
    r, green, b, rough = twill(u, v, g)
    x = u-0.5
    folds = crease(v, 0.49+0.10*x, 0.024) + crease(v, 0.56-0.15*x, 0.018)
    folds += crease(v, 0.66+0.08*x, 0.024) + crease(v, 0.82-0.08*x, 0.025)
    cuff = 0.37*line(v, 0.932, 0.012) + 0.18*line(v, 0.901, 0.008)
    return r+folds-cuff, green+folds-cuff, b+folds-cuff, rough


def field_coat(u, v, g):
    r, green, b, rough = twill(u, v, g)
    x = abs(u-0.50)
    folds = crease(v, 0.48+0.18*x, 0.03) + crease(v, 0.55-0.10*x, 0.021)
    placket = 0.36*line(x, 0.034, 0.012) + 0.10*line(x, 0.018, 0.008)
    studs = line(x, 0., 0.022)*max(0., cos(tau*8*v))**8
    tint = folds - placket - 0.15*line(x, 0.29, 0.012)
    return r+tint, green+tint+0.32*studs, b+tint+0.28*studs, rough


def respirator(u, v, g):
    x = abs(u-0.5)
    value = 0.89 + 0.07*g - 0.18*v - 0.35*line(x, 0.075+0.20*v, 0.017)
    value -= 0.31*line(v, 0.49+0.4*x, 0.020)
    return value, value, value+0.03, 0.87


def cartridge(u, v, g):
    radius = hypot(u-0.5, v-0.5)
    rim = 0.96 - 0.54*line(radius, 0.37, 0.040)
    value = rim if radius > 0.33 else 0.28 + 0.41*line((v*7)%1, 0.5, 0.29)
    return value, value, value+0.025, 0.82


def leather(u, v, g):
    edge = min(u, 1-u, v, 1-v)
    stitch = line(edge, 0.10, 0.018) * max(0., sin(tau*13*(u+v)))
    value = 0.83 + 0.16*noise(u*19, v*19) + 0.16*g + 0.28*stitch
    value -= 0.24*line(edge, 0.06, 0.024)
    return value, value*0.97, value*0.92, 0.83 + 0.24*g


def gasket(u, v, g):
    value = 0.69 + 0.092*sin(tau*12*v) + 0.045*g
    return value, value, value, 0.90 + 0.12*g


def complexion(u, v, g):
    cheek = line(abs(u-0.5), 0.26, 0.25)*line(v, 0.56, 0.18)
    value = 0.97 - 0.16*v*v + 0.034*g
    return value + 0.06*cheek, value-0.16*cheek, value-0.12*cheek, 0.97


def bare_skin(u, v, g):
    # Neck, ears, lids and hands take no blush. Only the cheeks do.
    value = 0.97 - 0.07*v*v + 0.026*g
    return value, value-0.012, value-0.012, 0.97


def hair(u, v, g):
    # Soft, uneven locks. Regular stripes read as corduroy up close.
    lock = u + 0.22*v*v + 0.05*noise(4*u, 3*v)
    value = 0.90 + 0.11*noise(17*lock, 2.2*v) + 0.09*noise(43*lock, 3*v) + 0.04*g
    return value, value, value, 0.92


def marbled(u, v, g):
    cloud = noise(7*u, 10*v)
    veins = line(u + 0.15*cloud + 0.055*sin(v*10), 0.38, 0.024)
    veins += line(u + 0.13*cloud - 0.08*sin(v*8), 0.70, 0.014)
    value = 0.91 + 0.25*cloud + 0.055*g
    return value-0.15*veins, value-0.08-0.26*veins, value-0.07*veins, 0.78 + cloud*0.24


def chitin(u, v, g):
    striation = sin(64*(u+0.21*v) + 3*sin(9*v))
    value = 0.77 + 0.13*striation + 0.13*g
    return value, value-0.09, value+0.075, 0.55 + 0.22*striation


def hide(u, v, g):
    # Cold pools of pigment beneath a warm, flecked surface.
    spot = noise(14*u, 11*v)
    pool = noise(5*u, 5*v)
    value = 0.80 + 0.38*pool + 0.29*spot + 0.14*g
    return value+0.14*spot, value, value-0.24*pool, 0.78+0.30*spot


def shell(u, v, g):
    # A pale growing rim, dark crease and clusters of mineral deposits.
    mottling = 0.35*noise(11*u, 7*v) + 0.23*noise(27*u, 18*v)
    rim = v + 0.034*sin(16*u) + 0.05*mottling
    band = line(rim, 0.84, 0.095)
    value = 0.88 + mottling + 0.12*g - 0.39*line(rim, 0.715, 0.035)
    return value+0.24*band, value+0.14*band, value-0.10*band, 0.76 + mottling


def watching_eye(u, v, g):
    # Pearl sclera, amber radial fibres and a dark limbal ring. The eye
    # rotates as a single mesh so the iris follows the gaze.
    x, y = 2*u-1, 2*v-1
    r, a = hypot(x, y), atan2(y, x)
    if hypot(x+0.17, y+0.23) < 0.089 or hypot(x+0.043, y+0.31) < 0.026:
        return 1., 1., 0.98, 0.32
    if r < 0.32:
        return 0.058, 0.045, 0.067, 0.57
    if r < 0.62:
        fibre = 0.13*sin(48*a + 2*sin(16*a) + 8*r) + 0.12*g
        value = 0.98 + fibre + 0.13*y - 0.68*line(r, 0.60, 0.085)
        return value, value*0.68, value*0.22, 0.54
    value = 0.96 - 0.33*r**5 + 0.09*noise(12*u, 9*v) + 0.024*g
    return value, value-0.04, value-0.13, 0.85


def iris(u, v, g):
    r = hypot(u-0.5, v-0.5)
    if hypot(u-0.425, v-0.395) < 0.068:
        return 1., 1., 0.96, 0.25
    if hypot((u-0.5)*1.65, v-0.5) < 0.18:
        return 0.055, 0.027, 0.062, 0.43
    ring = line(r, 0.26, 0.12)
    value = 0.96 - 0.58*line(r, 0.32, 0.056) - 0.22*ring
    return value-0.13*ring, value, value+0.12*ring, 0.46


def ceramic(u, v, g):
    # Fine speckle under the glaze of the clinic case.
    value = 0.98 + 0.045*g - 0.09*v
    return value, value, value+0.02, 0.51+0.11*g


def ribbed(u, v, g):
    rib = sin(48*tau*u)
    value = 0.86+0.10*rib+0.04*g
    return value, value, value, 0.74-0.14*rib


FINISHES = {
    ceramic: ("clinic case", "clinic jade"),
    ribbed: ("receiver housing",),
    enamel: ("cream armor", "armor enamel", "patrol enamel", "recon enamel", "patrol stripe", "kit enamel",
             "salvaged shoulder plating", "worn ceramic respirator"),
    visor: ("pale face shield", "smoked visor", "lens"),
    trousers: ("trousers",),
    twill: ("uniform", "jacket lining", "field webbing", "canvas webbing", "role and status", "scarf wool"),
    leather: ("boot leather", "satchel", "satchel flap"),
    gasket: ("dark composite", "rubber sole"),
    complexion: ("skin",),
    lips: ("lips",),
    hair: ("hair",),
    marbled: ("pale skin",),
    chitin: ("chitin",),
    shell: ("overlapping olive shell",),
    hide: ("silt-stained hide", "sand-colored folds"),
    iris: ("clouded eye",),
    watching_eye: ("watching eye",),
}
SURFACES = {name: recipe for recipe, names in FINISHES.items() for name in names}


def project(recipe, x, y, z):
    # Work in bind space so a sleeve's weave stays on the cloth as the skeleton moves.
    if recipe == shell:
        return x, 0.73*z + 0.27*(1-y)
    if recipe == hide:
        return 0.84*x + 0.16*y, 0.54*z + 0.46*(1-y)
    if recipe in (twill, leather, chitin, marbled, trousers, sleeve):
        return 0.76*x + 0.24*z, 1-y
    return x, 1-y


def abraded(recipe):
    # A broad patch of road dust interrupted by short, frayed creases.
    def worn(u, v, g):
        r, green, b, rough = recipe(u, v, g)
        drift = noise(10*u, 11*v)
        radius = hypot(u-0.43, v-0.52) + 0.25*drift + 0.10*g
        dust = min(1., max(0., (0.46-radius)*4))
        scratch = v+0.52*u+0.044*drift+0.012*g
        cut = max(line(scratch, y, width) for y, width in
                  ((0.65, 0.020), (0.72, 0.042), (0.82, 0.014)))
        edge = line(scratch, 0.756, 0.015)
        tone = 1. - dust*(0.38 + 0.42*drift + 0.22*g + 0.65*cut - 0.58*edge)
        return r*tone+0.056*dust, green*tone, b*tone, rough
    return worn


def bake(path, wear_only=False):
    doc, data = read_glb(path)
    civilian = any(mesh["name"] == "mouth" for mesh in doc["meshes"])
    if civilian:
        # BoneDry gives each part its own material, but Sculta shares them. Split
        # them, or the Window's hair would take the finish of its eyes.
        paints = doc["materials"]
        parts = [part for mesh in doc["meshes"] for part in mesh["primitives"]]
        doc["materials"] = [deepcopy(paints[part["material"]]) for part in parts]
        for index, part in enumerate(parts):
            part["material"] = index
    recipes = [SURFACES.get(m["name"]) for m in doc["materials"]]
    # BoneDry gives the eyes the same pigment as the brows and the enemy
    # goggles the same pigment as the boots. Use their own glass finishes.
    for mesh in doc["meshes"]:
        for part in mesh["primitives"]:
            index = part["material"]
            pbr = doc["materials"][index]["pbrMetallicRoughness"]
            if mesh["name"] in ("left_plate", "right_plate") and path.stem == "squad":
                recipes[index] = mantle
            elif mesh["name"] == "scarf":
                recipes[index] = shawl
            elif mesh["name"] == "chest":
                recipes[index] = breastplate
            elif mesh["name"] in ("left_shin", "right_shin", "left_bracer", "right_bracer"):
                recipes[index] = leg_shell
            elif mesh["name"] in ("left_sleeve", "right_sleeve") and "skins" in doc:
                recipes[index] = sleeve
            elif mesh["name"] == "outer_coat":
                recipes[index] = field_coat
            elif mesh["name"] == "mask":
                recipes[index] = respirator
            elif mesh["name"] in ("left_filter", "right_filter"):
                recipes[index] = cartridge
            elif mesh["name"] in ("left_eye", "right_eye"):
                recipes[index] = eye
                pbr.update(baseColorFactor=[1., 1., 1., 1.], roughnessFactor=0.35)
            elif mesh["name"] == "head" and recipes[index] == complexion:
                recipes[index] = face
            elif recipes[index] == complexion and civilian:
                recipes[index] = bare_skin
            elif mesh["name"] in ("left_pack", "right_pack", "pack"):
                recipes[index] = canvas
            elif mesh["name"] == "lenses":
                recipes[index] = visor
                pbr.update(baseColorFactor=[0.051, 0.093, 0.10, 1.], roughnessFactor=0.31)
    for material in doc["materials"]:
        if material["name"] in ("smoked visor", "pale face shield"):
            pbr = material["pbrMetallicRoughness"]
            gain = 3.4 if material["name"] == "smoked visor" else 1.42
            pbr["baseColorFactor"][:3] = [min(1., c*gain) for c in pbr["baseColorFactor"][:3]]
    if path.stem in ("squad", "enemy"):
        # Keep exactly the same material order and UV gutters as the clean GLB.
        tiles, columns, rows = atlas_layout(recipes)
        pixels = atlas_pixels([abraded(t) for t in tiles], columns, rows, 0)
        path.with_name(path.stem+"-worn.png").write_bytes(png(pixels))
    if not wear_only:
        bake_atlas(path, doc, data, recipes, project)


if __name__ == "__main__":
    wear_only = sys.argv[1:2] == ["--wear-only"]
    for filename in sys.argv[2 if wear_only else 1:]:
        bake(Path(filename), wear_only)
