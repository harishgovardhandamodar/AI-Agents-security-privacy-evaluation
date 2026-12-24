#!/usr/bin/env python3
"""Regenerate the collected-diagrams section of the Architecture pane.

Scans docs/**/*.md + README.md for ```mermaid fenced blocks and rewrites
the fragment between the DIAGRAMS:COLLECTED markers in
crates/dashboard/static/index.html as .mermaid-src blocks (rendered by
the dashboard's activateMermaid on tab show). Run after adding a
diagram to any doc:

    python3 scripts/extract_diagrams.py
"""

import html
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
INDEX = ROOT / "crates/dashboard/static/index.html"
START = "<!-- DIAGRAMS:COLLECTED:START -->"
END = "<!-- DIAGRAMS:COLLECTED:END -->"
BLOCK = re.compile(r"```mermaid\n(.*?)```", re.S)


def collect() -> list[tuple[str, int, str]]:
    files = sorted((ROOT / "docs").rglob("*.md")) + [ROOT / "README.md"]
    out: list[tuple[str, int, str]] = []
    for f in files:
        if not f.exists():
            continue
        text = f.read_text(encoding="utf-8")
        rel = str(f.relative_to(ROOT))
        for i, m in enumerate(BLOCK.finditer(text), start=1):
            out.append((rel, i, m.group(1).strip()))
    return out


def fragment(blocks: list[tuple[str, int, str]]) -> str:
    parts = []
    for rel, i, src in blocks:
        esc = html.escape(src, quote=True)
        parts.append(
            f"      <h4>Collected — <code>{html.escape(rel)}</code> #{i}</h4>\n"
            f'      <pre class="mermaid-src" data-mermaid="{esc}"><code>{html.escape(src)}</code></pre>'
        )
    return "\n".join(parts)


def main() -> None:
    text = INDEX.read_text(encoding="utf-8")
    if START not in text or END not in text:
        print("markers not found in index.html", file=sys.stderr)
        sys.exit(1)
    blocks = collect()
    frag = fragment(blocks)
    pre, rest = text.split(START, 1)
    _, post = rest.split(END, 1)
    INDEX.write_text(pre + START + "\n" + frag + "\n      " + END + post, encoding="utf-8")
    print(f"collected {len(blocks)} mermaid block(s) into Architecture pane")


if __name__ == "__main__":
    main()
