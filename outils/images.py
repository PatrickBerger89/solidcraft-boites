"""Fait les images des choix « Forme », « Compartiments » et « Sens des séparateurs » (plugins/boites/pictures/*.png) :
de vraies boîtes construites par le plugin et rendues par SolidCraft, posées sur une carte claire
comme les images d'OmiGears (512 × 384, carte #f4f6f9, bord #c3cdd9). En bleu, ce que l'option
change ; le reste en gris. Aucun texte : les mêmes images servent en français et en anglais.

    python outils/images.py <solidcraft-cli> <paquet du plugin (dossier)> <dossier de travail>
"""
import json
import shutil
import subprocess
import sys
from pathlib import Path

from PIL import Image, ImageDraw

CLI, PACKAGE, WORK = sys.argv[1], Path(sys.argv[2]), Path(sys.argv[3])
OUT = Path(__file__).resolve().parent.parent / "plugins" / "boites" / "pictures"
W, H = 512, 384
CARD, EDGE = (0xF4, 0xF6, 0xF9), (0xC3, 0xCD, 0xD9)
GREY, BLUE = "#ccd5df", "#5aa8e6"
WALL, FLOOR, HEIGHT, D = 2.0, 2.0, 35.0, 1.6

# Les boîtes : sans couvercle, pour qu'on voie dedans.
BASE = {"lid": False, "height": HEIGHT}
CASES = {
    "forme-carree": {"shape": "square", "side": 70},
    "forme-rectangulaire": {"shape": "rect"},
    "forme-ronde": {"shape": "round"},
    "forme-ovale": {"shape": "oval"},
    "compartiments-aucun": {"shape": "rect"},
    "compartiments-cloisons": {"shape": "rect"},
    "compartiments-separateurs": {"shape": "rect", "divide": "slots", "divider": D, "slots_across": 3},
    "separateurs-travers": {"shape": "rect", "divide": "slots", "divider": D, "slot_dir": "across", "slots_across": 2},
    "separateurs-long": {"shape": "rect", "divide": "slots", "divider": D, "slot_dir": "along", "slots_along": 2},
    "separateurs-deux": {"shape": "rect", "divide": "slots", "divider": D, "slot_dir": "both", "slots_across": 2, "slots_along": 1},
}


def spread(half, n, d):
    """Les centres de n séparateurs qui font n + 1 cases égales, comme le plugin."""
    w = (2 * half - n * d) / (n + 1)
    return [-half + i * w + (i - 0.5) * d for i in range(1, n + 1)]


def cli(*args):
    r = subprocess.run([CLI, *map(str, args)], capture_output=True, text=True, encoding="utf-8")
    if r.returncode:
        raise SystemExit(f"{args}: {r.stderr or r.stdout}")
    return r.stdout


def build():
    """Construit les boîtes avec le plugin (ses essais servent de recettes)."""
    plugin = WORK / "plugin"
    if plugin.exists():
        shutil.rmtree(plugin)
    shutil.copytree(PACKAGE, plugin)
    tests = plugin / "tests"
    shutil.rmtree(tests, ignore_errors=True)
    tests.mkdir()
    for name, params in CASES.items():
        p = {**BASE, **params}
        (tests / f"{name}.json").write_text(json.dumps({"entry": "boite", "description": name, "params": p, "expect": {}}), encoding="utf-8")
    out = WORK / "dessins"
    shutil.rmtree(out, ignore_errors=True)
    cli("plugin", "test", plugin, "--out", out)
    return out


def bodies(design):
    ev = design.with_suffix(".eval.json")
    cli("eval", design, "--json-out", ev, "--quiet")
    return [b["name"] for b in json.loads(ev.read_text(encoding="utf-8"))["bodies"]]


def extra(name, names):
    """Ce qu'on ajoute au dessin pour le montrer, et les corps à peindre en bleu."""
    if name == "compartiments-cloisons":
        # Une grille 3 × 2 dans l'intérieur 96 × 56 : des cloisons à part, pour les peindre.
        x, y, top = 50 - WALL, 30 - WALL, HEIGHT - 1
        w = (2 * x - 2 * D) / 3
        steps = []
        for i, cx in enumerate((-x + w + D / 2, x - w - D / 2)):
            steps.append({"command": "solid.box", "params": {"length": D, "width": 2 * y, "height": top - FLOOR, "center": [round(cx, 4), 0, (top + FLOOR) / 2], "operation": "new", "body_name": f"Cloison {i + 1}"}})
        steps.append({"command": "solid.box", "params": {"length": 2 * x, "width": D, "height": top - FLOOR, "center": [0, 0, (top + FLOOR) / 2], "operation": "new", "body_name": "Cloison 3"}})
        return steps, ["Cloison 1", "Cloison 2", "Cloison 3"]
    if name in CASES and CASES[name].get("divide") == "slots":
        # Les plaques montées dans leurs glissières, comme le contrôleur les monte.
        c = CASES[name]
        ph = HEIGHT - 1 - FLOOR
        across = sorted(n for n in names if n.startswith("Séparateur en travers"))
        along = sorted(n for n in names if n.startswith("Séparateur en long"))
        xs = spread(50 - WALL, c.get("slots_across", 2), D) if c.get("slot_dir", "across") in ("across", "both") else []
        ys = spread(30 - WALL, c.get("slots_along", 1), D) if c.get("slot_dir") in ("along", "both") else []
        steps = []
        for plate, x in zip(across, xs):
            m = [0, 0, 1, x - D / 2, 1, 0, 0, 0, 0, 1, 0, FLOOR + ph / 2]
            steps.append({"command": "occurrence.move", "params": {"occurrence": f"{plate}:1", "space": "local", "to_matrix": m}})
        for plate, y in zip(along, ys):
            m = [1, 0, 0, 0, 0, 0, -1, y + D / 2, 0, 1, 0, FLOOR + ph / 2]
            steps.append({"command": "occurrence.move", "params": {"occurrence": f"{plate}:1", "space": "local", "to_matrix": m}})
        return steps, across + along
    return [], [n for n in names if n.startswith("Boîte")] if name.startswith("forme") else []


def shoot(name, design):
    names = bodies(design)
    steps, blue = extra(name, names)
    script = WORK / f"{name}.json"
    script.write_text(json.dumps({"commands": steps or [{"command": "document.inspect", "params": {}}]}), encoding="utf-8")
    colours = []
    for n in names + [b for b in blue if b not in names]:
        colours += ["--body", f"{n}:color={BLUE if n in blue else GREY}"]
    raw = WORK / f"{name}-brut.png"
    camera = {"target": [0, 0, HEIGHT / 2], "yaw": -0.65, "pitch": 0.62, "distance": 230}
    cli("snapshot", script, "--in", design, "--out", raw, "--width", 1600, "--height", 1200, "--camera", json.dumps(camera),
        "--no-grid", "--no-axes", "--transparent", "--quality", "fine", *colours)
    return raw


def card(raw, out):
    """Pose le rendu sur la carte, à la même échelle pour toutes les images."""
    img = Image.open(raw).convert("RGBA")
    img = img.crop(img.getbbox())
    k = SCALE
    img = img.resize((round(img.width * k), round(img.height * k)), Image.LANCZOS)
    s = 3  # carte dessinée en grand puis réduite, pour des bords nets
    big = Image.new("RGBA", (W * s, H * s), (0, 0, 0, 0))
    d = ImageDraw.Draw(big)
    d.rounded_rectangle((3 * s, 3 * s, (W - 3) * s, (H - 3) * s), radius=26 * s, fill=CARD + (255,), outline=EDGE + (255,), width=3 * s)
    base = big.resize((W, H), Image.LANCZOS)
    base.alpha_composite(img, ((W - img.width) // 2, (H - img.height) // 2))
    base.save(out)


if __name__ == "__main__":
    WORK.mkdir(parents=True, exist_ok=True)
    OUT.mkdir(parents=True, exist_ok=True)
    designs = build()
    raws = {name: shoot(name, designs / f"{name}.sc") for name in CASES}
    # Une seule échelle : la plus grande boîte tient dans la carte avec sa marge.
    sizes = [Image.open(r).getbbox() for r in raws.values()]
    SCALE = min(min((W - 90) / (b[2] - b[0]), (H - 70) / (b[3] - b[1])) for b in sizes)
    for name, raw in raws.items():
        card(raw, OUT / f"{name}.png")
        print(OUT / f"{name}.png")
