"""Generates the app icons from assets/logo.svg.

    pip install pillow resvg_py
    python tools/accent_icons.py

Writes assets/logo.png, assets/streamtube.ico and, for every accent colour,
assets/accent/<rrggbb>.ico and .png. The logo is the same in each of them.
"""
import io
import os
from PIL import Image
import resvg_py

ACCENTS = ["ff0033", "f0307e", "ab47bc", "3ea6ff", "00bfa5", "2ba640", "ffa000"]
ASSETS = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "assets")
SIZES = [(s, s) for s in (16, 20, 24, 32, 40, 48, 64, 128, 256)]

with open(os.path.join(ASSETS, "logo.svg"), encoding="utf-8") as f:
    png = resvg_py.svg_to_bytes(svg_string=f.read(), width=1024, height=1024)
logo = Image.open(io.BytesIO(bytes(png))).convert("RGBA").resize((256, 256), Image.LANCZOS)
logo.save(os.path.join(ASSETS, "logo.png"))
logo.save(os.path.join(ASSETS, "streamtube.ico"), sizes=SIZES)
for accent in ACCENTS:
    logo.save(os.path.join(ASSETS, "accent", accent + ".png"))
    logo.save(os.path.join(ASSETS, "accent", accent + ".ico"), sizes=SIZES)
