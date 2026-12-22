#!/usr/bin/env python3 -I
"""Builds every Git Atlas icon from the artwork of the VS Code extension (same mark, same colours).

Writes: the layered Liquid Glass icon (App/GitAtlas/AppIcon.icon), the classic macOS icon set and the
menu bar glyph (App/GitAtlas/Assets.xcassets), and the loose files in design/icon (icns, svg, png, pdf).
Needs rsvg-convert (brew install librsvg) and iconutil.
"""
import json, os, shutil, subprocess, sys

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
APP = os.path.join(ROOT, "App", "GitAtlas")
OUT = os.path.join(ROOT, "design", "icon")
ASSETS = os.path.join(APP, "Assets.xcassets")
ICON = os.path.join(APP, "AppIcon.icon")

BLUE, TEAL, RING = "#4da3ff", "#4ec9b0", "#0f141d"
BG_TOP, BG_BOTTOM = "#1c2434", "#0d1118"
BG_TOP_DARK, BG_BOTTOM_DARK = "#121826", "#05070b"

# The extension's icon is drawn on a 256 grid; the mark is centred on (128, 128).
TRUNK = "M88 52V204"
BRANCH = "M88 52C88 78 170 66 170 96V160C170 190 88 178 88 204"
TRUNK_NODES = [(88, 52, 17), (88, 128, 17), (88, 204, 17)]
BRANCH_NODES = [(170, 96, 15), (170, 160, 15)]


def fit(scale):
    return f'transform="translate(512 512) scale({scale}) translate(-128 -128)"'


def nodes(items, color, ring, grow):
    return "".join(f'<circle cx="{x}" cy="{y}" r="{r + grow}" fill="{color}" stroke="{RING}" stroke-width="{ring}"/>' for x, y, r in items)


def mark(scale, part="both", stroke=12, ring=7, grow=0):
    lines = f'fill="none" stroke-width="{stroke}" stroke-linecap="round" stroke-linejoin="round"'
    branch = f'<path d="{BRANCH}" stroke="{TEAL}" {lines}/>' + nodes(BRANCH_NODES, TEAL, ring, grow)
    trunk = f'<path d="{TRUNK}" stroke="{BLUE}" {lines}/>' + nodes(TRUNK_NODES, BLUE, ring, grow)
    body = {"both": branch + trunk, "branch": branch, "trunk": trunk}[part]
    return f'<g {fit(scale)}>{body}</g>'


def layer_svg(part):
    return f'<svg xmlns="http://www.w3.org/2000/svg" width="1024" height="1024" viewBox="0 0 1024 1024">{mark(3.6, part)}</svg>\n'


def classic_svg(small):
    # macOS template: an 824 squircle centred in the 1024 canvas, soft shadow below it.
    # Small sizes get a bigger, heavier mark so it still reads at 16 and 32 pixels.
    stroke, ring, grow, size = (20, 5, 3, 4.5) if small else (12, 7, 0, 3.6)
    return f'''<svg xmlns="http://www.w3.org/2000/svg" width="1024" height="1024" viewBox="0 0 1024 1024">
<defs>
<linearGradient id="bg" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="{BG_TOP}"/><stop offset="1" stop-color="{BG_BOTTOM}"/></linearGradient>
<linearGradient id="sheen" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#ffffff" stop-opacity="0.10"/><stop offset="0.5" stop-color="#ffffff" stop-opacity="0"/></linearGradient>
<filter id="shadow" x="-20%" y="-20%" width="140%" height="150%"><feGaussianBlur in="SourceAlpha" stdDeviation="14"/><feOffset dy="12"/><feComponentTransfer><feFuncA type="linear" slope="0.38"/></feComponentTransfer></filter>
</defs>
<rect x="100" y="100" width="824" height="824" rx="184" fill="#000" filter="url(#shadow)"/>
<rect x="100" y="100" width="824" height="824" rx="184" fill="url(#bg)"/>
<rect x="100" y="100" width="824" height="824" rx="184" fill="url(#sheen)"/>
<rect x="102" y="102" width="820" height="820" rx="182" fill="none" stroke="#ffffff" stroke-opacity="0.09" stroke-width="4"/>
{mark(size * 824 / 1024, "both", stroke, ring, grow)}
</svg>
'''


def render(svg_text, size, path):
    tmp = path + ".svg"
    with open(tmp, "w") as f:
        f.write(svg_text)
    subprocess.run(["rsvg-convert", "-w", str(size), "-h", str(size), tmp, "-o", path], check=True)
    os.remove(tmp)


def write(path, text):
    os.makedirs(os.path.dirname(path), exist_ok=True)
    with open(path, "w") as f:
        f.write(text)


def p3(hex_color, alpha=1.0):
    r, g, b = (int(hex_color[i:i + 2], 16) / 255 for i in (1, 3, 5))
    return f"srgb:{r:.5f},{g:.5f},{b:.5f},{alpha:.5f}"


def layered():
    shutil.rmtree(ICON, ignore_errors=True)
    for part in ("branch", "trunk"):
        write(os.path.join(ICON, "Assets", f"{part}.svg"), layer_svg(part))
    def gradient(top, bottom):
        return {"linear-gradient": [p3(top), p3(bottom)], "orientation": {"start": {"x": 0.5, "y": 0}, "stop": {"x": 0.5, "y": 1}}}
    layer = lambda name: {"glass": True, "image-name": f"{name}.svg", "name": name}
    spec = {
        "fill": gradient(BG_TOP, BG_BOTTOM),
        "fill-specializations": [{"appearance": "dark", "value": gradient(BG_TOP_DARK, BG_BOTTOM_DARK)}],
        # The first group is the front one: the trunk's nodes sit over the end of the branch.
        "groups": [
            {"layers": [layer("trunk")], "shadow": {"kind": "neutral", "opacity": 0.5}, "translucency": {"enabled": False, "value": 0}},
            {"layers": [layer("branch")], "shadow": {"kind": "neutral", "opacity": 0.5}, "translucency": {"enabled": False, "value": 0}},
        ],
        "supported-platforms": {"squares": "shared"},
    }
    write(os.path.join(ICON, "icon.json"), json.dumps(spec, indent=2) + "\n")


CLASSIC_SIZES = [(16, 1), (16, 2), (32, 1), (32, 2), (128, 1), (128, 2), (256, 1), (256, 2), (512, 1), (512, 2)]


def classic():
    set_dir = os.path.join(ASSETS, "AppIconClassic.appiconset")
    shutil.rmtree(set_dir, ignore_errors=True)
    os.makedirs(set_dir)
    images = []
    for points, scale in CLASSIC_SIZES:
        pixels = points * scale
        name = f"icon_{points}x{points}@{scale}x.png"
        render(classic_svg(small=pixels <= 32), pixels, os.path.join(set_dir, name))
        images.append({"filename": name, "idiom": "mac", "scale": f"{scale}x", "size": f"{points}x{points}"})
    write(os.path.join(set_dir, "Contents.json"), json.dumps({"images": images, "info": {"author": "xcode", "version": 1}}, indent=2) + "\n")
    # The same renders as a plain .icns, for the disk image and anything outside the asset catalog.
    iconset = os.path.join(OUT, "GitAtlas.iconset")
    shutil.rmtree(iconset, ignore_errors=True)
    os.makedirs(iconset)
    for points, scale in CLASSIC_SIZES:
        # iconutil wants icon_16x16.png and icon_16x16@2x.png.
        source = f"icon_{points}x{points}@{scale}x.png"
        target = f"icon_{points}x{points}.png" if scale == 1 else source
        shutil.copy(os.path.join(set_dir, source), os.path.join(iconset, target))
    subprocess.run(["iconutil", "-c", "icns", iconset, "-o", os.path.join(OUT, "GitAtlas.icns")], check=True)
    shutil.rmtree(iconset)
    render(classic_svg(False), 1024, os.path.join(OUT, "GitAtlas-1024.png"))


def glyph():
    source = open(os.path.join(ROOT, "design", "icon", "atlas-glyph.svg")).read().replace("currentColor", "#000000")
    set_dir = os.path.join(ASSETS, "MenuBarGlyph.imageset")
    shutil.rmtree(set_dir, ignore_errors=True)
    os.makedirs(set_dir)
    images = []
    for scale in (1, 2, 3):
        name = f"glyph@{scale}x.png"
        tmp = os.path.join(set_dir, "tmp.svg")
        write(tmp, source)
        subprocess.run(["rsvg-convert", "-w", str(18 * scale), "-h", str(18 * scale), tmp, "-o", os.path.join(set_dir, name)], check=True)
        os.remove(tmp)
        images.append({"filename": name, "idiom": "universal", "scale": f"{scale}x"})
    write(os.path.join(set_dir, "Contents.json"), json.dumps({"images": images, "info": {"author": "xcode", "version": 1}, "properties": {"template-rendering-intent": "template"}}, indent=2) + "\n")
    tmp = os.path.join(OUT, "tmp.svg")
    write(tmp, source)
    subprocess.run(["rsvg-convert", "-f", "pdf", tmp, "-o", os.path.join(OUT, "menu-bar-glyph.pdf")], check=True)
    os.remove(tmp)


def main():
    if shutil.which("rsvg-convert") is None:
        sys.exit("rsvg-convert is missing: brew install librsvg")
    os.makedirs(OUT, exist_ok=True)
    write(os.path.join(ASSETS, "Contents.json"), json.dumps({"info": {"author": "xcode", "version": 1}}, indent=2) + "\n")
    layered()
    classic()
    glyph()
    for part in ("branch", "trunk"):
        shutil.copy(os.path.join(ICON, "Assets", f"{part}.svg"), os.path.join(OUT, f"layer-{part}.svg"))
    print("icons written")


main()
