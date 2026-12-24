"""Generate the CosRelight application icon set.

Dependency: Pillow + numpy (dev-only; the app itself is pure Rust + static UI).
Run from the repository root:  python scripts/make_icons.py
"""
from __future__ import annotations

import math
from pathlib import Path

import numpy as np
from PIL import Image, ImageDraw, ImageFilter

ROOT = Path(__file__).resolve().parent.parent
ICON_DIR = ROOT / "src-tauri" / "icons"
DOCS_DIR = ROOT / "docs"

S = 1024  # master size


def gradient_square() -> Image.Image:
    y, x = np.mgrid[0:S, 0:S].astype(np.float32) / (S - 1)
    # Diagonal violet -> hot pink gradient.
    t = np.clip(0.55 * x + 0.45 * y, 0, 1)
    c1 = np.array([92, 76, 255], dtype=np.float32)    # indigo violet
    c2 = np.array([255, 94, 168], dtype=np.float32)   # sakura pink
    c3 = np.array([255, 170, 120], dtype=np.float32)  # warm highlight
    t2 = np.clip((x * 0.4 + (1 - y) * 0.8 - 0.25) * 1.1, 0, 1)
    rgb = c1[None, None, :] * (1 - t[..., None]) + c2[None, None, :] * t[..., None]
    rgb = rgb * (1 - 0.35 * t2[..., None]) + c3[None, None, :] * (0.35 * t2[..., None])
    # Soft radial highlight in the upper-left.
    r = np.sqrt((x - 0.22) ** 2 + (y - 0.16) ** 2)
    glow = np.clip(1 - r / 0.7, 0, 1) ** 2 * 0.24
    rgb = rgb + (255 - rgb) * glow[..., None]
    # Gentle vignette towards the bottom-right for depth.
    r2 = np.sqrt((x - 0.85) ** 2 + (y - 0.9) ** 2)
    shade = np.clip((r2 - 0.35) / 0.7, 0, 1) * 0.22
    rgb = rgb * (1 - shade[..., None])
    return Image.fromarray(np.uint8(np.clip(rgb, 0, 255)), "RGB").convert("RGBA")


def rounded_mask(radius: int, inset: int = 0) -> Image.Image:
    mask = Image.new("L", (S, S), 0)
    d = ImageDraw.Draw(mask)
    d.rounded_rectangle((inset, inset, S - 1 - inset, S - 1 - inset), radius=radius, fill=255)
    return mask


def astroid(cx: float, cy: float, r: float, steps: int = 240, rotate: float = 0.0):
    pts = []
    for i in range(steps):
        t = 2 * math.pi * i / steps
        px = r * math.cos(t) ** 3
        py = r * math.sin(t) ** 3
        if rotate:
            ca, sa = math.cos(rotate), math.sin(rotate)
            px, py = px * ca - py * sa, px * sa + py * ca
        pts.append((cx + px, cy + py))
    return pts


def build_master() -> Image.Image:
    base = gradient_square()

    # Inner glass ring + translucent veil.
    veil = Image.new("RGBA", (S, S), (0, 0, 0, 0))
    vd = ImageDraw.Draw(veil)
    vd.ellipse((196, 196, 828, 828), fill=(20, 12, 48, 46))
    vd.ellipse((196, 196, 828, 828), outline=(255, 255, 255, 70), width=10)
    base = Image.alpha_composite(base, veil)

    # Glow layers behind the sparkles.
    glow = Image.new("RGBA", (S, S), (0, 0, 0, 0))
    gd = ImageDraw.Draw(glow)
    gd.polygon(astroid(458, 528, 292), fill=(255, 255, 255, 150))
    gd.polygon(astroid(744, 300, 118), fill=(140, 255, 240, 170))
    glow = glow.filter(ImageFilter.GaussianBlur(46))
    base = Image.alpha_composite(base, glow)

    # Crisp sparkles with a tiny offset shadow.
    spark = Image.new("RGBA", (S, S), (0, 0, 0, 0))
    sd = ImageDraw.Draw(spark)
    sd.polygon([(x + 8, y + 16) for x, y in astroid(458, 528, 286)], fill=(48, 20, 92, 90))
    spark = spark.filter(ImageFilter.GaussianBlur(14))
    base = Image.alpha_composite(base, spark)

    star = Image.new("RGBA", (S, S), (0, 0, 0, 0))
    td = ImageDraw.Draw(star)
    td.polygon(astroid(458, 528, 286), fill=(255, 255, 255, 255))
    # Small cyan sparkle, top-right.
    td.polygon(astroid(744, 300, 112, rotate=0.0), fill=(168, 255, 245, 255))
    td.polygon(astroid(744, 300, 58, rotate=0.0), fill=(255, 255, 255, 255))
    # Tiny accent sparkle, bottom-right.
    td.polygon(astroid(790, 732, 46, rotate=math.radians(0)), fill=(255, 255, 255, 220))
    base = Image.alpha_composite(base, star)

    # Rounded-square alpha mask.
    mask = rounded_mask(232)
    out = Image.new("RGBA", (S, S), (0, 0, 0, 0))
    out.paste(base, (0, 0), mask)
    return out


def main() -> None:
    ICON_DIR.mkdir(parents=True, exist_ok=True)
    DOCS_DIR.mkdir(parents=True, exist_ok=True)
    master = build_master()
    master.save(ICON_DIR / "icon.png")

    png_sizes = {
        "32x32.png": 32,
        "64x64.png": 64,
        "128x128.png": 128,
        "128x128@2x.png": 256,
        "icon-512.png": 512,
    }
    for name, size in png_sizes.items():
        master.resize((size, size), Image.Resampling.LANCZOS).save(ICON_DIR / name)

    ico_sizes = [(16, 16), (24, 24), (32, 32), (48, 48), (64, 64), (128, 128), (256, 256)]
    master.save(ICON_DIR / "icon.ico", format="ICO", sizes=ico_sizes)

    # A web-friendly copy used by docs / README.
    master.resize((256, 256), Image.Resampling.LANCZOS).save(DOCS_DIR / "icon.png")
    print("icons written to", ICON_DIR)


if __name__ == "__main__":
    main()
