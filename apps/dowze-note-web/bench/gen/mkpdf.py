# Génère un PDF de test (texte + formes) de N pages, écrit à la main (aucun fichier tiers).
import sys
n = int(sys.argv[1]); out = sys.argv[2]
objs = []
def add(s):
    objs.append(s); return len(objs)
font = add("<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica >>")
pages_id = add(None)
kids = []
for i in range(n):
    lines = [f"BT /F1 28 Tf 72 700 Td (Cours de test - page {i+1} / {n}) Tj ET",
             "BT /F1 12 Tf 72 660 Td (Ce document est genere par le banc d'essai de Dowze Note Web.) Tj ET",
             f"0.11 0.52 0.51 rg 72 {420 + (i % 5) * 20} 220 120 re f",
             "0 0 0 RG 2 w 320 420 m 540 560 l S",
             "0.9 0.3 0.25 rg 400 300 m 470 380 l 540 300 l f"]
    for k in range(18):
        lines.append(f"BT /F1 11 Tf 72 {260 - k*12} Td (Ligne {k+1} : Lorem ipsum dolor sit amet, consectetur adipiscing elit.) Tj ET")
    stream = "\n".join(lines)
    c = add(f"<< /Length {len(stream)} >>\nstream\n{stream}\nendstream")
    p = add(f"<< /Type /Page /Parent {pages_id} 0 R /MediaBox [0 0 612 792] /Contents {c} 0 R /Resources << /Font << /F1 {font} 0 R >> >> >>")
    kids.append(p)
objs[pages_id-1] = f"<< /Type /Pages /Kids [{' '.join(f'{k} 0 R' for k in kids)}] /Count {n} >>"
cat = add(f"<< /Type /Catalog /Pages {pages_id} 0 R >>")
b = bytearray(b"%PDF-1.4\n")
offs = []
for i, o in enumerate(objs):
    offs.append(len(b)); b += f"{i+1} 0 obj\n{o}\nendobj\n".encode("latin-1")
x = len(b)
b += f"xref\n0 {len(objs)+1}\n0000000000 65535 f \n".encode()
for o in offs: b += f"{o:010} 00000 n \n".encode()
b += f"trailer\n<< /Size {len(objs)+1} /Root {cat} 0 R >>\nstartxref\n{x}\n%%EOF\n".encode()
open(out, "wb").write(b)
print(out, len(b))
