"""Traducoes em portugues que faltam no catalogo do ZapFast.

  py scripts/lite/traducao.py lista            mostra o que falta (uma linha por texto)
  py scripts/lite/traducao.py aplica ARQUIVO   aplica linhas "numero|traducao"
"""
import re, sys
from pathlib import Path

PO = Path(__file__).resolve().parents[2] / "assets/i18n/pt-BR.po"
CAMPO = re.compile(r'^(msgctxt|msgid_plural|msgid|msgstr(?:\[\d\])?) ((?:"(?:[^"\\]|\\.)*"\n?)+)', re.M)

def junta(t): return "".join(re.findall(r'"((?:[^"\\]|\\.)*)"', t))
def blocos():
    texto = PO.read_text(encoding="utf-8")
    return texto.split("\n\n")
def falta(b):
    if re.search(r"^#~", b, re.M): return False
    c = {k: junta(v) for k, v in CAMPO.findall(b + "\n")}
    if not c.get("msgid"): return False
    return "fuzzy" in b.split("msgid")[0] or any(not v for k, v in c.items() if k.startswith("msgstr"))

def main():
    bs = blocos()
    faltam = [i for i, b in enumerate(bs) if falta(b)]
    if sys.argv[1] == "lista":
        for i in faltam:
            c = {k: junta(v) for k, v in CAMPO.findall(bs[i] + "\n")}
            ctx = f"[{c['msgctxt']}] " if "msgctxt" in c else ""
            print(f"{i}|{ctx}{c['msgid']}" + (f" || {c['msgid_plural']}" if "msgid_plural" in c else ""))
        return
    novas = {}
    for linha in Path(sys.argv[2]).read_text(encoding="utf-8").splitlines():
        if "|" in linha:
            n, t = linha.split("|", 1)
            novas[int(n)] = t
    for i, t in novas.items():
        if i not in faltam: print("ignorado", i); continue
        b = bs[i]
        c = {k: junta(v) for k, v in CAMPO.findall(b + "\n")}
        marcas = lambda s: sorted(re.findall(r"\{[^}]*\}", s))
        partes = [p.strip() for p in t.split(" || ")]
        fontes = [c["msgid"]] + ([c["msgid_plural"]] if "msgid_plural" in c else [])
        if len(partes) != len(fontes) or any(marcas(p) != marcas(f) for p, f in zip(partes, fontes)):
            print("conferir", i, c["msgid"], "=>", t); continue
        b = re.sub(r"^#\|.*\n", "", b, flags=re.M)
        b = re.sub(r", fuzzy", "", b); b = re.sub(r"^#\s*\n", "", b, flags=re.M)
        b = b[: re.search(r"^msgstr", b, re.M).start()]
        esc = lambda s: re.sub(r'(?<!\\)"', r'\\"', s)
        if "msgid_plural" in c:
            b += "".join(f'msgstr[{n}] "{esc(p)}"\n' for n, p in enumerate(partes))
        else:
            b += f'msgstr "{esc(partes[0])}"\n'
        bs[i] = b.rstrip("\n")
    PO.write_text("\n\n".join(bs), encoding="utf-8", newline="\n")
    print("aplicadas", len(novas))
main()
