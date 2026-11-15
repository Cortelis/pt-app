"""Assemble Vietnamese Codex articles by reusing the English code blocks.

For each chapter we parse the EN article's paragraph list, keep every
`<pre><code>...</code></pre>` verbatim (code is never translated) and leave a
`@@n@@` placeholder for every prose / heading slot. A second pass replaces the
placeholders with the Vietnamese text supplied by the caller.

Usage:
    python tools/vi_articles.py dump src/rust/articles_vi_plan.py
    python tools/vi_articles.py build src/rust/articles_vi_plan.py
"""
import io
import re
import sys

ROOT = "src"


def parse_en_paragraphs(path, sel=None):
    """Return the raw paragraph literals of one English article.

    Locates the article by its `chapter_id` + `lang: "en"` header, then reads
    the `paragraphs: &[ ... ]` slice up to the next line that is exactly eight
    spaces followed by `],` — the struct-field indentation. Scanning that way
    avoids tripping over `},` sequences inside the embedded code samples.
    """
    src = io.open(path, encoding="utf-8").read()
    if sel is not None:
        anchor = 'chapter_id: "%s",\n        lang: "en",' % sel
        at = src.find(anchor)
        if at < 0:
            raise SystemExit("no EN article for %s in %s" % (sel, path))
    else:
        at = src.find('lang: "en",')
        if at < 0:
            raise SystemExit("no EN article in %s" % path)
    pstart = src.find("paragraphs: &[", at)
    if pstart < 0:
        raise SystemExit("no paragraphs slice in %s" % path)
    pend = src.find("\n        ],", pstart)
    if pend < 0:
        raise SystemExit("unterminated paragraphs slice in %s" % path)
    body = src[pstart + len("paragraphs: &["):pend]
    items = re.findall(r'r#"(.*?)"#,', body, re.S)
    if not items:
        items = re.findall(r'"((?:[^"\\]|\\.)*)",', body)
    return items


def classify(items):
    out = []
    for it in items:
        if it.lstrip().startswith("<pre><code>"):
            out.append(("CODE", it))
        elif it.lstrip().startswith("<h3>"):
            out.append(("H3", it))
        else:
            out.append(("P", it))
    return out


def dump(plan_path):
    ns = {}
    exec(io.open(plan_path, encoding="utf-8").read(), ns)
    chapters = ns["CHAPTERS"]
    for ch in chapters:
        items = classify(parse_en_paragraphs(ch["src"], ch.get("sel")))
        print("=" * 70)
        print("%s  (%d slots, %d code)" % (ch["id"], len(items), sum(1 for k, _ in items if k == "CODE")))
        n = 0
        for kind, text in items:
            if kind == "CODE":
                first = text.split("\n")[0][:90]
                print("  [code] %s" % first)
            else:
                n += 1
                print("  [%s %02d] %s" % (kind, n, re.sub(r"<[^>]+>", "", text)[:110]))


def build(plan_path):
    ns = {}
    exec(io.open(plan_path, encoding="utf-8").read(), ns)
    chapters = ns["CHAPTERS"]
    out = [ns["HEADER"]]
    for ch in chapters:
        items = classify(parse_en_paragraphs(ch["src"], ch.get("sel")))
        codes = [t for k, t in items if k == "CODE"]
        base = list(ch["texts"])
        extras = list(ns.get("EXTRA", {}).get(ch["id"], []))
        if extras:
            merged, ei = [], 0
            step = max(1, len(base) // (len(extras) + 1))
            for i, t in enumerate(base):
                if ei < len(extras) and i > 0 and i % step == 0:
                    merged.append(extras[ei]); ei += 1
                merged.append(t)
            merged.extend(extras[ei:])
            texts = merged
        else:
            texts = base
        seq = ch["seq"]
        if seq == "AUTO":
            n_target = 25
            usable = min(len(codes), 12)
            seq, ci0 = [], 0
            for i in range(n_target):
                if i % 2 == 1 and ci0 < usable:
                    seq.append("C"); ci0 += 1
                else:
                    seq.append("P")
        need = seq.count("P")
        if len(texts) > need:
            texts = texts[:need]
        body, ci, ti = [], 0, 0
        for kind in seq:
            if kind == "C":
                if ci >= len(codes):
                    raise SystemExit("%s: ran out of code blocks" % ch["id"])
                body.append(codes[ci]); ci += 1
            else:
                if ti >= len(texts):
                    raise SystemExit("%s: ran out of texts" % ch["id"])
                body.append(texts[ti]); ti += 1
        if ti != len(texts):
            raise SystemExit("%s: %d unused texts" % (ch["id"], len(texts) - ti))
        if not (25 <= len(body) <= 50):
            raise SystemExit("%s: %d paragraphs (need 25..=50)" % (ch["id"], len(body)))
        rendered = ",\n".join('            r#"%s"#' % b for b in body)
        out.append(
            'pub const %s: Article = Article {\n'
            '    chapter_id: "%s",\n'
            '    lang: "vi",\n'
            '    title: "%s",\n'
            '    paragraphs: &[\n%s,\n    ],\n};\n'
            % (ch["const"], ch["id"], ch["title"], rendered)
        )
    out.append("pub static VI_ARTICLES: &[Article] = &[\n%s\n];\n"
               % "".join("    %s,\n" % ch["const"] for ch in chapters))
    out.append(
        "/// The Vietnamese edition of one chapter, if it exists.\n"
        "pub fn find_vi(chapter_id: &str) -> Option<&'static Article> {\n"
        "    VI_ARTICLES.iter().find(|a| a.chapter_id == chapter_id)\n"
        "}\n"
    )
    io.open(ns["DEST"], "w", encoding="utf-8").write("\n".join(out))
    print("wrote %s (%d chapters)" % (ns["DEST"], len(chapters)))


if __name__ == "__main__":
    cmd, path = sys.argv[1], sys.argv[2]
    {"dump": dump, "build": build}[cmd](path)
