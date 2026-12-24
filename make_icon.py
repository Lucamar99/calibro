#!/usr/bin/env python3
"""Icona Calibro: strumento di calibrazione in miniatura.
Foglio millimetrato chiaro, anello strumento con tacche, cerchio zona morta
tratteggiato arancio, cappuccio stick nero fuori centro, punto arancio.
Disegnata a 1024 e ridotta: leggibile fino a 16px."""
import math
from PIL import Image, ImageDraw

S = 1024
INK = (16, 18, 22, 255)
ORANGE = (255, 77, 0, 255)
PAPER = (247, 248, 246, 255)
GRID = (210, 216, 211, 255)
TICK = (154, 163, 157, 255)

img = Image.new("RGBA", (S, S), (0, 0, 0, 0))
d = ImageDraw.Draw(img)

# foglio con angoli arrotondati + griglia millimetrata ritagliata
mask = Image.new("L", (S, S), 0)
ImageDraw.Draw(mask).rounded_rectangle([8, 8, S - 8, S - 8], radius=190, fill=255)
paper = Image.new("RGBA", (S, S), PAPER)
pd = ImageDraw.Draw(paper)
step = 64
for i in range(step, S, step):
    pd.line([(i, 0), (i, S)], fill=GRID, width=3)
    pd.line([(0, i), (S, i)], fill=GRID, width=3)
img.paste(paper, (0, 0), mask)
d = ImageDraw.Draw(img)
d.rounded_rectangle([14, 14, S - 14, S - 14], radius=184, outline=INK, width=22)

cx = cy = S // 2
R = 360
# disco strumento
d.ellipse([cx - R, cy - R, cx + R, cy + R], fill=(255, 255, 255, 235), outline=INK, width=30)
# tacche
for i in range(24):
    a = i / 24 * 2 * math.pi
    r1, r2 = R - 34, R - 78
    d.line([(cx + math.cos(a) * r1, cy + math.sin(a) * r1),
            (cx + math.cos(a) * r2, cy + math.sin(a) * r2)], fill=TICK, width=14)
# croce centrale
d.line([(cx, cy - R + 96), (cx, cy + R - 96)], fill=(196, 203, 198, 255), width=10)
d.line([(cx - R + 96, cy), (cx + R - 96, cy)], fill=(196, 203, 198, 255), width=10)
# cerchio zona morta tratteggiato arancio
dz = 168
d.ellipse([cx - dz, cy - dz, cx + dz, cy + dz], fill=(255, 77, 0, 26))
for i in range(28):
    a0 = i / 28 * 2 * math.pi
    a1 = a0 + (2 * math.pi / 28) * 0.58
    pts = [(cx + math.cos(a0 + (a1 - a0) * t / 8) * dz,
            cy + math.sin(a0 + (a1 - a0) * t / 8) * dz) for t in range(9)]
    d.line(pts, fill=ORANGE, width=20)
# cappuccio stick fuori centro (drift) con punto arancio
px, py, pr = cx + 150, cy - 104, 118
d.ellipse([px - pr, py - pr, px + pr, py + pr], fill=INK)
d.ellipse([px - 26, py - 26, px + 26, py + 26], fill=ORANGE)
# quadratino arancio: il punto di CALIBRO.
d.rectangle([S - 196, S - 196, S - 118, S - 118], fill=ORANGE)

img.save("assets/calibro-icon-1024.png")
sizes = [16, 24, 32, 48, 64, 128, 256]
img.save("assets/calibro.ico", sizes=[(s, s) for s in sizes])
icon256 = img.resize((256, 256), Image.LANCZOS)
icon256.save("assets/calibro-icon-256.png")
open("assets/calibro-icon-256.rgba", "wb").write(icon256.tobytes())

# anteprima: grande + scala reale su chiaro e scuro
sheet = Image.new("RGBA", (900, 620), (255, 255, 255, 255))
sd = ImageDraw.Draw(sheet)
sheet.paste(img.resize((480, 480), Image.LANCZOS), (40, 70), img.resize((480, 480), Image.LANCZOS))
sd.rectangle([560, 70, 860, 370], fill=(32, 34, 38, 255))
sd.rectangle([560, 390, 860, 550], fill=(238, 240, 238, 255))
for i, s in enumerate([64, 48, 32, 24, 16]):
    ic = img.resize((s, s), Image.LANCZOS)
    sheet.paste(ic, (585 + i * 56, 110), ic)
    sheet.paste(ic, (585 + i * 56, 430), ic)
    sd.text((585 + i * 56, 200), f"{s}px", fill=(200, 200, 200, 255))
sheet.save("/home/hatch/workspace/your_files/Calibro-icona-anteprima.png")
print("icon ok")
