"""Fait une image de présentation : de vraies boîtes construites par le plugin, de formes et de
couleurs différentes, en tas : des piles derrière et au milieu, quelques boîtes devant (dont deux
à charnière, ouvertes), rendues par SolidCraft.

    python outils/scene.py <solidcraft-cli> <paquet du plugin (dossier)> <dossier de travail>

L'image est écrite dans le dossier de travail : scene.png.
"""
import json
import math
import shutil
import subprocess
import sys
from pathlib import Path

CLI, PACKAGE, WORK = sys.argv[1], Path(sys.argv[2]), Path(sys.argv[3])
TOP = 2.0  # épaisseur du dessus du couvercle (réglage par défaut)

PALETTE = ["#e8735a", "#2bb3a3", "#f2c14e", "#4a90d9", "#8e6bbf", "#7cbf5a", "#f28c38", "#e86a92", "#5ec4e0", "#c9a37a"]


def R(l, w, h, **o):
    return {"shape": "rect", "length": l, "width": w, "height": h, "corner": 6, **o}


def S(side, h, **o):
    return {"shape": "square", "side": side, "height": h, "corner": 6, **o}


def C(d, h, **o):
    return {"shape": "round", "diameter": d, "height": h, **o}


def O(l, w, h, **o):
    return {"shape": "oval", "length": l, "width": w, "height": h, **o}


OPEN = {"lid": False}
# Les piles, de bas en haut, à leur place (x, y) ; la dernière boîte d'une pile peut être sans
# couvercle, pour qu'on voie ses cases.
STACKS = [
    ((-240, 175), [R(145, 95, 45, snap=True), R(125, 85, 35), R(105, 70, 30, snap=True), S(62, 28, **OPEN)]),
    ((-80, 180), [C(130, 40), C(110, 35, snap=True), C(92, 30), C(72, 26)]),
    ((80, 175), [S(120, 40, snap=True), S(100, 35), R(90, 64, 30), O(80, 54, 26)]),
    ((240, 175), [O(150, 95, 40, snap=True), O(130, 82, 34), O(110, 70, 30, **OPEN)]),
    ((-160, 40), [R(130, 88, 38, snap=True), S(86, 32), C(66, 24, divide="grid", parts=6, **OPEN)]),
    ((0, 45), [C(120, 36), O(100, 68, 30, snap=True), S(70, 26)]),
    ((160, 40), [R(128, 84, 36), R(112, 74, 30, snap=True), R(96, 62, 26, **OPEN)]),
]
# Devant : (réglages, x, y, couvercle : 0 fermé, un angle d'ouverture, None sans).
FRONT = [
    (R(115, 72, 38, hinge=True), -250, -95, 75),
    (C(95, 34, **OPEN), -125, -90, None),
    (O(120, 76, 34, snap=True), 0, -95, 0),
    (S(90, 34, hinge=True, divide="grid", cells_x=2, cells_y=2), 125, -95, 95),
    (R(114, 70, 30, divide="grid", cells_x=4, cells_y=2, **OPEN), 255, -90, None),
]


def turn(k):
    """Une petite rotation qui varie d'une boîte à l'autre, toujours la même."""
    return ((k * 37) % 21) - 10


def layout():
    """Chaque boîte : son nom, ses réglages, sa couleur, sa place (x, y, z, degrés) et son couvercle."""
    out, k = [], 0
    for n, ((x, y), boxes) in enumerate(STACKS):
        z = 0.0
        for m, params in enumerate(boxes):
            lid = None if params.get("lid") is False else 0
            out.append((f"pile{n + 1}-{m + 1}", params, PALETTE[(k * 3) % len(PALETTE)], (x, y, z, turn(k)), lid))
            z += params["height"] + (TOP if lid is not None else 0)
            k += 1
    for n, (params, x, y, lid) in enumerate(FRONT):
        out.append((f"devant-{n + 1}", params, PALETTE[(k * 3) % len(PALETTE)], (x, y, 0, turn(k) if not lid else 0), lid))
        k += 1
    return out


BOXES = layout()


def cli(*args):
    r = subprocess.run([CLI, *map(str, args)], capture_output=True, text=True, encoding="utf-8")
    if r.returncode:
        raise SystemExit(f"{args[:3]}: {r.stderr or r.stdout}")
    return r.stdout


def build():
    plugin = WORK / "plugin"
    shutil.rmtree(plugin, ignore_errors=True)
    shutil.copytree(PACKAGE, plugin)
    tests = plugin / "tests"
    shutil.rmtree(tests, ignore_errors=True)
    tests.mkdir()
    for name, params, *_ in BOXES:
        (tests / f"{name}.json").write_text(json.dumps({"entry": "boite", "description": name, "params": params, "expect": {}}), encoding="utf-8")
    out = WORK / "dessins"
    shutil.rmtree(out, ignore_errors=True)
    cli("plugin", "test", plugin, "--out", out)
    return out


def bodies(design):
    ev = design.with_suffix(".eval.json")
    cli("eval", design, "--json-out", ev, "--quiet")
    return [b["name"] for b in json.loads(ev.read_text(encoding="utf-8"))["bodies"]]


def lid_matrix(params, theta):
    """Le couvercle sur sa boîte : fermé (retourné), ou ouvert de theta degrés sur sa charnière."""
    h = params["height"]
    if not theta:
        return [1, 0, 0, 0, 0, -1, 0, 0, 0, 0, -1, h + TOP]
    hy = params.get("width", params.get("side", 0)) / 2
    ya, za, rk = hy + 3.3, h + TOP - 3.0, 3.0
    t = math.radians(theta)
    c, s = math.cos(t), math.sin(t)
    return [1, 0, 0, 0, 0, -c, -s, ya - ya * c + rk * s, 0, s, -c, za + ya * s + rk * c]


def place(x, y, z, deg):
    t = math.radians(deg)
    c, s = math.cos(t), math.sin(t)
    return [c, -s, 0, x, s, c, 0, y, 0, 0, 1, z]


if __name__ == "__main__":
    WORK.mkdir(parents=True, exist_ok=True)
    designs = build()
    ready = WORK / "pretes"
    shutil.rmtree(ready, ignore_errors=True)
    ready.mkdir()
    colours, inserts, seen = [], [], set()
    for name, params, colour, at, theta in BOXES:
        design = designs / f"{name}.sc"
        names = bodies(design)
        steps = []
        lid = next((n for n in names if n.startswith("Couvercle")), None)
        if lid and theta is not None:
            steps.append({"command": "occurrence.move", "params": {"occurrence": f"{lid}:1", "space": "local", "to_matrix": lid_matrix(params, theta)}})
        script = WORK / f"{name}.json"
        script.write_text(json.dumps({"commands": steps or [{"command": "document.inspect", "params": {}}]}), encoding="utf-8")
        saved = ready / f"{name}.sc"
        cli("run", script, "--in", design, "--save", saved, "--quiet")
        inserts.append({"command": "component.insert_design", "params": {"path": str(saved), "name": name, "to_matrix": place(*at)}})
        for n in names:
            assert n not in seen, f"deux corps s'appellent {n} : changez une cote"
            seen.add(n)
            colours += ["--body", f"{n}:color={colour}"]
    scene = WORK / "scene.json"
    scene.write_text(json.dumps({"commands": inserts}), encoding="utf-8")
    saved = WORK / "scene.sc"
    cli("run", scene, "--save", saved, "--quiet")
    camera = {"target": [0, 40, 70], "yaw": -0.5, "pitch": 0.45, "distance": 640}
    cli("snapshot", saved, "--out", WORK / "scene.png", "--width", 2400, "--height", 1500, "--camera", json.dumps(camera), "--no-grid", "--no-axes", "--quality", "fine", *colours)
    print(WORK / "scene.png")
