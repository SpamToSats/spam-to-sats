#!/usr/bin/env python3
"""Draw the launcher icon: a Bitcoin coin over a short chain of blocks.

Writes android/res/drawable*/icon.png and the adaptive foreground icon_fg.png.
Usage: python3 tools/icon.py
"""
from pathlib import Path
from PIL import Image, ImageDraw, ImageFont

ROOT = Path(__file__).resolve().parent.parent
RES = ROOT / "android" / "res"
K = 4                      # supersampling
S = 432 * K                # the adaptive foreground is 432 px (108 dp at xxxhdpi)
BOLD = "/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf"

def px(v):
    return int(round(v * K))

def bitcoin(size, colour):
    """The Bitcoin sign: a bold B with two strokes above and below, tilted."""
    im = Image.new("RGBA", (size, size), (0, 0, 0, 0))
    d = ImageDraw.Draw(im)
    font = ImageFont.truetype(BOLD, int(size * 0.74))
    box = d.textbbox((0, 0), "B", font=font)
    w, h = box[2] - box[0], box[3] - box[1]
    x, y = (size - w) / 2 - box[0] + size * 0.02, (size - h) / 2 - box[1]
    d.text((x, y), "B", font=font, fill=colour)
    top, bottom = y + box[1], y + box[3]
    bar, tall = size * 0.075, size * 0.105
    for cx in (size * 0.40, size * 0.56):
        d.rectangle([cx - bar / 2, top - tall, cx + bar / 2, top + 2], fill=colour)
        d.rectangle([cx - bar / 2, bottom - 2, cx + bar / 2, bottom + tall], fill=colour)
    return im.rotate(-14, resample=Image.BICUBIC)

def draw():
    im = Image.new("RGBA", (S, S), (0, 0, 0, 0))
    d = ImageDraw.Draw(im)
    # The tile, with the faint grid of the game.
    a, b = px(82), px(350)
    tile = Image.new("RGBA", (S, S), (0, 0, 0, 0))
    td = ImageDraw.Draw(tile)
    td.rounded_rectangle([a, a, b, b], radius=px(54), fill="#0B1019")
    for g in range(a, b, px(22)):
        td.line([g, a, g, b], fill="#111A2A", width=K)
        td.line([a, g, b, g], fill="#111A2A", width=K)
    mask = Image.new("L", (S, S), 0)
    ImageDraw.Draw(mask).rounded_rectangle([a, a, b, b], radius=px(54), fill=255)
    im.paste(tile, (0, 0), mask)
    # A chain of three blocks; the newest one is yours.
    y0, side, gap = px(262), px(56), px(24)
    x0 = (S - (3 * side + 2 * gap)) // 2
    for i in range(3):
        x = x0 + i * (side + gap)
        if i:
            d.line([x - gap, y0 + side // 2, x, y0 + side // 2], fill="#4CFFA0", width=px(5))
        d.rounded_rectangle([x, y0, x + side, y0 + side], radius=px(9), fill="#152033",
                            outline="#FFB547" if i == 2 else "#3C5170", width=px(4))
    # The coin.
    cx, cy, r = S // 2, px(172), px(80)
    d.ellipse([cx - r, cy - r + px(7), cx + r, cy + r + px(7)], fill="#8A4E08")
    d.ellipse([cx - r, cy - r, cx + r, cy + r], fill="#F7931A")
    d.ellipse([cx - r + px(9), cy - r + px(9), cx + r - px(9), cy + r - px(9)], outline="#FFC46B", width=px(3))
    sign = bitcoin(px(150), "#FFFFFF")
    im.alpha_composite(sign, (cx - sign.width // 2, cy - sign.height // 2))
    return im

def main():
    big = draw()
    big.resize((432, 432), Image.LANCZOS).save(RES / "drawable-xxxhdpi" / "icon_fg.png")
    # Legacy icons: the tile alone, edge to edge.
    tile = big.crop((px(76), px(76), px(356), px(356)))
    for folder, size in [("drawable", 96), ("drawable-xhdpi", 96), ("drawable-xxhdpi", 144), ("drawable-xxxhdpi", 192)]:
        tile.resize((size, size), Image.LANCZOS).save(RES / folder / "icon.png")
    big.resize((432, 432), Image.LANCZOS).save(ROOT / "out" / "icon-preview.png")

if __name__ == "__main__":
    main()
