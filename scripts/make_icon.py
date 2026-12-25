#!/usr/bin/env python3
"""Draws the app icon into assets/. Needs Pillow: pip install pillow"""

from pathlib import Path

from PIL import Image, ImageDraw

SIZE = 1024
SCALE = 4  # supersampling, for smooth edges
TOP = (76, 194, 255)
BOTTOM = (0, 92, 197)
WHITE = (255, 255, 255, 255)


def draw(margin):
    """The icon at SIZE pixels, with `margin` transparent pixels on each side."""
    full = SIZE * SCALE
    inset = margin * SCALE
    side = full - 2 * inset

    ramp = Image.new("RGB", (1, side))
    for y in range(side):
        t = y / (side - 1)
        ramp.putpixel((0, y), tuple(round(a + (b - a) * t) for a, b in zip(TOP, BOTTOM)))
    tile = ramp.resize((side, side))

    mask = Image.new("L", (side, side), 0)
    ImageDraw.Draw(mask).rounded_rectangle((0, 0, side - 1, side - 1), side * 0.225, fill=255)
    icon = Image.new("RGBA", (full, full), (0, 0, 0, 0))
    icon.paste(tile, (inset, inset), mask)

    # Glyph coordinates are fractions of the tile.
    def at(points):
        return [(inset + x * side, inset + y * side) for x, y in points]

    pen = ImageDraw.Draw(icon)
    # "M"
    pen.polygon(
        at([(0.14, 0.70), (0.14, 0.30), (0.25, 0.30), (0.355, 0.44), (0.46, 0.30),
            (0.57, 0.30), (0.57, 0.70), (0.46, 0.70), (0.46, 0.47), (0.355, 0.60),
            (0.25, 0.47), (0.25, 0.70)]),
        fill=WHITE,
    )
    # Down arrow
    pen.polygon(
        at([(0.69, 0.30), (0.80, 0.30), (0.80, 0.51), (0.88, 0.51), (0.745, 0.70),
            (0.61, 0.51), (0.69, 0.51)]),
        fill=WHITE,
    )
    return icon.resize((SIZE, SIZE), Image.LANCZOS)


def main():
    assets = Path(__file__).resolve().parent.parent / "assets"
    assets.mkdir(exist_ok=True)

    # Windows and Linux icons nearly fill their canvas.
    icon = draw(margin=32)
    icon.resize((256, 256), Image.LANCZOS).save(assets / "icon.png")
    sizes = [16, 20, 24, 32, 40, 48, 64, 128, 256]
    icon.save(assets / "icon.ico", sizes=[(s, s) for s in sizes])
    # macOS leaves a wider margin around the tile.
    draw(margin=100).save(assets / "icon.icns")


if __name__ == "__main__":
    main()
