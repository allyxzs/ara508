#!/usr/bin/env python3
"""Gera assets/print.png e assets/demo.gif (820x460) da saída real da demo:
a caixa organizadora semanal na parede de azulejos, com o relógio."""
import json
import math
import os
import subprocess

from PIL import Image, ImageDraw, ImageFont

W, H = 820, 460
FUNDO = (219, 231, 216)
AZULEJO = (185, 201, 189)
CAIXA = (244, 234, 210)
BORDA = (138, 106, 61)
TAMPA = (207, 227, 214)
TAMPA_BORDA = (127, 160, 141)
TINTA = (51, 36, 15)
VERDE = (46, 111, 94)
VERDE_ESC = (46, 74, 56)
VERMELHO = (179, 64, 46)
CREME = (255, 250, 240)
DIAS = ["SEG", "TER", "QUA", "QUI", "SEX", "SÁB", "DOM"]
PERIODOS = [("manha", "MANHÃ"), ("tarde", "TARDE"), ("noite", "NOITE")]


def fonte(tamanho, negrito=False):
    for caminho in ("/usr/share/fonts/truetype/dejavu/DejaVuSerif-Bold.ttf"
                    if negrito else
                    "/usr/share/fonts/truetype/dejavu/DejaVuSerif.ttf",
                    "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf"):
        if os.path.exists(caminho):
            return ImageFont.truetype(caminho, tamanho)
    return ImageFont.load_default()


def cena(demo, abertura=1.0, marcado=False):
    """abertura anima a tampa de terça; marcado mostra o ✓ das 08:00."""
    im = Image.new("RGB", (W, H), FUNDO)
    d = ImageDraw.Draw(im)
    for x in range(0, W, 64):
        d.line([x, 0, x, H], fill=AZULEJO, width=2)
    for y in range(0, H, 64):
        d.line([0, y, W, y], fill=AZULEJO, width=2)
    d.text((W // 2, 30), "ARA 508 — Terceira Idade", font=fonte(30, True),
           fill=VERDE_ESC, anchor="mm")
    d.text((W // 2, 58), "cuidados, remédios, companhia e autonomia · a caixinha da semana",
           font=fonte(15), fill=(71, 97, 79), anchor="mm")

    # caixa organizadora
    d.rounded_rectangle([36, 82, 596, 372], 16, fill=CAIXA, outline=BORDA, width=4)
    d.rounded_rectangle([150, 94, 482, 122], 8, fill=CREME, outline=BORDA, width=2)
    d.text((316, 108), "caixa da semana · Dona Lúcia (fictícia)",
           font=fonte(14, True), fill=TINTA, anchor="mm")
    col_x = [52 + i * 76 for i in range(7)]
    for i, dia in enumerate(DIAS):
        hoje = dia == "TER"
        d.rounded_rectangle([col_x[i], 132, col_x[i] + 66, 158], 7,
                            fill=VERDE if hoje else (216, 198, 156))
        d.text((col_x[i] + 33, 145), dia, font=fonte(15, True),
               fill=(255, 255, 255) if hoje else (93, 68, 41), anchor="mm")
    for linha, (chave, rotulo) in enumerate(PERIODOS):
        y = 168 + linha * 66
        d.text((52, y - 4), rotulo, font=fonte(11, True), fill=(122, 92, 51))
        for i in range(7):
            n = demo["grade_semana"][i][chave]
            sobe = 0
            cor, borda = TAMPA, TAMPA_BORDA
            if i == 1:  # tampa de terça abrindo
                sobe = int(14 * abertura)
                cor, borda = (243, 226, 186), VERMELHO
            caixa = [col_x[i], y + 8 - sobe, col_x[i] + 66, y + 56 - sobe]
            d.rounded_rectangle(caixa, 10, fill=cor, outline=borda,
                                width=3 if i == 1 else 2)
            d.text((col_x[i] + 33, y + 26 - sobe), str(n),
                   font=fonte(22, True), fill=VERDE_ESC, anchor="mm")
            d.text((col_x[i] + 33, y + 46 - sobe), "●" * min(n, 3),
                   font=fonte(9), fill=VERMELHO, anchor="mm")

    # relógio de parede (09:30 da referência; o ponteiro anda com a abertura)
    cx, cy, r = 700, 196, 92
    d.ellipse([cx - r, cy - r, cx + r, cy + r], fill=(109, 76, 47))
    d.ellipse([cx - r + 12, cy - r + 12, cx + r - 12, cy + r - 12],
              fill=(253, 251, 244), outline=(216, 198, 156), width=3)
    for num in range(1, 13):
        a = num * math.pi / 6
        d.text((cx + 62 * math.sin(a), cy - 62 * math.cos(a)), str(num),
               font=fonte(17, True), fill=(93, 68, 41), anchor="mm")
    hora_a = (9.25 + abertura * 0.25) * math.pi / 6
    min_a = (15 + abertura * 15) * math.pi / 30
    d.line([cx, cy, cx + 42 * math.sin(hora_a), cy - 42 * math.cos(hora_a)],
           fill=TINTA, width=8)
    d.line([cx, cy, cx + 64 * math.sin(min_a), cy - 64 * math.cos(min_a)],
           fill=VERDE, width=6)
    d.ellipse([cx - 7, cy - 7, cx + 7, cy + 7], fill=VERMELHO)
    d.text((cx, cy + r + 24), "terça-feira", font=fonte(17, True),
           fill=VERDE_ESC, anchor="mm")
    d.text((cx, cy + r + 48), "15/12/2026 · 09:30", font=fonte(14),
           fill=TINTA, anchor="mm")

    # faixa de baixo: hoje + próximo + ressalva
    feitos = demo["marcados_hoje"] + (1 if marcado else 0)
    d.rounded_rectangle([36, 384, W - 36, 446], 10, fill=CREME,
                        outline=BORDA, width=2)
    prox = demo["proximos"][0]
    d.text((56, 402),
           f"hoje: {feitos} de {demo['total_hoje']} marcados"
           f" · próximo cadastrado: "
           f"{prox['horario']} (daqui a {prox['minutos_ate']} min)",
           font=fonte(16, True), fill=TINTA, anchor="lm")
    d.text((56, 428),
           "só organiza horários informados — não orienta medicação nem dose · 100% local",
           font=fonte(14), fill=VERMELHO, anchor="lm")
    return im


def main():
    raiz = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..")
    saida = subprocess.run([os.path.join(raiz, "bin/ara508"), "demo"],
                           capture_output=True, text=True, check=True)
    demo = json.loads(saida.stdout)
    cena(demo, 1.0).save(os.path.join(raiz, "assets/print.png"))
    quadros = ([cena(demo, p / 6) for p in range(0, 7)]
               + [cena(demo, 1.0)] * 2
               + [cena(demo, 1.0, marcado=True)] * 3)
    quadros[0].save(os.path.join(raiz, "assets/demo.gif"), save_all=True,
                    append_images=quadros[1:], duration=420, loop=0)
    print(f"print.png e demo.gif gerados ({len(quadros)} quadros)")


if __name__ == "__main__":
    main()
