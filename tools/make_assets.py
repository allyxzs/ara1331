#!/usr/bin/env python3
"""Generate assets/print.png and assets/demo.gif with PIL.

Draws the real UI language of ARA 1331: deep library-green dashboard,
brass trail nodes, glass cards, big numbers. Deterministic, offline.
"""
from PIL import Image, ImageDraw, ImageFont
import os

ROOT = os.path.join(os.path.dirname(__file__), "..")
ASSETS = os.path.join(ROOT, "assets")
os.makedirs(ASSETS, exist_ok=True)

BG = (7, 19, 14)
PANEL = (12, 36, 24)
CARD = (18, 46, 32)
GREEN = (52, 211, 153)
DEEP = (20, 83, 45)
BRASS = (227, 185, 89)
PARCH = (242, 234, 216)
MUTED = (157, 184, 166)

FD = "/usr/share/fonts/truetype/dejavu/"
def font(name, size):
    try:
        return ImageFont.truetype(FD + name, size)
    except OSError:
        return ImageFont.load_default()

SERIF_B = lambda s: font("DejaVuSerif-Bold.ttf", s)
SERIF = lambda s: font("DejaVuSerif.ttf", s)
SANS = lambda s: font("DejaVuSans.ttf", s)
SANS_B = lambda s: font("DejaVuSans-Bold.ttf", s)

STOPS = [
    ("1", "The Odyssey", "Homer · 750 BC · adventure", 2056, "days 1-59"),
    ("2", "Grande Sertão: Veredas", "João Guimarães Rosa · 1956 · adventure", 2371, "days 60-127"),
    ("3", "Frankenstein", "Mary Shelley · 1818 · creation", 840, "days 128-151"),
    ("4", "Pride and Prejudice", "Jane Austen · 1813 · love", 1296, "days 152-189"),
    ("5", "Dom Casmurro", "Machado de Assis · 1899 · love", 768, "days 190-211"),
    ("6", "One Hundred Years of Solitude", "Gabriel García Márquez · 1967 · memory", 1418, "days 212-252"),
]
MAX_MIN = max(s[3] for s in STOPS)


def rounded(d, box, r, fill=None, outline=None, width=1):
    d.rounded_rectangle(box, radius=r, fill=fill, outline=outline, width=width)


def draw_scene(w, h, progress=1.0, compact=False):
    """progress 0..1 reveals stops along the trail (for the GIF)."""
    img = Image.new("RGB", (w, h), BG)
    d = ImageDraw.Draw(img, "RGBA")
    # ambient glows
    d.ellipse([w * 0.55, -h * 0.45, w * 1.25, h * 0.35], fill=(20, 83, 45, 70))
    d.ellipse([-w * 0.3, h * 0.25, w * 0.25, h * 0.85], fill=(227, 185, 89, 26))
    m = 44 if not compact else 30
    d.text((m, 30), "ARA 1331 · FAMILY 13XX · CULTURE, MEMORY & FUTURE",
           font=SANS_B(14 if not compact else 11), fill=BRASS)
    d.text((m, 54), "Literature Guide", font=SERIF_B(46 if not compact else 34), fill=PARCH)
    d.text((m, 112 if not compact else 96),
           "A guided reading trail: stops, estimated time, a narrator per work.",
           font=SERIF(17 if not compact else 13), fill=MUTED)
    # language pills
    px = w - m - 196
    rounded(d, [px, 36, px + 196, 74], 19, fill=(255, 255, 255, 22), outline=(255, 255, 255, 50))
    for i, lb in enumerate(["EN", "PT", "ES"]):
        x = px + 8 + i * 62
        if i == 0:
            rounded(d, [x, 42, x + 56, 68], 13, fill=GREEN)
            d.text((x + 17, 47), lb, font=SANS_B(15), fill=(6, 40, 26))
        else:
            d.text((x + 17, 47), lb, font=SANS_B(15), fill=MUTED)
    # stat cards
    stats = [("252", "DAYS ON THE TRAIL"), ("2550", "PAGES IN TOTAL"),
             ("145.8", "HOURS OF READING"), ("2717", "YEARS OF LITERATURE")]
    sy = 148 if not compact else 126
    sw = (w - 2 * m - 3 * 14) / 4
    for i, (num, lb) in enumerate(stats):
        x = m + i * (sw + 14)
        rounded(d, [x, sy, x + sw, sy + 86], 18, fill=(255, 255, 255, 16),
                outline=(255, 255, 255, 38))
        d.text((x + 18, sy + 12), num, font=SERIF_B(36), fill=(167, 243, 201))
        d.text((x + 18, sy + 58), lb, font=SANS(11), fill=MUTED)
    # trail
    ty = sy + 112
    row_h = (h - ty - 34) / len(STOPS)
    shown = max(1, int(round(progress * len(STOPS))))
    # dashed spine
    spine_x = m + 27
    y = ty + 10
    while y < ty + row_h * shown - 12:
        d.line([spine_x, y, spine_x, min(y + 8, ty + row_h * shown)], fill=(47, 107, 74), width=3)
        y += 16
    for i, (pos, title, meta, minutes, when) in enumerate(STOPS[:shown]):
        cy = ty + i * row_h
        card_h = row_h - 12
        # node
        r = 26
        d.ellipse([spine_x - r, cy + 6, spine_x + r, cy + 6 + 2 * r],
                  fill=(10, 32, 21), outline=BRASS, width=2)
        tw = d.textlength(pos, font=SERIF_B(21))
        d.text((spine_x - tw / 2, cy + 20), pos, font=SERIF_B(21), fill=BRASS)
        # card
        cx = m + 76
        rounded(d, [cx, cy, w - m, cy + card_h], 18, fill=(255, 255, 255, 14),
                outline=(255, 255, 255, 34))
        d.text((cx + 20, cy + 10), title, font=SERIF_B(21 if not compact else 17), fill=PARCH)
        d.text((cx + 20, cy + 40), meta, font=SANS(13), fill=MUTED)
        # bar
        bw = (w - m - cx - 240) * minutes / MAX_MIN
        by = cy + card_h - 24
        rounded(d, [cx + 20, by, w - m - 220, by + 10], 5, fill=(255, 255, 255, 26))
        if bw > 10:
            rounded(d, [cx + 20, by, cx + 20 + bw, by + 10], 5, fill=GREEN)
        d.text((w - m - 205, by - 4), f"{minutes} min · {when}", font=SANS_B(13), fill=BRASS)
    return img


def main():
    print_img = draw_scene(1280, 960, progress=1.0)
    print_img.save(os.path.join(ASSETS, "print.png"))
    frames = [draw_scene(960, 720, progress=p, compact=True)
              for p in (0.17, 0.34, 0.5, 0.67, 0.84, 1.0, 1.0)]
    frames[0].save(os.path.join(ASSETS, "demo.gif"), save_all=True,
                   append_images=frames[1:], duration=650, loop=0)
    print("wrote assets/print.png and assets/demo.gif")


if __name__ == "__main__":
    main()
