"""Gera os recursos do ZapZap Lite: icone, Zito, fundos e sons (so biblioteca padrao).

Uso: py scripts/lite/recursos.py   (na pasta do projeto)
"""
import math, struct, wave
from pathlib import Path

RAIZ = Path(__file__).resolve().parents[2]
BALAO = "M42 14H78A28 28 0 0 1 106 42V64A28 28 0 0 1 78 92H54L31 108C28 110 24 108 24 104V85A28 28 0 0 1 14 64V42A28 28 0 0 1 42 14Z"
Z = "M44 38H76L44 68H76"
MANGA, NOITE, LIMAO = "#FF6A2B", "#24123A", "#D4F24A"

def grava(caminho, texto):
    p = RAIZ / caminho
    p.parent.mkdir(parents=True, exist_ok=True)
    p.write_text(texto, encoding="utf-8", newline="\n")

def traco(d, cor, w):
    return f'<path d="{d}" fill="none" stroke="{cor}" stroke-width="{w}" stroke-linecap="round" stroke-linejoin="round"/>'

def svg(miolo, lado=120):
    return f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {lado} {lado}" width="{lado}" height="{lado}">\n{miolo}\n</svg>\n'

# Icone: Balao Z no quadrado Manga. O pequeno mostra so o Z.
fundo = f'<rect width="128" height="128" rx="30" fill="{MANGA}"/>'
grande = fundo + f'<g transform="translate(9.500 9.500) scale(.91)"><path d="{BALAO}" fill="{NOITE}"/>{traco(Z, LIMAO, 12)}</g>'
grava("packaging/icons/zapfast.svg", svg(grande, 128))
grava("packaging/icons/zapfast-small.svg", svg(fundo + traco("M38 38H90L38 90H90", NOITE, 19), 128))
grava("packaging/macos/icon-1024.svg", svg(grande, 128))

def zito(nome, olhos, boca):
    grava(f"assets/lite/{nome}.svg", svg(f'<path d="{BALAO}" fill="{MANGA}"/>{olhos}{boca}'))
aberto = f'<circle cx="44" cy="46" r="8" fill="{NOITE}"/><circle cx="76" cy="46" r="8" fill="{NOITE}"/><circle cx="47" cy="43" r="2.800" fill="#fff"/><circle cx="79" cy="43" r="2.800" fill="#fff"/>'
zito("zito", aberto, traco("M46 65Q60 81 74 65", NOITE, 7))
zito("zito-dormindo", traco("M37 47H51", NOITE, 6) + traco("M69 47H83", NOITE, 6), traco("M52 68Q60 74 68 68", NOITE, 6))

# Fundos: peca que se repete sem emenda, na cor do tema (currentColor).
def fundo_svg(nome, w, h, miolo):
    grava(f"assets/lite/{nome}.svg", f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {w} {h}" width="{w}" height="{h}">{miolo}</svg>\n')
onda = lambda y: f'<path d="M0 {y+20}C20 {y} 40 {y} 60 {y+20}S100 {y+40} 120 {y+20}V{y+48}C100 {y+68} 80 {y+68} 60 {y+48}S20 {y+28} 0 {y+48}Z" fill="currentColor"/>'
fundo_svg("calcadao", 120, 60, onda(-60) + onda(0))
fundo_svg("cobogo", 56, 56, '<g fill="none" stroke="currentColor" stroke-width="3"><path d="M28 3C39 14 39 42 28 53C17 42 17 14 28 3Z"/><path d="M3 28C14 17 42 17 53 28C42 39 14 39 3 28Z"/></g>')
fundo_svg("zigue-zague", 48, 40, '<path d="M-24 0L0 24L24 0L48 24L72 0" fill="none" stroke="currentColor" stroke-width="8"/><path d="M-24 40L0 64L24 40L48 64L72 40M-24 -40L0 -16L24 -40L48 -16L72 -40" fill="none" stroke="currentColor" stroke-width="8"/>')

# Sons proprios: notas curtas de marimba sintetizada.
def som(nome, notas, dur):
    taxa = 44100
    buf = [0.0] * int(taxa * dur)
    for inicio, freq, vol in notas:
        for i in range(int(inicio * taxa), len(buf)):
            t = i / taxa - inicio
            env = min(1, t / .004)
            buf[i] += vol * env * (math.exp(-t * 11) * math.sin(2 * math.pi * freq * t) + .28 * math.exp(-t * 26) * math.sin(2 * math.pi * freq * 3.930 * t))
    fim = int(taxa * .03)
    for i in range(fim):
        buf[-1 - i] *= i / fim
    pico = max(map(abs, buf))
    with wave.open(str(RAIZ / "assets/lite" / nome), "wb") as w:
        w.setnchannels(1); w.setsampwidth(2); w.setframerate(taxa)
        w.writeframes(b"".join(struct.pack("<h", int(v / pico * 17000)) for v in buf))
som("mensagem.wav", [(0, 659.26, .8), (.09, 987.77, 1)], .55)
som("mencao.wav", [(0, 659.26, .8), (.09, 987.77, .9), (.18, 1318.51, 1)], .7)
