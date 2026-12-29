#!/bin/bash
# The translations of the window: the texts are found in the sources (the calls tr, trc, tr_n, n_, tr_f! and tr_nf! of crates/atlas-gtk/src/i18n.rs),
# kept in po/git-atlas.pot, merged into one po/<language>.po for each language of po/LINGUAS, and compiled into catalogs for the program.
#
#   tools/i18n.sh extract        rewrite po/git-atlas.pot from the sources
#   tools/i18n.sh update         extract, then merge the new texts into every po/<language>.po
#   tools/i18n.sh build [dir]    compile the catalogs into <dir>/<language>/LC_MESSAGES/git-atlas.mo (default: target/locale)
#   tools/i18n.sh check          the template is current, every catalog compiles with its formats intact; prints how complete each one is
#   tools/i18n.sh new <language> start po/<language>.po from the template and add it to po/LINGUAS
#
# Needs the gettext tools (xgettext, msgmerge, msgattrib, msgfmt, msginit).
set -euo pipefail

here="$(cd "$(dirname "$0")/.." && pwd)"
cd "$here"
pot=po/git-atlas.pot

for tool in xgettext msgmerge msgattrib msgfmt msginit; do
  command -v "$tool" > /dev/null || { echo "i18n.sh: $tool not found; install the gettext tools" >&2; exit 2; }
done

languages() { grep -v '^#' po/LINGUAS | tr -s ' \n' '\n' | grep -v '^$'; }

# The pot without its creation date, so that running it again changes nothing.
extract_to() {
  find crates -name '*.rs' -not -path '*/tests/*' -not -name i18n.rs | LC_ALL=C sort > "$1.files"
  xgettext --from-code=UTF-8 -L Rust --files-from="$1.files" --output="$1" --no-wrap --sort-by-file --add-location=file \
    --package-name=git-atlas --msgid-bugs-address=https://github.com/Anoerak/git-atlas/issues --copyright-holder= \
    -k -ktr -ktrc:1c,2 -ktr_n:1,2 -kn_ -ktr_f! -ktr_nf!:1,2 -ktl -ktl_n:1,2 -ktlf! -ktlnf!:1,2 --add-comments=Translators \
    --flag=tr_f!:1:rust-format --flag=tr_nf!:1:rust-format --flag=tr_nf!:2:rust-format --flag=tr_n:1:rust-format --flag=tr_n:2:rust-format \
    --flag=tlf!:1:rust-format --flag=tlnf!:1:rust-format --flag=tlnf!:2:rust-format --flag=tl_n:1:rust-format --flag=tl_n:2:rust-format
  rm -f "$1.files"
  sed -i -e '/^"POT-Creation-Date:/d' \
    -e '1,/^$/{s/^# SOME DESCRIPTIVE TITLE\./# Texts of Git Atlas for Linux./;/^# Copyright (C) YEAR/d;/^# This file is distributed/d;/^# This file is put in the public domain/d;/^# FIRST AUTHOR/d;/^#$/d}' "$1"
}

extract() {
  local tmp
  tmp="$(mktemp)"
  extract_to "$tmp"
  if [ -f "$pot" ] && cmp -s "$tmp" "$pot"; then rm -f "$tmp"; else mv "$tmp" "$pot"; fi
}

case "${1:-}" in
  extract) extract ;;
  update)
    extract
    for lang in $(languages); do
      msgmerge --quiet --update --backup=none --no-wrap "po/$lang.po" "$pot"
      msgattrib --no-obsolete --no-wrap --output-file="po/$lang.po" "po/$lang.po"
    done
    ;;
  build)
    out="${2:-target/locale}"
    for lang in $(languages); do
      mkdir -p "$out/$lang/LC_MESSAGES"
      msgfmt --check --check-format --output-file="$out/$lang/LC_MESSAGES/git-atlas.mo" "po/$lang.po"
    done
    ;;
  check)
    tmp="$(mktemp)"
    trap 'rm -f "$tmp"' EXIT
    extract_to "$tmp"
    cmp -s "$tmp" "$pot" || { echo "po/git-atlas.pot is out of date: run tools/i18n.sh update" >&2; exit 1; }
    total=$(grep -c '^msgid ' "$pot")
    total=$((total - 1))
    for lang in $(languages); do
      msgfmt --check --check-format --output-file=/dev/null "po/$lang.po"
      # A text of the template that the catalog lacks is shown in English, which is allowed; a text that the sources no longer have is not.
      if grep -q '^#~' "po/$lang.po"; then echo "po/$lang.po holds texts that no longer exist: run tools/i18n.sh update" >&2; exit 1; fi
      stats=$(msgfmt --statistics --output-file=/dev/null "po/$lang.po" 2>&1)
      printf '%-6s %s (of %s texts)\n' "$lang" "$stats" "$total"
    done
    ;;
  new)
    lang="${2:?usage: tools/i18n.sh new <language>}"
    [[ $lang =~ ^[a-z]{2,3}(_[A-Z]{2})?$ ]] || { echo "i18n.sh: $lang is not a language code like fr or pt_BR" >&2; exit 2; }
    [ -e "po/$lang.po" ] && { echo "i18n.sh: po/$lang.po exists" >&2; exit 2; }
    extract
    msginit --no-translator --no-wrap --locale="$lang" --input="$pot" --output-file="po/$lang.po"
    echo "$lang" >> po/LINGUAS
    ;;
  *) sed -n '2,12p' "$0" | sed 's/^# \{0,1\}//'; exit 2 ;;
esac
