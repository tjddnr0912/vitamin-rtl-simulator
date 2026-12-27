#!/usr/bin/env python3
"""check_docs_hygiene.py -- enforce public-doc hygiene, link integrity, and ROADMAP schema."""

import glob
import os
import re
import sys

PATTERNS = [
    ("workspace_path_W", re.compile(r"(?<![A-Za-z0-9_])W/")),
    ("workspace_path_vitawork", re.compile(r"vita-work")),
    ("private_HANDOFF", re.compile(r"\bHANDOFF\b")),
    ("private_LOOPROMPT", re.compile(r"\bLOOPROMPT\b")),
    ("private_RULINGS", re.compile(r"\bRULINGS\b")),
    ("legacy_ER_sec", re.compile(r"\bER\s*§")),
    ("legacy_ENGINEERING_RULES", re.compile(r"\bENGINEERING_RULES\b")),
    ("legacy_REMAINING_WORK", re.compile(r"\bREMAINING_WORK\b")),
    ("harness_D_section", re.compile(r"\bD-section\b")),
    ("harness_CLAUDE_D", re.compile(r"CLAUDE\.md\s+D\d+")),
    ("harness_D12_D14_D15", re.compile(r"\b(?:D12|D14|D15)\b")),
    ("harness_D8", re.compile(r"\(D8:|D8 page")),
    ("hangul", re.compile(r"[\uac00-\ud7a3]")),
    ("placeholder_workspace_record", re.compile(r"\[workspace-record\]")),
    ("placeholder_translated", re.compile(r"\[translated")),
]

INLINE_CODE_RE = re.compile(r"`[^`\n]+`")
LINK_RE = re.compile(r"!?\[[^\]]*\]\(([^)\s]+(?:\s+\"[^\"]*\")?)\)")


def collect_files(root: str) -> list[str]:
    fixed = [
        "README.md",
        "CONTRIBUTING.md",
        "docs/README.md",
        "docs/PRODUCT.md",
        "docs/METHOD.md",
        "docs/ROADMAP.md",
        "docs/CLOUD.md",
        "docs/PROBE_CATALOG.md",
        "docs/IEEE_CHECKLIST.md",
        "crates/elaborate/ARCHITECTURE.md",
        "crates/hdl-parser/ARCHITECTURE.md",
        "crates/sim-engine/ARCHITECTURE.md",
    ]
    files: list[str] = []
    for rel in fixed:
        p = os.path.join(root, rel)
        files.append(p)
    for sub in ("docs/roadmap", "docs/backlog"):
        found = sorted(glob.glob(os.path.join(root, sub, "**", "*.md"), recursive=True))
        files.extend(found)
    return files


def check_roadmap_schema(root: str, failures: list[tuple[str, int, str, str]]) -> None:
    rel = "docs/ROADMAP.md"
    p = os.path.join(root, rel)
    try:
        lines = open(p, encoding="utf-8").read().splitlines()
    except OSError as exc:
        failures.append((rel, 0, "roadmap_missing", str(exc)))
        return

    sec = None
    score_ok = False
    chain_rows = 0
    table_done = False

    for line in lines:
        if line.startswith("### ") or line.startswith("## "):
            sec = line
            continue
        if sec == "### Scoreboard" and not score_ok:
            if re.search(r"originals running (\d+) / (\d+)", line):
                score_ok = True
        if sec == "### Current chain" and not table_done:
            if line.startswith("| ") and not line.startswith("| # "):
                cells = [c.strip() for c in line.strip().strip("|").split(" | ")]
                if len(cells) == 4 and cells[0].isdigit():
                    chain_rows += 1
            elif chain_rows > 0 and not line.startswith("|"):
                table_done = True

    if not score_ok:
        failures.append((rel, 0, "roadmap_scoreboard", "missing 'originals running N / M' under ### Scoreboard"))
    if chain_rows == 0:
        failures.append((rel, 0, "roadmap_current_chain", "missing 4-column table with digit # rows under ### Current chain"))


def main() -> int:
    root = os.path.abspath(sys.argv[1]) if len(sys.argv) > 1 else os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
    files = collect_files(root)
    failures: list[tuple[str, int, str, str]] = []

    for path in files:
        rel = os.path.relpath(path, root)
        if not os.path.isfile(path):
            failures.append((rel, 0, "missing_file", f"{rel} does not exist"))
            continue
        try:
            text = open(path, encoding="utf-8").read()
        except OSError as exc:
            failures.append((rel, 0, "read_error", str(exc)))
            continue

        in_fence = False
        file_dir = os.path.dirname(path)
        for lineno, line in enumerate(text.splitlines(), 1):
            for check_name, rx in PATTERNS:
                if check_name == "legacy_ENGINEERING_RULES" and rel == "docs/README.md":
                    if "ENGINEERING_RULES_ARCHIVE.md" in line and not re.search(r"\bENGINEERING_RULES\b", line):
                        continue
                m = rx.search(line)
                if m:
                    failures.append((rel, lineno, check_name, line.strip()[:160]))

            stripped = line.strip()
            if stripped.startswith("```"):
                in_fence = not in_fence
                continue
            if in_fence:
                continue

            no_code = INLINE_CODE_RE.sub("", line)
            for lm in LINK_RE.finditer(no_code):
                raw_target = lm.group(1).strip()
                if " " in raw_target:
                    raw_target = raw_target.split(" ", 1)[0]
                if not raw_target or raw_target.startswith(("http://", "https://", "#", "mailto:", "file://")):
                    continue
                path_part = raw_target.split("#", 1)[0]
                if not path_part:
                    continue
                resolved = os.path.normpath(os.path.join(file_dir, path_part))
                if not os.path.exists(resolved):
                    failures.append((rel, lineno, "broken_link", f"{raw_target} -> {os.path.relpath(resolved, root)}"))

    check_roadmap_schema(root, failures)

    for rel, lineno, chk, snippet in failures:
        print(f"HYGIENE_FAIL {rel}:{lineno} {chk}: {snippet}")

    bad = len(failures)
    if bad == 0:
        print("VERDICT PASS bad=0")
        return 0
    print(f"VERDICT FAIL bad={bad}")
    return 1


if __name__ == "__main__":
    sys.exit(main())
