import math
from pathlib import Path

import resvg_py

TARGET = Path(__file__).resolve().parent.parent / "assets" / "cursors"
CANVAS = 96
POINTS = 48
PIXELS = 96
INK = "#1d2340"

DEFS = """<defs>
<linearGradient id="white" gradientUnits="userSpaceOnUse" x1="24" y1="12" x2="72" y2="84">
<stop offset="0" stop-color="#ffffff"/><stop offset="0.6" stop-color="#f4f6fd"/><stop offset="1" stop-color="#c3cbe6"/>
</linearGradient>
<linearGradient id="blue" gradientUnits="userSpaceOnUse" x1="30" y1="66" x2="66" y2="90">
<stop offset="0" stop-color="#6fd0ff"/><stop offset="1" stop-color="#2569d6"/>
</linearGradient>
<linearGradient id="gold" gradientUnits="userSpaceOnUse" x1="30" y1="30" x2="66" y2="70">
<stop offset="0" stop-color="#fff3a6"/><stop offset="0.5" stop-color="#ffc93c"/><stop offset="1" stop-color="#e8860c"/>
</linearGradient>
<linearGradient id="orange" gradientUnits="userSpaceOnUse" x1="28" y1="14" x2="70" y2="86">
<stop offset="0" stop-color="#ffd08a"/><stop offset="0.55" stop-color="#ff9f3d"/><stop offset="1" stop-color="#e06a14"/>
</linearGradient>
<linearGradient id="pink" gradientUnits="userSpaceOnUse" x1="40" y1="22" x2="58" y2="58">
<stop offset="0" stop-color="#ffc2d4"/><stop offset="1" stop-color="#ff6b9a"/>
</linearGradient>
<linearGradient id="steel" gradientUnits="userSpaceOnUse" x1="38" y1="8" x2="58" y2="8">
<stop offset="0" stop-color="#ffffff"/><stop offset="0.5" stop-color="#dbe9ff"/><stop offset="0.5" stop-color="#9fb6de"/><stop offset="1" stop-color="#7d93c2"/>
</linearGradient>
<linearGradient id="grip" gradientUnits="userSpaceOnUse" x1="42" y1="64" x2="54" y2="80">
<stop offset="0" stop-color="#ff6b5e"/><stop offset="1" stop-color="#b3202f"/>
</linearGradient>
<linearGradient id="violet" gradientUnits="userSpaceOnUse" x1="42" y1="36" x2="54" y2="92">
<stop offset="0" stop-color="#b68cff"/><stop offset="1" stop-color="#5b2fc0"/>
</linearGradient>
<linearGradient id="candy" gradientUnits="userSpaceOnUse" x1="14" y1="10" x2="66" y2="82">
<stop offset="0" stop-color="#ffd35c"/><stop offset="0.45" stop-color="#ff7a59"/><stop offset="1" stop-color="#e8338b"/>
</linearGradient>
<linearGradient id="mint" gradientUnits="userSpaceOnUse" x1="14" y1="10" x2="66" y2="82">
<stop offset="0" stop-color="#c8ffe9"/><stop offset="0.45" stop-color="#37e0c8"/><stop offset="1" stop-color="#1f8fe0"/>
</linearGradient>
</defs>"""


def outlined(shapes, fill, width=9):
    return (
        f'<g fill="{INK}" stroke="{INK}" stroke-width="{width}" stroke-linejoin="round" '
        f'stroke-linecap="round">{shapes}</g><g fill="url(#{fill})">{shapes}</g>'
    )


def line(path, color=INK, width=3.4, opacity=1):
    return (
        f'<path d="{path}" fill="none" stroke="{color}" stroke-width="{width}" '
        f'stroke-linecap="round" stroke-linejoin="round" opacity="{opacity}"/>'
    )


def star(x, y, outer, inner, turn=0):
    corners = []
    for index in range(10):
        radius = outer if index % 2 == 0 else inner
        angle = math.radians(turn - 90 + index * 36)
        corners.append(f"{x + radius * math.cos(angle):.1f},{y + radius * math.sin(angle):.1f}")
    return f'<polygon points="{" ".join(corners)}"/>'


def twinkle(x, y, size, color):
    path = (
        f"M{x} {y - size} Q{x} {y} {x + size} {y} Q{x} {y} {x} {y + size} "
        f"Q{x} {y} {x - size} {y} Q{x} {y} {x} {y - size}Z"
    )
    return f'<path d="{path}" fill="{color}" stroke="{INK}" stroke-width="2.2" stroke-linejoin="round"/>'


def burst(x, y):
    rays = ""
    for angle in (-168, -125, -82):
        dx, dy = math.cos(math.radians(angle)), math.sin(math.radians(angle))
        path = f"M{x + 8 * dx:.1f} {y + 8 * dy:.1f} L{x + 17 * dx:.1f} {y + 17 * dy:.1f}"
        rays += line(path, INK, 7) + line(path, "#ffd93b", 3.4)
    return rays


def glove(pressed):
    reach = 16 if pressed else 8
    finger = f'<rect x="35" y="{reach}" width="17" height="{58 - reach}" rx="8.5"/>'
    palm = '<path d="M35 46 H74 Q80 46 80 55 V62 Q80 76 66 78 H47 Q37 76 33 66 Z"/>'
    knuckles = '<circle cx="57" cy="45" r="7.5"/><circle cx="68" cy="48" r="7"/><circle cx="75" cy="54" r="6"/>'
    thumb = '<path d="M38 68 Q23 60 21 50 Q20 42 27 42 Q33 43 37 51 L43 54 Z"/>'
    cuff = '<path d="M43 76 H71 L74 89 Q58 94 41 89 Z"/>'
    hand = outlined(finger + palm + knuckles + thumb, "white")
    details = (
        line("M52 46 V55")
        + line("M63 49 V57")
        + line("M72 53 V59")
        + line("M37 51 Q41 56 43 62", width=3)
        + line(f"M39.5 {reach + 8} V{reach + 22}", "#ffffff", 3, 0.9)
    )
    band = outlined(cuff, "blue", 8) + '<circle cx="58" cy="83" r="3.6" fill="url(#gold)" stroke="#1d2340" stroke-width="2"/>'
    return hand + details + band


def paw(pressed):
    swell = 1.5 if pressed else 0
    arm = '<path d="M34 52 Q48 46 64 52 L70 88 Q52 95 36 88 Z"/>'
    pad = f'<ellipse cx="48" cy="{40 if pressed else 36}" rx="{23 + swell}" ry="{19 - swell}"/>'
    top = 26 if pressed else 18
    toes = "".join(
        f'<circle cx="{x}" cy="{y}" r="{8.5 + swell}"/>'
        for x, y in ((29, top + 8), (41, top - 1), (56, top - 1), (68, top + 8))
    )
    beans = "".join(
        f'<circle cx="{x}" cy="{y}" r="{4.2 + swell}" fill="url(#pink)"/>'
        for x, y in ((29, top + 8), (41, top - 1), (56, top - 1), (68, top + 8))
    )
    middle = 44 if pressed else 40
    heart = (
        f'<path d="M48 {middle - 5} C54 {middle - 13} 66 {middle - 5} 60 {middle + 5} '
        f'C57 {middle + 11} 39 {middle + 11} 36 {middle + 5} C30 {middle - 5} 42 {middle - 13} 48 {middle - 5}Z" fill="url(#pink)"/>'
    )
    stripes = line("M38 66 Q45 69 49 67", "#b44d0a", 3.6) + line("M66 72 Q60 76 55 74", "#b44d0a", 3.6)
    return outlined(arm + pad + toes, "orange") + stripes + beans + heart


def sword(pressed):
    blade = '<path d="M48 6 L58 19 V52 H38 V19 Z"/>'
    guard = '<path d="M25 48 Q31 48 34 51 H62 Q65 48 71 48 Q74 56 66 61 H30 Q22 56 25 48 Z"/>'
    handle = '<rect x="42" y="60" width="12" height="24" rx="3"/>'
    pommel = '<circle cx="48" cy="86" r="7"/>'
    glow = ""
    if pressed:
        glow = f'<path d="M48 4 L61 19 V52 H35 V19 Z" fill="#ffe45c" stroke="#ffe45c" stroke-width="13" stroke-linejoin="round" opacity="0.75"/>'
    body = (
        outlined(blade, "steel")
        + line("M48 15 V46", "#5f77aa", 3)
        + line("M42.5 21 V39", "#ffffff", 3, 0.95)
        + outlined(handle, "grip", 8)
        + line("M43 66 L53 70", "#ffb0a6", 2.8)
        + line("M43 73 L53 77", "#ffb0a6", 2.8)
        + outlined(pommel, "gold", 8)
        + outlined(guard, "gold", 8)
        + '<circle cx="48" cy="55" r="4.6" fill="url(#blue)" stroke="#1d2340" stroke-width="2.4"/>'
    )
    return glow + body


def wand(pressed):
    stick = '<rect x="42.5" y="34" width="11" height="56" rx="5.5"/>'
    bands = '<rect x="41" y="80" width="14" height="6" rx="3"/><rect x="41" y="44" width="14" height="6" rx="3"/>'
    point = star(48, 27, 26 if pressed else 22, 12 if pressed else 10, 14 if pressed else 0)
    glow = f'<circle cx="48" cy="27" r="29" fill="#fff08a" opacity="0.55"/>' if pressed else ""
    face = line("M43 24 V28", width=3.6) + line("M53 24 V28", width=3.6) + line("M43 33 Q48 37 53 33", width=2.8)
    sparks = twinkle(76, 46, 8, "#7fe6ff") + twinkle(24, 56, 6, "#ff9ccf")
    if pressed:
        sparks += twinkle(78, 12, 9, "#ffffff") + twinkle(72, 66, 6, "#ffe45c")
    return glow + outlined(stick, "violet", 8) + outlined(bands, "gold", 6) + outlined(point, "gold") + face + sparks


def arrow(pressed):
    shape = '<path d="M16 12 L70 42 L48 48 L62 72 L48 80 L34 56 L18 72 Z"/>'
    fill = "mint" if pressed else "candy"
    body = (
        f'<g fill="{INK}" stroke="{INK}" stroke-width="17" stroke-linejoin="round">{shape}</g>'
        f'<g fill="#ffffff" stroke="#ffffff" stroke-width="9" stroke-linejoin="round">{shape}</g>'
        f'<g fill="url(#{fill})" stroke="url(#{fill})" stroke-width="1" stroke-linejoin="round">{shape}</g>'
    )
    shine = line("M22 22 L23 50", "#ffffff", 4, 0.85) + line("M28 22 L44 31", "#ffffff", 4, 0.85)
    extra = twinkle(74, 70, 9, "#ffe45c") if pressed else twinkle(75, 68, 7, "#ffffff")
    return body + shine + extra


SETS = {
    "glove": (glove, {"idle": (43.5, 8), "pressed": (43.5, 16)}, -34),
    "paw": (paw, {"idle": (48, 12), "pressed": (48, 18)}, -34),
    "sword": (sword, {"idle": (48, 6), "pressed": (48, 6)}, -45),
    "wand": (wand, {"idle": (48, 27), "pressed": (48, 27)}, -38),
    "arrow": (arrow, {"idle": (16, 12), "pressed": (16, 12)}, 0),
}


def turned(point, angle):
    radians = math.radians(angle)
    x, y = point[0] - 48, point[1] - 48
    return (
        48 + x * math.cos(radians) - y * math.sin(radians),
        48 + x * math.sin(radians) + y * math.cos(radians),
    )


def artwork(draw, pressed, angle):
    tilted = angle - 8 if pressed and draw is glove else angle
    content = f'<g transform="translate(48 48) rotate({tilted}) scale(0.92) translate(-48 -48)">{draw(pressed)}</g>'
    if pressed and draw in (glove, paw):
        x, y = turned((48, 16 if draw is paw else 14), tilted)
        content += burst(x, y)
    return (
        f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {CANVAS} {CANVAS}">{DEFS}'
        '<filter id="shadow" x="-30%" y="-30%" width="160%" height="160%">'
        '<feDropShadow dx="2" dy="3.5" stdDeviation="2.4" flood-color="#000000" flood-opacity="0.35"/></filter>'
        f'<g filter="url(#shadow)">{content}</g></svg>'
    )


def main():
    TARGET.mkdir(parents=True, exist_ok=True)
    for name, (draw, tips, angle) in SETS.items():
        for state, tip in tips.items():
            pressed = state == "pressed"
            svg = artwork(draw, pressed, angle)
            png = bytes(resvg_py.svg_to_bytes(svg_string=svg, width=PIXELS, height=PIXELS))
            (TARGET / f"{name}-{state}.png").write_bytes(png)
            tilted = angle - 8 if pressed and draw is glove else angle
            shrunk = (48 + (tip[0] - 48) * 0.92, 48 + (tip[1] - 48) * 0.92)
            x, y = turned(shrunk, tilted)
            print(name, state, round(x * POINTS / CANVAS), round(y * POINTS / CANVAS), len(png))


if __name__ == "__main__":
    main()
