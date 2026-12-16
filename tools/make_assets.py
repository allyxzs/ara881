#!/usr/bin/env python3
"""Desenha assets/print.png e assets/demo.gif do ARA 881 com PIL:
o mapa do tesouro enrolado sobre a mesa do capitão, ilha pirata,
trilha tracejada, X vermelho e bússola de latão."""
import math
import os

from PIL import Image, ImageDraw, ImageFont

RAIZ = os.path.join(os.path.dirname(__file__), "..")
ASSETS = os.path.join(RAIZ, "assets")

SERIF_B = "/usr/share/fonts/truetype/dejavu/DejaVuSerif-Bold.ttf"
SERIF = "/usr/share/fonts/truetype/dejavu/DejaVuSerif.ttf"


def fonte(tamanho, bold=True):
    return ImageFont.truetype(SERIF_B if bold else SERIF, tamanho)


PARADAS = [  # (x, y, rótulo) da demo, semente 42
    (58, 16, "Pedra da Caveira"),
    (88, 76, "Baía dos Caranguejos"),
    (38, 30, "Caverna do Eco"),
    (44, 70, "Floresta dos Sussurros"),
    (26, 62, "Palmeira Torta"),
    (12, 78, "Praia da Âncora"),
]


def cena(largura, altura, progresso=1.0, agulha=35, pulso=1.0):
    img = Image.new("RGB", (largura, altura), (74, 50, 32))
    d = ImageDraw.Draw(img, "RGBA")
    # tábuas da mesa
    for x in range(0, largura, 150):
        d.line([(x, 0), (x, altura)], fill=(52, 36, 22), width=4)
    mx, my = 90, 70
    mw, mh = largura - 180, altura - 150
    # pergaminho
    d.rectangle([mx, my, mx + mw, my + mh], fill=(236, 217, 168), outline=(138, 106, 53), width=4)
    for cx, cy, r in [(mx + 90, my + mh - 70, 80), (mx + mw - 80, my + 60, 60)]:
        d.ellipse([cx - r, cy - r, cx + r, cy + r], fill=(160, 110, 45, 55))
    # mar dentro do mapa
    d.rectangle([mx + 18, my + 18, mx + mw - 18, my + mh - 18], fill=(168, 200, 196))
    for i in range(26):
        x = mx + 36 + (i * 173) % (mw - 110)
        y = my + 34 + (i * 97) % (mh - 80)
        d.arc([x, y, x + 42, y + 16], 180, 360, fill=(78, 122, 138), width=3)

    def px(x):
        return mx + 40 + x / 100 * (mw - 80)

    def py(y):
        return my + 46 + y / 100 * (mh - 92)

    ilha = [(px(x), py(y)) for x, y in
            [(13, 52), (22, 22), (38, 9), (58, 5), (80, 13), (93, 36), (91, 72), (70, 93), (44, 97), (20, 89), (9, 70)]]
    d.polygon(ilha, fill=(232, 210, 154), outline=(138, 106, 53), width=5)
    mata = [(px(x), py(y)) for x, y in
            [(20, 52), (28, 28), (40, 16), (57, 12), (76, 19), (86, 38), (84, 67), (67, 85), (46, 89), (27, 81), (17, 66)]]
    d.polygon(mata, fill=(143, 188, 98), outline=(78, 122, 53), width=3)
    # montanha
    d.polygon([(px(46), py(52)), (px(55), py(28)), (px(64), py(52))],
              fill=(154, 138, 118), outline=(110, 95, 76), width=3)
    d.polygon([(px(52), py(36)), (px(55), py(28)), (px(58), py(36)), (px(55), py(33))], fill=(244, 239, 226))
    # palmeiras
    for x, y in [(28, 38), (72, 76)]:
        bx, by = px(x), py(y)
        d.line([(bx, by), (bx + 12, by - 46)], fill=(107, 74, 38), width=7)
        for ang in (-160, -110, -60, -15):
            ex = bx + 12 + 44 * math.cos(math.radians(ang))
            ey = by - 46 + 26 * math.sin(math.radians(ang))
            d.line([(bx + 12, by - 46), (ex, ey)], fill=(62, 122, 46), width=6)
    # navio
    nx, ny = px(9), py(20)
    d.polygon([(nx - 36, ny + 24), (nx + 36, ny + 24), (nx + 22, ny + 44), (nx - 22, ny + 44)], fill=(107, 74, 38))
    d.line([(nx, ny + 24), (nx, ny - 40)], fill=(74, 52, 16), width=4)
    d.polygon([(nx, ny - 38), (nx + 30, ny + 6), (nx, ny + 6)], fill=(247, 234, 208), outline=(74, 52, 16))
    d.polygon([(nx, ny - 40), (nx + 24, ny - 33), (nx, ny - 26)], fill=(38, 34, 30))
    # trilha tracejada (com progresso para o gif)
    pontos = [(px(x), py(y)) for x, y, _ in PARADAS]
    segmentos = []
    total = 0.0
    for a, b in zip(pontos, pontos[1:]):
        comp = math.dist(a, b)
        segmentos.append((a, b, comp))
        total += comp
    restante = total * progresso
    for a, b, comp in segmentos:
        if restante <= 0:
            break
        frac = min(1.0, restante / comp)
        fim = (a[0] + (b[0] - a[0]) * frac, a[1] + (b[1] - a[1]) * frac)
        passos = max(2, int(comp * frac / 16))
        for i in range(passos):
            if i % 2 == 0:
                t0, t1 = i / passos, min(1.0, (i + 1) / passos)
                d.line([(a[0] + (fim[0] - a[0]) * t0, a[1] + (fim[1] - a[1]) * t0),
                        (a[0] + (fim[0] - a[0]) * t1, a[1] + (fim[1] - a[1]) * t1)],
                       fill=(122, 46, 29), width=5)
        restante -= comp
    # paradas e X
    f_num = fonte(24)
    f_rot = fonte(19, bold=False)
    for i, (x, y, rotulo) in enumerate(PARADAS):
        cx, cy = px(x), py(y)
        if i == len(PARADAS) - 1:
            r = 24 * pulso
            d.line([(cx - r, cy - r), (cx + r, cy + r)], fill=(179, 35, 27), width=13)
            d.line([(cx + r, cy - r), (cx - r, cy + r)], fill=(179, 35, 27), width=13)
        else:
            d.ellipse([cx - 20, cy - 20, cx + 20, cy + 20], fill=(247, 234, 208), outline=(122, 46, 29), width=4)
            d.text((cx, cy), str(i + 1), font=f_num, fill=(93, 36, 19), anchor="mm")
        d.text((cx, cy + 34), rotulo, font=f_rot, fill=(61, 44, 20), anchor="ma")
    # título
    d.text((largura / 2, my + 30), "Ilha do Papagaio", font=fonte(34), fill=(93, 36, 19), anchor="ma")
    # rolos do pergaminho
    for rx in (mx - 34, mx + mw - 18):
        d.rounded_rectangle([rx, my - 26, rx + 52, my + mh + 26], radius=26,
                            fill=(232, 210, 154), outline=(122, 90, 40), width=4)
        d.line([(rx + 14, my - 10), (rx + 14, my + mh + 10)], fill=(190, 158, 96), width=5)
        d.ellipse([rx + 8, my - 40, rx + 44, my - 14], fill=(217, 189, 127), outline=(122, 90, 40), width=3)
        d.ellipse([rx + 8, my + mh + 14, rx + 44, my + mh + 40], fill=(217, 189, 127), outline=(122, 90, 40), width=3)
    # bússola de latão
    bx, by, br = largura - 150, 128, 62
    d.ellipse([bx - br, by - br, bx + br, by + br], fill=(247, 234, 208), outline=(138, 106, 53), width=9)
    d.text((bx, by - br + 12), "N", font=fonte(22), fill=(179, 35, 27), anchor="ma")
    ang = math.radians(agulha - 90)
    d.polygon([(bx + 46 * math.cos(ang), by + 46 * math.sin(ang)),
               (bx + 11 * math.cos(ang + 2.2), by + 11 * math.sin(ang + 2.2)),
               (bx + 11 * math.cos(ang - 2.2), by + 11 * math.sin(ang - 2.2))], fill=(179, 35, 27))
    d.polygon([(bx - 46 * math.cos(ang), by - 46 * math.sin(ang)),
               (bx + 11 * math.cos(ang + 2.2), by + 11 * math.sin(ang + 2.2)),
               (bx + 11 * math.cos(ang - 2.2), by + 11 * math.sin(ang - 2.2))], fill=(93, 74, 38))
    d.ellipse([bx - 9, by - 9, bx + 9, by + 9], fill=(138, 106, 53))
    # legenda inferior
    d.text((largura / 2, altura - 52),
           "ARA 881 · Caça ao Tesouro — 6 paradas · 2164 passos · o X marca o tesouro",
           font=fonte(24), fill=(242, 223, 174), anchor="ma")
    return img


def main():
    os.makedirs(ASSETS, exist_ok=True)
    cena(1280, 800).save(os.path.join(ASSETS, "print.png"))
    quadros = []
    for i in range(24):
        progresso = min(1.0, i / 17)
        agulha = 35 + 160 * math.sin(i / 3.2) * math.exp(-i / 14)
        pulso = 1.0 + 0.16 * math.sin(i * 0.9) if progresso >= 1 else 1.0
        quadros.append(cena(880, 550, progresso, agulha, pulso))
    quadros[0].save(os.path.join(ASSETS, "demo.gif"), save_all=True,
                    append_images=quadros[1:], duration=110, loop=0)
    print("print.png e demo.gif desenhados")


if __name__ == "__main__":
    main()
