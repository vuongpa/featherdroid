import html
import os
import posixpath
import re
import shutil
import sys
import tomllib
from pathlib import Path

import markdown
from markdown.extensions.toc import slugify_unicode

ROOT = Path(__file__).resolve().parent.parent
DIST = ROOT / "site" / "dist"
REPOSITORY = "https://github.com/vuongpa/featherdroid"
GUIDES = ["install", "getting-started", "commands", "macos", "troubleshooting"]

LANGUAGES = {
    "en": {
        "prefix": "",
        "guides": "docs",
        "switch": "Tiếng Việt",
        "other": "vi",
        "home": "Home",
        "download": "Download",
        "documentation": "Documentation",
        "source": "Source",
        "description": "Lightweight Android for low-end Linux machines and for automated tests on macOS.",
        "license": "Apache-2.0 license",
        "logo": "Logo from Noto Emoji",
    },
    "vi": {
        "prefix": "vi/",
        "guides": "docs/vi",
        "switch": "English",
        "other": "en",
        "home": "Trang chủ",
        "download": "Tải về",
        "documentation": "Tài liệu",
        "source": "Mã nguồn",
        "description": "Android gọn nhẹ cho máy Linux yếu và để kiểm thử tự động trên macOS.",
        "license": "Giấy phép Apache-2.0",
        "logo": "Logo ghép từ Noto Emoji",
    },
}


def page_table():
    pages = {}
    for language, text in LANGUAGES.items():
        prefix = text["prefix"]
        for name in ["index", "download"]:
            pages[f"site/pages/{language}/{name}.md"] = (language, f"{prefix}{name}.html")
        for name in GUIDES:
            pages[f"{text['guides']}/{name}.md"] = (language, f"{prefix}docs/{name}.html")
    return pages


def relative(target, output):
    return posixpath.relpath(target, posixpath.dirname(output) or ".")


def render(source, version):
    text = (ROOT / source).read_text(encoding="utf-8").replace("{{version}}", version)
    converter = markdown.Markdown(
        extensions=["tables", "fenced_code", "toc"],
        extension_configs={"toc": {"slugify": slugify_unicode}},
        output_format="html",
    )
    body = converter.convert(text)
    body = body.replace("<table>", '<div class="scroll"><table>').replace("</table>", "</table></div>")
    body = re.sub(r"<code>[^<]*</code>", lambda code: re.sub(r"(?<=[^<][/:])", "<wbr>", code.group(0)), body)
    body = re.sub(
        r"<code>[^<]*</code>",
        lambda code: re.sub(r"--[\w-]+", r'<span class="flag">\g<0></span>', code.group(0)),
        body,
    )
    heading = re.search(r"<h1[^>]*>(.*?)</h1>", body, re.S)
    if not heading:
        sys.exit(f"{source}: no top-level heading")
    return body, re.sub(r"<[^>]+>", "", heading.group(1))


def rewrite_links(body, source, output, pages, anchors):
    def replace(match):
        attribute, address = match.group(1), html.unescape(match.group(2))
        if re.match(r"[a-z]+:", address):
            return match.group(0)
        path, _, fragment = address.partition("#")
        target = posixpath.normpath(posixpath.join(posixpath.dirname(source), path)) if path else source
        if target in pages:
            if fragment and fragment not in anchors[target]:
                sys.exit(f"{source}: missing anchor {address}")
            link = relative(pages[target][1], output) if path else ""
            link += f"#{fragment}" if fragment else ""
        elif target == "assets/logo.svg":
            link = relative("logo.svg", output)
        elif (ROOT / target).is_file():
            link = f"{REPOSITORY}/blob/main/{target}"
        else:
            sys.exit(f"{source}: broken link {address}")
        return f'{attribute}="{html.escape(link)}"'

    return re.sub(r'\b(href|src)="([^"]*)"', replace, body)


def anchor(address, label, current=False, language=None):
    attributes = ' aria-current="page"' if current else ""
    attributes += f' lang="{language}" hreflang="{language}"' if language else ""
    return f'<a href="{address}"{attributes}>{label}</a>'


def layout(source, output, language, title, body, pages, titles, version):
    text = LANGUAGES[language]
    prefix = text["prefix"]
    root = relative(".", output)
    root = "" if root == "." else f"{root}/"
    name = posixpath.basename(output).removesuffix(".html")
    is_guide = source.startswith("docs/")

    other = text["other"]
    counterpart = posixpath.basename(output)
    counterpart = f"{LANGUAGES[other]['prefix']}{'docs/' if is_guide else ''}{counterpart}"

    menu = [
        (f"{prefix}index.html", text["home"], not is_guide and name == "index"),
        (f"{prefix}download.html", text["download"], not is_guide and name == "download"),
        (f"{prefix}docs/getting-started.html", text["documentation"], is_guide),
    ]
    links = "".join(anchor(relative(path, output), label, current) for path, label, current in menu)
    links += anchor(REPOSITORY, text["source"])

    content = f"<main>\n{body}\n</main>"
    if is_guide:
        items = "".join(
            "<li>"
            + anchor(
                relative(f"{prefix}docs/{guide}.html", output),
                titles[f"{text['guides']}/{guide}.md"],
                guide == name,
            )
            + "</li>"
            for guide in GUIDES
        )
        content = f'<div class="guide">\n<aside><ul>{items}</ul></aside>\n{content}\n</div>'

    page_title = "featherdroid" if title == "featherdroid" else f"{title} - featherdroid"
    return f"""<!doctype html>
<html lang="{language}">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>{page_title}</title>
<meta name="description" content="{text['description']}">
<link rel="icon" href="{root}logo.svg" type="image/svg+xml">
<link rel="stylesheet" href="{root}style.css">
</head>
<body>
<div class="window">
<header>
<a class="brand" href="{relative(prefix + 'index.html', output)}"><img src="{root}logo.svg" width="30" height="30" alt="">featherdroid <small>{version}</small></a>
{anchor(relative(counterpart, output), text['switch'], language=other)}
</header>
<nav>{links}</nav>
{content}
<footer>
<a href="{REPOSITORY}/blob/main/LICENSE">{text['license']}</a>
<a href="{REPOSITORY}/blob/main/assets/noto-emoji/NOTICE">{text['logo']}</a>
</footer>
</div>
</body>
</html>
"""


def main():
    version = tomllib.loads((ROOT / "Cargo.toml").read_text(encoding="utf-8"))["package"]["version"]
    pages = page_table()
    rendered = {source: render(source, version) for source in pages}
    titles = {source: title for source, (_, title) in rendered.items()}
    anchors = {source: set(re.findall(r'\bid="([^"]+)"', body)) for source, (body, _) in rendered.items()}

    shutil.rmtree(DIST, ignore_errors=True)
    for source, (language, output) in pages.items():
        body, title = rendered[source]
        body = rewrite_links(body, source, output, pages, anchors)
        destination = DIST / output
        destination.parent.mkdir(parents=True, exist_ok=True)
        destination.write_text(
            layout(source, output, language, title, body, pages, titles, version),
            encoding="utf-8",
        )
    shutil.copy(ROOT / "site" / "style.css", DIST / "style.css")
    shutil.copy(ROOT / "assets" / "logo.svg", DIST / "logo.svg")
    (DIST / ".nojekyll").touch()
    print(f"{len(pages)} pages in {os.path.relpath(DIST)}")


if __name__ == "__main__":
    main()
