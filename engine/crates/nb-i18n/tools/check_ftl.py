#!/usr/bin/env python3
"""Vérifie un catalogue Fluent de Dowze Note contre la référence anglaise.

Usage : python3 -I tools/check_ftl.py locales/xx.ftl [locales/en.ftl]
Contrôles : mêmes identifiants, mêmes variables ($nom) par message, sélecteurs avec une variante
par défaut (*[...]), accolades équilibrées. Code de sortie 1 en cas d'erreur.
"""
import re, sys

def parse(path):
    msgs, cur, buf = {}, None, []
    for line in open(path, encoding="utf-8"):
        line = line.rstrip("\n")
        if line.startswith("#") or not line.strip():
            if cur and line.strip() == "":
                pass
            continue
        m = re.match(r"^([a-zA-Z][a-zA-Z0-9_-]*) =(.*)$", line)
        if m:
            if cur:
                msgs[cur] = "\n".join(buf)
            cur, buf = m.group(1), [m.group(2)]
        elif (line.startswith((" ", "\t")) or line.startswith("}")) and cur:
            buf.append(line)
        else:
            print(f"{path}: ligne inattendue : {line!r}")
            msgs["__error__"] = ""
    if cur:
        msgs[cur] = "\n".join(buf)
    return msgs

def variables(text):
    return set(re.findall(r"\$([a-zA-Z][a-zA-Z0-9_-]*)", text))

def main():
    target = sys.argv[1]
    ref = sys.argv[2] if len(sys.argv) > 2 else re.sub(r"[^/]+\.ftl$", "en.ftl", target)
    a, b = parse(ref), parse(target)
    errors = []
    for k in a:
        if k not in b:
            errors.append(f"manquant : {k}")
    for k in b:
        if k not in a:
            errors.append(f"inconnu : {k}")
    for k, v in b.items():
        if k not in a:
            continue
        if variables(v) - variables(a[k]):
            errors.append(f"{k} : variables inconnues {variables(v) - variables(a[k])}")
        if v.count("{") != v.count("}"):
            errors.append(f"{k} : accolades déséquilibrées")
        if "->" in v and "*[" not in v:
            errors.append(f"{k} : sélecteur sans variante par défaut *[...]")
        if "->" not in v and not v.strip():
            errors.append(f"{k} : texte vide")
    for e in errors:
        print(e)
    print(f"{target}: {len(b)} messages, {len(errors)} erreurs")
    sys.exit(1 if errors else 0)

main()
