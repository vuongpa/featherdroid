import re
import struct
from pathlib import Path

import resvg_py

ASSETS = Path(__file__).resolve().parent.parent / "assets"
CANVAS = 1024
ENTRIES = [
    ("icp4", 16),
    ("icp5", 32),
    ("ic11", 32),
    ("ic12", 64),
    ("ic07", 128),
    ("ic13", 256),
    ("ic08", 256),
    ("ic14", 512),
    ("ic09", 512),
    ("ic10", 1024),
]


def artwork():
    logo = (ASSETS / "logo.svg").read_text(encoding="utf-8")
    inner = re.search(r"<svg[^>]*>(.*)</svg>", logo, re.S).group(1)
    return f"""<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {CANVAS} {CANVAS}">
<linearGradient id="tile" x1="0" y1="0" x2="0" y2="1">
<stop offset="0" stop-color="#ffffff"/><stop offset="1" stop-color="#cfe3f7"/>
</linearGradient>
<rect x="100" y="100" width="824" height="824" rx="185" fill="url(#tile)"/>
<svg x="172" y="172" width="680" height="680" viewBox="0 0 128 128">{inner}</svg>
</svg>"""


def main():
    svg = artwork()
    body = b""
    for kind, size in ENTRIES:
        png = bytes(resvg_py.svg_to_bytes(svg_string=svg, width=size, height=size))
        body += kind.encode("ascii") + struct.pack(">I", len(png) + 8) + png
    target = ASSETS / "featherdroid.icns"
    target.write_bytes(b"icns" + struct.pack(">I", len(body) + 8) + body)
    print(f"{target.name}: {target.stat().st_size} bytes")


if __name__ == "__main__":
    main()
