#!/usr/bin/env python3
"""The translations of the shell widgets (the Omarchy plugin, the Plasma widget, the GNOME extension).

The texts are the English sentences in shell/anoerak.git-atlas/Model.js, the QML files of the plugin and of the Plasma widget, and the
GNOME extension; each is its own key. The catalogs are shell/po/<lang>.po. A sentence the app already translates is taken from
po/<lang>.po, so both say the same thing. The Omarchy plugin reads JSON catalogs made from them; Plasma and GNOME read .mo files made at
build time by shell/build.sh.

  shell_i18n.py extract            write shell/po/shell.pot from the sources
  shell_i18n.py update             bring each shell/po/<lang>.po up to the pot, seeded from po/<lang>.po
  shell_i18n.py missing LANG       the texts of LANG that have no translation yet, numbered
  shell_i18n.py apply LANG FILE    fill LANG from FILE: lines "N|text", or "N|one ¦ many ¦ ..." for a text with plural forms
  shell_i18n.py json               write the JSON catalogs of the Omarchy plugin
  shell_i18n.py check              everything above is current, complete, and every place of a sentence is kept
"""
import json
import re
import subprocess
import sys
import tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
SHELL = ROOT / "shell"
PO = SHELL / "po"
APP_PO = ROOT / "po"
JSON_DIR = SHELL / "anoerak.git-atlas" / "i18n"
SOURCES = [
    SHELL / "anoerak.git-atlas" / "Model.js",
    *sorted((SHELL / "anoerak.git-atlas").glob("*.qml")),
    *sorted((SHELL / "plasma" / "dev.gitatlas.widget" / "contents" / "ui").glob("*.qml")),
    SHELL / "gnome" / "git-atlas@gitatlas.dev" / "extension.js",
]
KEYWORDS = ["-k", "-ktr", "-kn_", "-ktrn:2,3", "-kModel.tr", "-kModel.n_", "-kModel.trn:2,3", "-k_", "-kngettext:1,2"]
# The code Omarchy gives a language when it is not the gettext one.
OMARCHY_CODE = {"pt_BR": "pt-BR", "zh_CN": "zh-CN", "nb": "no"}
PLACE = re.compile(r"\{(\w+)\}")
NOTE = "# This catalog is machine translated and needs a review by a native speaker.\n"


def languages():
    lines = (APP_PO / "LINGUAS").read_text().splitlines()
    return " ".join(line for line in lines if not line.startswith("#")).split()


def unquote(text):
    return re.sub(r"\\(.)", lambda m: {"n": "\n", "t": "\t"}.get(m.group(1), m.group(1)), text)


def quote(text):
    return '"' + text.replace("\\", "\\\\").replace('"', '\\"').replace("\n", "\\n").replace("\t", "\\t") + '"'


def parse(path):
    """The header and the messages of a catalog: (id, id_plural or None, [translations])."""
    messages = []
    header = ""
    if not path.exists():
        return header, messages
    for block in path.read_text(encoding="utf-8").split("\n\n"):
        fields = {}
        current = None
        for line in block.split("\n"):
            if line.startswith("#"):
                continue
            match = re.match(r"(msgid_plural|msgid|msgstr(?:\[\d+\])?) (\".*\")$", line)
            if match:
                current = match.group(1)
                fields[current] = unquote(match.group(2)[1:-1])
            elif line.startswith('"') and current:
                fields[current] += unquote(line[1:-1])
        if "msgid" not in fields:
            continue
        forms = [fields[key] for key in sorted(fields) if key.startswith("msgstr")]
        if fields["msgid"] == "":
            header = forms[0] if forms else ""
        else:
            messages.append((fields["msgid"], fields.get("msgid_plural"), forms))
    return header, messages


def plural_forms(lang):
    header, _ = parse(APP_PO / (lang + ".po"))
    match = re.search(r"Plural-Forms: (nplurals=(\d+);[^\n]*)", header)
    return match.group(1), int(match.group(2))


def catalog_header(lang, forms_line):
    """The header of a language's catalog. The fields a translator would fill are the ones of the app's catalog of the language."""
    app_header, _ = parse(APP_PO / (lang + ".po"))
    taken = {}
    for line in app_header.splitlines():
        name, _, value = line.partition(": ")
        if name in ("Report-Msgid-Bugs-To", "PO-Revision-Date", "Last-Translator", "Language-Team"):
            taken[name] = value
    taken.setdefault("Last-Translator", "Machine translation, needs a native review")
    taken.setdefault("Language-Team", lang)
    taken.setdefault("PO-Revision-Date", "2026-12-25 00:00+0000")
    return (["Project-Id-Version: git-atlas-shell"]
            + [name + ": " + taken[name] for name in ("Report-Msgid-Bugs-To", "PO-Revision-Date", "Last-Translator", "Language-Team") if name in taken]
            + ["Language: " + lang, "MIME-Version: 1.0", "Content-Type: text/plain; charset=UTF-8", "Content-Transfer-Encoding: 8bit",
               "Plural-Forms: " + forms_line])


def render(title, header_lines, entries):
    out = [title, NOTE, 'msgid ""\nmsgstr ""\n' + "".join(quote(line + "\n") + "\n" for line in header_lines)]
    for msgid, plural, forms in entries:
        lines = ["msgid " + quote(msgid)]
        if plural is None:
            lines.append("msgstr " + quote(forms[0] if forms else ""))
        else:
            lines.append("msgid_plural " + quote(plural))
            lines += ["msgstr[%d] %s" % (i, quote(form)) for i, form in enumerate(forms)]
        out.append("\n".join(lines) + "\n")
    return "\n".join(out)


def write_catalog(path, title, header_lines, entries):
    path.write_text(render(title, header_lines, entries), encoding="utf-8")


def pot_messages():
    with tempfile.TemporaryDirectory() as tmp:
        target = Path(tmp) / "out.pot"
        subprocess.run(["xgettext", "-L", "JavaScript", "--from-code=UTF-8", "--no-wrap", "--no-location", "--sort-by-file",
                        *KEYWORDS, "-o", str(target), *map(str, SOURCES)], check=True, cwd=ROOT, stderr=subprocess.DEVNULL)
        _, messages = parse(target)
    return [(msgid, plural, []) for msgid, plural, _ in messages]


def pot_text():
    header = ["Project-Id-Version: git-atlas-shell", "MIME-Version: 1.0", "Content-Type: text/plain; charset=UTF-8",
              "Content-Transfer-Encoding: 8bit"]
    return render("# The texts of the Git Atlas shell widgets.", header, pot_messages())


def extract():
    PO.mkdir(exist_ok=True)
    (PO / "shell.pot").write_text(pot_text(), encoding="utf-8")
    return len(pot_messages())


def seeded(msgid, plural, nplurals, own, app):
    """What a catalog already says for a text: its own translation, else the app's for the very same text."""
    for source in (own, app):
        found = source.get(msgid)
        if found and found[0] == plural and len(found[1]) == (1 if plural is None else nplurals) and all(found[1]):
            return found[1]
    return [""] * (1 if plural is None else nplurals)


def catalog(lang):
    _, own = parse(PO / (lang + ".po"))
    _, app = parse(APP_PO / (lang + ".po"))
    return {m[0]: (m[1], m[2]) for m in own}, {m[0]: (m[1], m[2]) for m in app}


def update():
    extract()
    messages = pot_messages()
    for lang in languages():
        forms_line, nplurals = plural_forms(lang)
        own, app = catalog(lang)
        header = catalog_header(lang, forms_line)
        entries = [(msgid, plural, seeded(msgid, plural, nplurals, own, app)) for msgid, plural, _ in messages]
        write_catalog(PO / (lang + ".po"), "# Git Atlas, the shell widgets in " + lang + ".", header, entries)


def missing(lang):
    _, entries = parse(PO / (lang + ".po"))
    return [(i + 1, msgid, plural) for i, (msgid, plural, forms) in enumerate(entries) if not all(forms)]


def numbered(lang):
    return {number: (msgid, plural) for number, msgid, plural in missing(lang)}


def apply(lang, source):
    forms_line, nplurals = plural_forms(lang)
    wanted = numbered(lang)
    given = {}
    for line in Path(source).read_text(encoding="utf-8").splitlines():
        if not line.strip():
            continue
        number, text = line.split("|", 1)
        given[int(number)] = [part.strip() for part in text.split("¦")]
    problems = []
    for number, (msgid, plural) in wanted.items():
        want = 1 if plural is None else nplurals
        if number not in given:
            problems.append("%d has no translation" % number)
        elif len(given[number]) != want:
            problems.append("%d needs %d forms, has %d" % (number, want, len(given[number])))
    problems += ["%d is not a text to translate" % number for number in given if number not in wanted]
    if problems:
        sys.exit(lang + ": " + "; ".join(problems[:8]))
    _, entries = parse(PO / (lang + ".po"))
    header = catalog_header(lang, forms_line)
    rows = [(msgid, plural, given[i + 1] if (i + 1) in given else forms) for i, (msgid, plural, forms) in enumerate(entries)]
    write_catalog(PO / (lang + ".po"), "# Git Atlas, the shell widgets in " + lang + ".", header, rows)


def categories(lang, nplurals):
    """The CLDR categories of the plural forms of a catalog, as the kit's Plural.js names them."""
    if nplurals == 1:
        return ["other"]
    if lang == "ru":
        return ["one", "few", "many"]
    return ["one", "other"]


def json_catalog(lang):
    _, nplurals = plural_forms(lang)
    _, entries = parse(PO / (lang + ".po"))
    out = {}
    for msgid, plural, forms in entries:
        if plural is None:
            out[msgid] = forms[0]
            continue
        entry = dict(zip(categories(lang, nplurals), forms))
        entry.setdefault("other", forms[-1])
        # The kit asks a translation for the form of a count of millions too in these languages: it reads like any other count.
        if lang in ("fr", "pt_BR", "es", "it"):
            entry.setdefault("many", entry["other"])
        out[msgid] = entry
    return out


def english_catalog():
    return {msgid: {"one": msgid, "other": plural} for msgid, plural, _ in pot_messages() if plural is not None}


def json_files():
    files = {"en.json": english_catalog()}
    for lang in languages():
        files[OMARCHY_CODE.get(lang, lang) + ".json"] = json_catalog(lang)
    return {name: json.dumps(data, ensure_ascii=False, indent=2, sort_keys=False) + "\n" for name, data in files.items()}


def write_json():
    JSON_DIR.mkdir(exist_ok=True)
    for name, text in json_files().items():
        (JSON_DIR / name).write_text(text, encoding="utf-8")


def check():
    problems = []
    messages = pot_messages()
    saved = PO / "shell.pot"
    if not saved.exists() or saved.read_text(encoding="utf-8") != pot_text():
        problems.append("shell/po/shell.pot is out of date; run tools/shell_i18n.py update")
    for msgid, plural, _ in messages:
        if plural is not None and not PLACE.search(msgid):
            problems.append("a text with plural forms needs {count}: " + msgid)
    ids = [(m[0], m[1]) for m in messages]
    for lang in languages():
        _, nplurals = plural_forms(lang)
        _, entries = parse(PO / (lang + ".po"))
        if [(e[0], e[1]) for e in entries] != ids:
            problems.append(lang + ": the catalog does not hold the texts of the pot; run tools/shell_i18n.py update")
            continue
        for msgid, plural, forms in entries:
            if len(forms) != (1 if plural is None else nplurals):
                problems.append("%s: %r has %d forms" % (lang, msgid, len(forms)))
            for form in forms:
                if not form:
                    problems.append("%s: not translated: %r" % (lang, msgid))
                elif set(PLACE.findall(form)) != set(PLACE.findall(msgid + (plural or ""))):
                    problems.append("%s: the places differ in %r: %r" % (lang, msgid, form))
                elif re.search(r"[\u2013\u2014]", form):
                    problems.append("%s: a dash in %r" % (lang, form))
    for name, text in json_files().items():
        target = JSON_DIR / name
        if not target.exists() or target.read_text(encoding="utf-8") != text:
            problems.append("shell/anoerak.git-atlas/i18n/%s is not made from the catalogs; run tools/shell_i18n.py json" % name)
    if problems:
        print("\n".join(problems[:40]))
        sys.exit(1)
    print("%d texts, %d languages: ok" % (len(messages), len(languages())))


def main(argv):
    command = argv[1] if len(argv) > 1 else ""
    if command == "extract":
        print("%d texts" % extract())
    elif command == "update":
        update()
    elif command == "missing" and len(argv) == 3:
        for number, msgid, plural in missing(argv[2]):
            print("%d|%s" % (number, msgid if plural is None else msgid + " ¦ " + plural))
    elif command == "apply" and len(argv) == 4:
        apply(argv[2], argv[3])
    elif command == "json":
        write_json()
    elif command == "check":
        check()
    else:
        sys.exit(__doc__)


if __name__ == "__main__":
    main(sys.argv)
