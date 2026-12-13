"""Vérifie les dessins des essais (solidcraft-cli plugin test --out DIR) contre le calcul.

Pour chaque cas : volumes de la boîte et du couvercle comparés à leur valeur calculée (ce qui
prouve parois, fond, lèvre, rainure et bourrelet), encombrements, puis le couvercle fermé sur la
boîte (aucun chevauchement) et, avec le clip, le couvercle soulevé de 3 mm pour que le bourrelet
appuie sur la paroi lisse : le chevauchement doit être celui du serrage.

    python verifier.py <cli> <dossier des essais>
"""
import json
import math
import subprocess
import sys
from pathlib import Path

CLI, DIR = sys.argv[1], Path(sys.argv[2])
H, T_WALL, FLOOR, TOP, LIP_H, LIP_W, CLEAR, GRIP, FLAT = 50.0, 2.0, 2.0, 2.0, 8.0, 1.6, 0.2, 0.2, 0.6
ENTRY, CORNER_GAP = math.sqrt(3), 3.0  # flanc d'entrée à 30° (il monte de √3 × la saillie) ; bourrelet arrêté avant les coins
GAP = 10.0

SIZES = {"rect": (50.0, 30.0), "square": (30.0, 30.0), "round": (40.0, 40.0), "oval": (50.0, 30.0)}
TESTS = Path(__file__).parent / "plugins" / "boites" / "tests"
XBAR = (10 - 3 * math.pi) / (12 - 3 * math.pi)  # centre de la section enlevée par un congé, en rayons


def case_params(case):
    """Les réglages du cas, sous leurs clés françaises, avec les valeurs par défaut."""
    p = json.loads((TESTS / f"{case}.json").read_text(encoding="utf-8"))["params"]
    p = {k[:-3] if k.endswith("_en") else k: v for k, v in p.items() if k != "lang"}
    return {"shape": p.get("shape", "rect"), "snap": p.get("snap", False), "lid": p.get("lid", True),
            "corner": p.get("corner", 5.0), "fillet": p.get("fillet", 0.5),
            "divide": p.get("divide", "none"), "nx": p.get("cells_x", 2), "ny": p.get("cells_y", 2),
            "parts": p.get("parts", 4), "d": p.get("divider", 1.2), "dh": p.get("divider_height", 0.0),
            "hinge": p.get("hinge", False) and p.get("lid", True),
            "dir": p.get("slot_dir", "across"), "na": p.get("slots_across", 2), "nl": p.get("slots_along", 1),
            "scoop": p.get("scoop_radius", 5.0) if p.get("scoop", False) and p.get("divide", "none") != "slots" else None}


SLOT_PLAY, RIB_W, RIB_D, PLATE_SIDE, NOTCH_GAP = 0.25, 1.2, 1.2, 0.3, 0.1


def spread(half, n, d):
    """Les centres de n séparateurs d'épaisseur d qui font n + 1 cases égales sur 2·half."""
    w = (2 * half - n * d) / (n + 1)
    return [-half + i * w + (i - 0.5) * d for i in range(1, n + 1)]


def area_rr(hx, hy, r):
    return 4 * hx * hy - (4 - math.pi) * r * r


def per_rr(hx, hy, r, d):
    """Périmètre d'un rectangle arrondi décalé de d vers l'intérieur (coins vifs : en onglet)."""
    return 4 * (hx - d) + 4 * (hy - d) - (8 - 2 * math.pi) * max(r - d, 0.0)


def layout(shape, cp):
    """L'intérieur tel que le plugin doit le faire : hauteur des cloisons, cases creusées et leur
    rayon, glissières, plaques — recalculé ici à partir des règles, sans le code du plugin."""
    kind, a, b, r = SHAPES[shape]
    lid, s = cp["lid"], cp["scoop"]
    highest = H - LIP_H - 0.5 if lid else H - 1.0
    top = highest if cp["divide"] == "none" or not cp["dh"] else FLOOR + cp["dh"]
    if cp["divide"] == "none" and not lid:
        top = H
    ax, by = a - T_WALL, b - T_WALL
    out = {"top": top, "cells": None, "rho": None, "xs": [], "ys": []}
    if kind == "rect":
        ri = max(r - T_WALL, 0.0)
        rho = 0.0 if ri <= 1e-6 else (s + 0.5 if s and ri < s + 0.5 else ri)
        if cp["divide"] == "grid":
            nx, ny, d = cp["nx"], cp["ny"], cp["d"]
            w, h = (2 * ax - (nx - 1) * d) / nx, (2 * by - (ny - 1) * d) / ny
            out["cells"], out["rho"] = [(w / 2, h / 2)] * (nx * ny), rho
        elif cp["divide"] == "none" and s and rho > ri + 1e-9:
            out["cells"], out["rho"] = [(ax, by)], rho
        if cp["divide"] == "slots":
            if cp["dir"] in ("across", "both"):
                out["xs"] = spread(ax, cp["na"], cp["d"])
            if cp["dir"] in ("along", "both"):
                out["ys"] = spread(by, cp["nl"], cp["d"])
    return out


def ellipse_perimeter(a, b):
    h = ((a - b) / (a + b)) ** 2
    return math.pi * (a + b) * (1 + 3 * h / (10 + math.sqrt(4 - 3 * h)))


SHAPES = {}


def area(shape, d):
    """Aire du contour décalé de d vers l'intérieur (formule de Steiner pour l'ovale)."""
    kind, a, b, r = SHAPES[shape]
    if kind == "rect":
        rr = max(r - d, 0.0)
        return 4 * (a - d) * (b - d) - (4 - math.pi) * rr * rr
    if kind == "round":
        return math.pi * (a - d) ** 2
    return math.pi * a * b - ellipse_perimeter(a, b) * d + math.pi * d * d


def perimeter(shape, d):
    """Périmètre du contour décalé de d vers l'intérieur (d négatif : vers l'extérieur)."""
    kind, a, b, r = SHAPES[shape]
    if kind == "rect":
        return 4 * (a - d) + 4 * (b - d) - (8 - 2 * math.pi) * max(r - d, 0.0)
    if kind == "round":
        return 2 * math.pi * (a - d)
    return ellipse_perimeter(a, b) - 2 * math.pi * d


def fillet_volume(shape, d, radius, outward):
    """Volume enlevé par un congé de `radius` sur l'arête du contour décalé de d (Pappus) : la
    section (1 - π/4) r² tourne autour, son centre à XBAR r vers la matière."""
    centre = d + XBAR * radius * (-1 if outward else 1)
    return (1 - math.pi / 4) * radius ** 2 * perimeter(shape, centre)


def ring(shape, base, depth, flat, low, high):
    """Volume ajouté (ou creusé) tout autour par un bourrelet de `base` à `base - depth` : un flanc
    qui monte de `low`, un plat, un flanc qui monte de `high`. Sur un flanc la saillie croît
    linéairement : l'aire moyenne est celle de Simpson (exacte, l'aire étant du second degré)."""
    mean = (area(shape, base) + 4 * area(shape, base - depth / 2) + area(shape, base - depth)) / 6
    return (low + high) * (mean - area(shape, base)) + flat * (area(shape, base - depth) - area(shape, base))


def bead_ends(shape):
    """Où s'arrête le bourrelet d'une boîte carrée ou rectangulaire : à CORNER_GAP des coins de la
    lèvre, en x devant et derrière, en y sur les côtés. None pour une ronde ou une ovale."""
    kind, a, b, r = SHAPES[shape]
    if kind != "rect":
        return None
    lo = T_WALL + CLEAR
    lr = max(r - lo, 0.0)
    return a - lo - lr - CORNER_GAP, b - lo - lr - CORNER_GAP


def bead_profile(z, depth, hb):
    """La saillie du bourrelet à la hauteur z de sa base (0 à hb) : entrée à 30°, plat, 45°."""
    return min(z / ENTRY, depth, hb - z)


def overlap(shape, hinge=False):
    """Volume du bourrelet au-delà de la paroi intérieure (décalage T_WALL), bourrelet hors rainure :
    là où sa saillie dépasse le jeu. Droit (boîte carrée ou rectangulaire) : sur la longueur des
    bouts gardés ; rond ou ovale : tout autour."""
    lo, depth = T_WALL + CLEAR, GRIP + CLEAR
    hb = depth * (1 + ENTRY) + FLAT
    steps, total = 4000, 0.0
    ends = bead_ends(shape)
    for i in range(steps):
        delta = bead_profile((i + 0.5) / steps * hb, depth, hb)
        if delta > CLEAR:
            if ends:
                total += (delta - CLEAR) * hb / steps
            else:
                total += (area(shape, lo - delta) - area(shape, T_WALL)) * hb / steps
    if ends:
        x0, y0 = ends
        total *= 2 * x0 if hinge else 4 * x0 + 4 * y0
    return total


def strip(shape, d, along_x):
    """Aire d'une bande d'épaisseur d qui traverse l'intérieur par le centre, le long d'un axe :
    la corde de la paroi intérieure, au second ordre près autour de l'axe."""
    kind, a, b, r = SHAPES[shape]
    half, other = (a, b) if along_x else (b, a)
    bend = half if kind == "round" else other * other / half  # rayon de courbure au bout de l'axe
    return 2 * (d * (half - T_WALL) - d ** 3 / 24 / (bend - T_WALL))


RK, PLAY, AXIAL, HOLE, PIN, FIN, BAR = 3.0, 0.3, 0.4, 2.1, 1.75, 5.4, 0.5


def hinge_geom(a, b, r, fillet):
    """La charnière telle que le plugin doit la faire, recalculée à partir des règles : charnons
    sur la partie droite de l'arrière moins 1 mm à chaque bout, 5 au-delà de 50 mm, sinon 3."""
    straight = 2 * (a - r) - 2
    n = 5 if straight >= 50 and (straight - 4 * AXIAL) / 5 >= 6 else 3
    k = (straight - (n - 1) * AXIAL) / n
    ya, za = b + RK + PLAY, H + TOP - RK
    f = fillet
    c = (-(RK + PLAY) - f, RK - f)
    rc = math.hypot(*c)
    stop = math.degrees(math.atan2(c[1], c[0]) - math.asin((RK + f) / rc))
    return {"n": n, "k": k, "L": straight, "ya": ya, "za": za, "stop": stop, "nb": (n + 1) // 2, "nl": n // 2}


def arc_pts(r, a0, a1, n=4000):
    return [(r * math.cos(a0 + (a1 - a0) * i / n), r * math.sin(a0 + (a1 - a0) * i / n)) for i in range(n + 1)]


def poly_area(pts):
    return abs(sum(x0 * y1 - x1 * y0 for (x0, y0), (x1, y1) in zip(pts, pts[1:] + pts[:1]))) / 2


def clip_below(pts, ymax):
    """La partie du polygone où y' <= ymax (Sutherland-Hodgman sur un demi-plan)."""
    out = []
    for p0, p1 in zip(pts, pts[1:] + pts[:1]):
        in0, in1 = p0[0] <= ymax, p1[0] <= ymax
        if in0:
            out.append(p0)
        if in0 != in1:
            t = (ymax - p0[0]) / (p1[0] - p0[0])
            out.append((ymax, p0[1] + t * (p1[1] - p0[1])))
    return out


def hinge_volumes(a, b, r, fillet, snap):
    """Ce que la charnière ajoute à la boîte et au couvercle (None pour le couvercle clipsé : le
    dégagement de la lèvre mord dans le bourrelet)."""
    g = hinge_geom(a, b, r, fillet)
    hole = math.pi * (HOLE / 2) ** 2
    w = RK + PLAY + T_WALL / 2
    box_poly = arc_pts(RK, math.pi / 2, math.pi) + [(-w, 0), (-w, -RK - w), (FIN, FIN - RK), (FIN, RK)]
    box_k = poly_area(box_poly) - poly_area(clip_below(box_poly, -(RK + PLAY))) - hole
    zp = RK - TOP
    sx = math.sqrt(RK * RK - zp * zp)
    bar = RK + PLAY + max(BAR, fillet)
    lid_poly = arc_pts(RK, math.atan2(zp, -sx), 2 * math.pi + math.pi / 4) + [(RK * math.sqrt(2) - RK, RK), (-bar, RK), (-bar, zp)]
    lid_k = poly_area(lid_poly) - hole - ((bar - RK - PLAY) * TOP - (1 - math.pi / 4) * fillet ** 2)
    out = {"box": g["nb"] * g["k"] * box_k, "geom": g}
    if snap:
        out["lid"] = None
        return out
    # Le dégagement : dans chaque plan x, la lèvre perd ce qui est plus loin de l'axe que sa face
    # extérieure Y(x) (droite devant, en arc dans les coins) ; au-dessus de l'axe, seulement
    # jusqu'à l'angle de la révolution de ce côté.
    far = g["ya"] + b + 5.0
    up = math.radians(math.floor(math.degrees(math.asin((zp - 0.1) / far)) * 1e3) / 1e3) if zp > 0.2 else 0.0
    hxl, hyl, rl = a - T_WALL - CLEAR, b - T_WALL - CLEAR, max(r - T_WALL - CLEAR, 0.0)

    def removed(Y, Yc):
        """Ce que perd la lèvre dont la face est à Y de l'axe, le contour tourné étant à Yc."""
        def w(z):
            if z <= 0:
                return max(0.0, Y - math.sqrt(Yc * Yc - z * z))
            if up <= 0:
                return 0.0
            return max(0.0, Y - max(math.sqrt(Yc * Yc - z * z), z / math.tan(up)))
        n = 2000
        z0, z1 = zp - LIP_H, zp
        hs = (z1 - z0) / n
        return hs / 3 * sum((1 if i in (0, n) else 4 if i % 2 else 2) * w(z0 + i * hs) for i in range(n + 1))

    eps = 0.03
    swing = 2 * (hxl - rl) * removed(g["ya"] + hyl, g["ya"] + hyl + eps)
    if rl > 0:
        m = 400
        for i in range(m):
            u = rl * (i + 0.5) / m
            base = g["ya"] + hyl - rl
            swing += 2 * removed(base + math.sqrt(rl * rl - u * u), base + math.sqrt((rl + eps) ** 2 - u * u)) * rl / m
    out["lid"] = g["nl"] * g["k"] * lid_k - swing
    return out


def expected(shape, snap, lid, fillet, cp):
    lay = layout(shape, cp)
    top = lay["top"]
    if lay["cells"]:
        cavity = sum(area_rr(hx, hy, lay["rho"]) for hx, hy in lay["cells"]) * (top - FLOOR)
        if top < H:
            cavity += area(shape, T_WALL) * (H - top)
    else:
        cavity = area(shape, T_WALL) * (H - FLOOR)
    box = area(shape, 0) * H - cavity
    s, d = cp["scoop"], cp["d"]
    if cp["divide"] == "grid" and shape in ("round", "oval"):
        if s or cp["parts"] not in (2, 4):
            box = None  # parts en biais ou fond arrondi des parts : pas de formule fermée
        elif box is not None:
            v = strip(shape, d, True) + (strip(shape, d, False) - d * d if cp["parts"] == 4 else 0)
            box += v * (top - FLOOR)
    if box is not None:
        box += 4 * (len(lay["xs"]) + len(lay["ys"])) * RIB_W * RIB_D * (top - FLOOR)
    if box is not None and s:
        sec = (1 - math.pi / 4) * s * s
        if lay["cells"]:
            box += sum(sec * per_rr(hx, hy, lay["rho"], XBAR * s) for hx, hy in lay["cells"])
        else:
            box += sec * perimeter(shape, T_WALL + XBAR * s)
    if box is None:
        return {"box": None, "lid": None, "layout": lay}
    if not lid and fillet:
        box -= fillet_volume(shape, 0, fillet, False) + fillet_volume(shape, T_WALL, fillet, True)
    depth = GRIP + CLEAR
    if snap:
        box -= ring(shape, T_WALL, depth, FLAT + 2 * CLEAR, depth * ENTRY, depth)
    out = {"box": box}
    if lid:
        lo, li = T_WALL + CLEAR, T_WALL + CLEAR + LIP_W
        v = area(shape, 0) * TOP + (area(shape, lo) - area(shape, li)) * LIP_H
        if snap:
            ends = bead_ends(shape)
            if ends:
                # Des bouts droits : un prisme de section saillie × (plat + moitié des flancs).
                x0, y0 = ends
                v += depth * (FLAT + depth * (1 + ENTRY) / 2) * (4 * x0 + 4 * y0)
            else:
                v += ring(shape, lo, depth, FLAT, depth, depth * ENTRY)
        if fillet:
            v -= fillet_volume(shape, 0, fillet, False)
        out["lid"] = v
    if cp["hinge"]:
        _, a, b, r = SHAPES[shape]
        hv = hinge_volumes(a, b, r, fillet, snap)
        out["box"] += hv["box"]
        out["lid"] = None if hv["lid"] is None else out["lid"] + hv["lid"]
        out["hinge"] = hv["geom"]
    out["layout"] = lay
    return out


def cli(*args):
    r = subprocess.run([CLI, *args], capture_output=True, text=True, encoding="utf-8")
    return r


def interference(design, lid_name, size_x, lift):
    script = {"commands": [
        {"command": "occurrence.move", "params": {"occurrence": f"{lid_name}:1", "space": "local",
                                                  "to_matrix": [1, 0, 0, 0, 0, -1, 0, 0, 0, 0, -1, H + TOP + lift]}},
        {"command": "inspect.interference", "params": {}},
    ]}
    path = DIR / "_fermer.json"
    path.write_text(json.dumps(script), encoding="utf-8")
    out = DIR / "_fermer.out.json"
    r = cli("run", str(path), "--in", str(design), "--results", "--quiet", "--json-out", str(out))
    if r.returncode:
        raise SystemExit(f"{design}: {r.stderr}")
    res = json.loads(out.read_text(encoding="utf-8"))
    steps = res if isinstance(res, list) else res.get("results", res)
    last = steps[-1] if isinstance(steps, list) else steps
    if isinstance(last, dict) and "result" in last:
        last = last["result"]
    return sum(i.get("volume_mm3", 0.0) for i in last.get("interferences", []))


def slicer_boxes(design):
    """Les boîtes englobantes de chaque pièce dans le 3MF tel que l'envoi au trancheur l'écrit
    (pièces posées sur leur face à poser, s'il y en a)."""
    import re
    import zipfile
    out = DIR / "_trancheur.3mf"
    path = DIR / "_trancheur.json"
    path.write_text(json.dumps({"commands": [{"command": "file.export_3mf", "params": {"path": str(out), "lay_on_print_faces": True}}]}), encoding="utf-8")
    r = cli("run", str(path), "--in", str(design), "--quiet")
    if r.returncode:
        raise SystemExit(f"{design}: {r.stderr}")
    z = zipfile.ZipFile(out)
    model = z.read(next(n for n in z.namelist() if n.endswith(".model"))).decode()
    boxes = {}
    for obj in re.finditer(r'<object id="\d+"(.*?)</object>', model, re.S):
        name = re.search(r'name="([^"]*)"', obj.group(1))
        vs = [tuple(map(float, v)) for v in re.findall(r'<vertex x="([-\d.e]+)" y="([-\d.e]+)" z="([-\d.e]+)"', obj.group(1))]
        if name and vs:
            boxes[name.group(1)] = [(min(v[i] for v in vs), max(v[i] for v in vs)) for i in range(3)]
    z.close()
    return boxes


def standing(x=None, y=None, ph=0.0, d=0.0):
    """La matrice d'une plaque debout sur le fond : en travers au centre x (sa longueur selon Y),
    ou en long au centre y (sa longueur selon X)."""
    if x is not None:
        return [0, 0, 1, x - d / 2, 1, 0, 0, 0, 0, 1, 0, FLOOR + ph / 2]
    return [1, 0, 0, 0, 0, 0, -1, y + d / 2, 0, 1, 0, FLOOR + ph / 2]


def overlap_after(design, moves):
    """Déplace les occurrences (nom, matrice) puis rend le volume de tout chevauchement."""
    script = {"commands": [
        {"command": "occurrence.move", "params": {"occurrence": f"{n}:1", "space": "local", "to_matrix": m}} for n, m in moves
    ] + [{"command": "inspect.interference", "params": {}}]}
    path = DIR / "_plaque.json"
    path.write_text(json.dumps(script), encoding="utf-8")
    out = DIR / "_plaque.out.json"
    r = cli("run", str(path), "--in", str(design), "--results", "--quiet", "--json-out", str(out))
    if r.returncode:
        raise SystemExit(f"{design}: {r.stderr}")
    res = json.loads(out.read_text(encoding="utf-8"))
    steps = res if isinstance(res, list) else res["results"]
    last = steps[-1]
    if "result" in last:
        last = last["result"]
    return sum(i["volume_mm3"] for i in last["interferences"])


fails = 0


def opened(theta, g):
    """La matrice du couvercle ouvert de theta degrés autour de l'axe de la charnière."""
    t = math.radians(theta)
    c, s_ = math.cos(t), math.sin(t)
    ya, za = g["ya"], g["za"]
    return [1, 0, 0, 0, 0, -c, -s_, ya - ya * c + RK * s_, 0, s_, -c, za + ya * s_ + RK * c]


def pin(g, diameter):
    """Un bout de filament dans l'axe, d'un bout à l'autre des charnons."""
    return {"command": "solid.cylinder", "params": {"diameter": diameter, "height": round(g["L"], 4), "axis": "X",
                                                   "base": [round(-g["L"] / 2, 4), g["ya"], g["za"]], "operation": "new", "body_name": "Axe"}}


def overlap_script(design, commands):
    path = DIR / "_charniere.json"
    path.write_text(json.dumps({"commands": commands + [{"command": "inspect.interference", "params": {}}]}), encoding="utf-8")
    out = DIR / "_charniere.out.json"
    r = cli("run", str(path), "--in", str(design), "--results", "--quiet", "--json-out", str(out))
    if r.returncode:
        raise SystemExit(f"{design}: {r.stderr}")
    res = json.loads(out.read_text(encoding="utf-8"))
    steps = res if isinstance(res, list) else res["results"]
    last = steps[-1]
    if "result" in last:
        last = last["result"]
    return sum(i["volume_mm3"] for i in last["interferences"])


def check_more(label, got, least):
    global fails
    ok = got > least
    fails += not ok
    print(f"  {'ok ' if ok else 'ÉCHEC'} {label}: {got:.2f} (plus de {least:.2f})")


def check(label, got, want, tol):
    global fails
    ok = abs(got - want) <= tol
    fails += not ok
    print(f"  {'ok ' if ok else 'ÉCHEC'} {label}: {got:.2f} (attendu {want:.2f} ± {tol:.2f})")


for design in sorted(DIR.glob("*.sc")):
    case = design.stem
    cp = case_params(case)
    shape, snap, lid = cp["shape"], cp["snap"], cp["lid"]
    a, b = SIZES[shape]
    SHAPES[shape] = ({"round": "round", "oval": "oval"}.get(shape, "rect"), a, b, cp["corner"] if shape in ("rect", "square") else 0.0)
    print(case)
    ev = DIR / f"{case}.eval.json"
    r = cli("eval", str(design), "--json-out", str(ev), "--quiet")
    if r.returncode:
        raise SystemExit(f"{case}: {r.stderr}")
    bodies = {b["name"]: b for b in json.loads(ev.read_text(encoding="utf-8"))["bodies"]}
    want = expected(shape, snap, lid, cp["fillet"], cp)
    box = next(v for k, v in bodies.items() if k.startswith(("Boîte", "Box")))
    if want["box"] is not None:
        check("volume boîte", box["volume_mm3"], want["box"], 0.5)
    else:
        print(f"  --  volume boîte : {box['volume_mm3']:.0f} (pas de formule fermée pour ces parts)")
        check("boîte fermée et d'un seul tenant", 1.0 if box.get("closed", True) else 0.0, 1.0, 0.0)
    bb = box["bbox"]
    check("boîte longueur", bb["max"][0] - bb["min"][0], 2 * a, 0.01)
    hinge = cp["hinge"]
    check("boîte largeur", bb["max"][1] - bb["min"][1], 2 * b + (RK + PLAY + FIN if hinge else 0), 0.01)
    check("boîte hauteur", bb["max"][2] - bb["min"][2], H + (TOP if hinge else 0), 0.01)
    if lid:
        name, lb = next((k, v) for k, v in bodies.items() if k.startswith(("Couvercle", "Lid")))
        if want["lid"] is not None:
            check("volume couvercle", lb["volume_mm3"], want["lid"], 0.5)
        bb = lb["bbox"]
        check("couvercle hauteur", bb["max"][2] - bb["min"][2], TOP + LIP_H, 0.01)
        check("couvercle à côté (x min)", bb["min"][0], a + GAP, 0.01)
        check("fermé : chevauchement", interference(design, name, 2 * a, 0.0), 0.0, 0.01)
        sl = slicer_boxes(design)
        sb = next(v for k, v in sl.items() if k.startswith(("Boîte", "Box")))
        sc = next(v for k, v in sl.items() if k.startswith(("Couvercle", "Lid")))
        check("trancheur : écart boîte-couvercle", sc[0][0] - sb[0][1], GAP, 0.01)
        check("trancheur : couvercle posé (z min)", sc[2][0], 0.0, 0.01)
        if snap and not hinge:
            check("soulevé de 3 mm : bourrelet dans la paroi", interference(design, name, 2 * a, 3.0), overlap(shape), overlap(shape) * 0.02)
    if hinge:
        g = want["hinge"]
        mv = lambda theta: {"command": "occurrence.move", "params": {"occurrence": f"{name}:1", "space": "local", "to_matrix": opened(theta, g)}}
        # Sans clip, le couvercle tourne sans rien toucher jusqu'à la butée ; avec le clip, le
        # bourrelet force dans les premiers degrés (c'est le clip), puis plus rien.
        angles = [15, 30, 60, 90] if snap else [5, 15, 30, 60, 90]
        if snap:
            check_more("clip : ouvert à 1°, le bourrelet avant force dans la paroi", overlap_script(design, [mv(1)]), 0.05)
        for theta in angles + [round(g["stop"] - 2, 1)]:
            check(f"ouvert à {theta:g}° : chevauchement", overlap_script(design, [mv(theta)]), 0.0, 0.01)
        check_more(f"butée : ouvert à {g['stop'] + 4:.1f}°, le couvercle touche les ailettes", overlap_script(design, [mv(g["stop"] + 4)]), 0.5)
        check("axe de 1,75 mm dans les charnons, fermé : chevauchement", overlap_script(design, [mv(0), pin(g, PIN)]), 0.0, 0.01)
        check("axe de 1,75 mm, ouvert à 60° : chevauchement", overlap_script(design, [mv(60), pin(g, PIN)]), 0.0, 0.01)
        ring_area = math.pi * ((2.3 / 2) ** 2 - (HOLE / 2) ** 2)
        check("contre-essai, axe de 2,3 mm : chevauchement dans les trous", overlap_script(design, [mv(0), pin(g, 2.3)]), ring_area * g["n"] * g["k"], 0.05)
    if cp["divide"] == "slots":
        lay = want["layout"]
        d = cp["d"]
        plates = {k: v for k, v in bodies.items() if k.startswith(("Séparateur", "Divider"))}
        across = sorted(k for k in plates if "travers" in k or "across" in k)
        along = sorted(k for k in plates if k not in across)
        check("plaques en travers", len(across), len(lay["xs"]), 0)
        check("plaques en long", len(along), len(lay["ys"]), 0)
        ph = lay["top"] - FLOOR
        nw, nd = d + 2 * SLOT_PLAY, ph / 2 + NOTCH_GAP
        for names, length, cross in ((across, 2 * (b - T_WALL - PLATE_SIDE), lay["ys"]), (along, 2 * (a - T_WALL - PLATE_SIDE), lay["xs"])):
            for k in names:
                check(f"volume {k}", plates[k]["volume_mm3"], (length * ph - len(cross) * nw * nd) * d, 0.05)
        # Toutes les plaques dans leurs glissières, encoches emboîtées, et le couvercle fermé.
        moves = [(k, standing(x=x, ph=ph, d=d)) for k, x in zip(across, lay["xs"])]
        moves += [(k, standing(y=y, ph=ph, d=d)) for k, y in zip(along, lay["ys"])]
        if lid:
            lid_name = next(k for k in bodies if k.startswith(("Couvercle", "Lid")))
            moves.append((lid_name, [1, 0, 0, 0, 0, -1, 0, 0, 0, 0, -1, H + TOP]))
        check("toutes les plaques montées" + (", couvercle fermé" if lid else "") + " : chevauchement", overlap_after(design, moves), 0.0, 0.01)
        if across and along:
            # Contre-essai : la première plaque en long à l'envers (encoches en haut) bute sur chaque
            # plaque en travers, sur d × d et la moitié basse moins le jeu.
            y = lay["ys"][0]
            flipped = [1, 0, 0, 0, 0, 0, 1, y - d / 2, 0, -1, 0, FLOOR + ph / 2]
            moves = [(k, standing(x=x, ph=ph, d=d)) for k, x in zip(across, lay["xs"])] + [(along[0], flipped)]
            check("contre-essai, plaque en long à l'envers : chevauchement", overlap_after(design, moves), len(across) * d * d * (ph / 2 - NOTCH_GAP), 0.05)
        # Contre-essai : une plaque seule, décalée de 1,5 mm, mord sur les nervures (aux deux bouts :
        # en travers, la plaque [1,5 ± d/2] contre la nervure [d/2 + jeu, + largeur] ; en profondeur,
        # la plaque finit à PLATE_SIDE de la paroi et la nervure en dépasse de RIB_D).
        bite = min(1.5 + d / 2, d / 2 + SLOT_PLAY + RIB_W) - max(1.5 - d / 2, d / 2 + SLOT_PLAY)
        for names, at, key in ((across, lay["xs"], "x"), (along, lay["ys"], "y")):
            if names:
                k, notches = names[0], len(lay["ys"] if key == "x" else lay["xs"])
                m = standing(**{key: at[0] + 1.5}, ph=ph, d=d)
                check(f"contre-essai, {k} décalée de 1,5 mm : chevauchement", overlap_after(design, [(k, m)]), 2 * bite * (RIB_D - PLATE_SIDE) * ph, 0.05)
print("Tout est bon." if not fails else f"{fails} échec(s).")
sys.exit(1 if fails else 0)
