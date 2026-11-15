#!/bin/sh
# Copie les catalogues Fluent de nb-i18n vers un dossier servi par la coquille Web
# (nb-app compilé avec la fonction `i18n-runtime`).
#
#   engine/crates/nb-i18n/tools/export-catalogs.sh <dossier>
#
# Résultat :
#   <dossier>/core/<langue>.ftl      catalogues du cœur   → add_catalog(langue, "core", texte)
#   <dossier>/shell/<langue>.ftl     catalogues des coquilles → add_catalog(langue, "shell", texte)
#   <dossier>/manifest.json          {"version", "locales", "namespaces", "files": {chemin: empreinte}}
# L'empreinte (SHA-256, 16 caractères) sert de paramètre de cache (`core/de.ftl?v=<empreinte>`).
set -eu
dest=${1:?usage: export-catalogs.sh <dossier>}
here=$(cd "$(dirname "$0")/.." && pwd)
src="$here/locales"
hash() { if command -v shasum >/dev/null 2>&1; then shasum -a 256 "$1"; else sha256sum "$1"; fi | cut -c1-16; }
mkdir -p "$dest/core" "$dest/shell"
locales=""
files=""
for f in "$src"/*.ftl; do
  l=$(basename "$f" .ftl)
  cp "$f" "$dest/core/$l.ftl"
  locales="$locales\"$l\","
  files="$files\"core/$l.ftl\":\"$(hash "$f")\","
  if [ -f "$src/shell/$l.ftl" ]; then
    cp "$src/shell/$l.ftl" "$dest/shell/$l.ftl"
    files="$files\"shell/$l.ftl\":\"$(hash "$src/shell/$l.ftl")\","
  fi
done
version=$(cat "$src"/*.ftl "$src"/shell/*.ftl | (if command -v shasum >/dev/null 2>&1; then shasum -a 256; else sha256sum; fi) | cut -c1-16)
printf '{"version":"%s","primary":"fr","fallback":"en","locales":[%s],"namespaces":["core","shell"],"files":{%s}}\n' \
  "$version" "${locales%,}" "${files%,}" > "$dest/manifest.json"
echo "catalogues copiés dans $dest ($(ls "$dest/core" | wc -l | tr -d ' ') langues)"
