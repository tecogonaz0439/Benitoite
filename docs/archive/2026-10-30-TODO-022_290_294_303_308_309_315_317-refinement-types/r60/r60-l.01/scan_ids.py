#!/usr/bin/env python3
"""formal/ のコメントに残る作業の ID・レビューの ID・改造の文書への参照を数える。

Lean は `--` の行コメントと `/- -/`（入れ子あり）のブロックコメントの中だけ、
Python は `#` のコメントと三重引用符の文書文字列の中だけを対象にする。
文字列リテラルの中は数えない。使い方: scan_ids.py <リポジトリの根> [--list] [--rev <コミット>]
"""
import re
import subprocess
import sys

ID_RE = re.compile(
    r"(?<![A-Za-z0-9_.])(?:RV-|J-|DET-)?[A-Z]{1,3}[0-9]{1,3}[a-z]?(?:-[A-Za-z0-9]+)*(?:\.[0-9]+[a-z0-9]*)+(?![A-Za-z0-9_])"  # L00.03・R40-L.15g・R50.09b
    r"|\bRV-[A-Za-z0-9][A-Za-z0-9.-]*"  # RV-L00・RV-R40.B・RV-R40-stage
    r"|\bJ-[A-Z][0-9]+[a-z]?-[0-9]+"  # J-R40-5
    r"|\bDET-[A-Z]?[0-9]+"  # DET-03・DET-R03
    r"|(?<![A-Za-z0-9_.`])(?:[LRKVDFCSQ]|PL)[0-9]{1,3}[a-z]?(?![A-Za-z0-9_.])(?!`)"  # 段・計画の行の名前（L20・R30・C19・S23）
    r"|0\.0\.[0-9]+ の R[0-9]+"
    r"|units\.md|detail\.md|plan\.md|signatures\.md|obligations\.md|checks\.md|results\.md|placement\.md"
    r"|reviews/|plan-l[0-9]+|\b[lr][0-9]{2}(?:\.[0-9]+[a-z0-9]*)?/"
    r"|レビューの ?[a-z][0-9]+"
    r"|問 ?[0-9]+|判断 ?[0-9]+"
    r"|(?:軽|中|重大|重)-?[0-9]+"
)

# 識別子として使っている名前（名前空間など）と、コードの記法。作業の ID ではない。
ALLOW = {"V19", "H04", "K1", "K2", "R0", "F1", "V1", "W1", "S1", "U1", "D1"}


def lean_comments(text):
    """Lean のソースから (行番号, コメントの文字列) を返す。"""
    out = []
    i, n, line = 0, len(text), 1
    depth = 0
    buf, buf_line = [], 1
    in_str = False
    while i < n:
        c = text[i]
        if depth == 0 and not in_str:
            if text.startswith("--", i):
                j = text.find("\n", i)
                j = n if j < 0 else j
                out.append((line, text[i:j]))
                i = j
                continue
            if text.startswith("/-", i):
                depth = 1
                buf, buf_line = ["/-"], line
                i += 2
                continue
            if c == '"':
                in_str = True
            elif c == "'" and i + 2 < n and text[i + 2] == "'":
                i += 3
                continue
            if c == "\n":
                line += 1
            i += 1
            continue
        if in_str:
            if c == "\\":
                if i + 1 < n and text[i + 1] == "\n":
                    line += 1
                i += 2
                continue
            if c == '"':
                in_str = False
            if c == "\n":
                line += 1
            i += 1
            continue
        # ブロックコメントの中
        if text.startswith("/-", i):
            depth += 1
            buf.append("/-")
            i += 2
            continue
        if text.startswith("-/", i):
            depth -= 1
            buf.append("-/")
            i += 2
            if depth == 0:
                for k, seg in enumerate("".join(buf).split("\n")):
                    out.append((buf_line + k, seg))
            continue
        if c == "\n":
            line += 1
        buf.append(c)
        i += 1
    return out


def py_comments(text):
    out = []
    in_doc = None
    for ln, s in enumerate(text.split("\n"), 1):
        if in_doc:
            out.append((ln, s))
            if in_doc in s:
                in_doc = None
            continue
        st = s.lstrip()
        for q in ('"""', "'''"):
            if st.startswith(q):
                out.append((ln, s))
                if st.count(q) == 1:
                    in_doc = q
                break
        else:
            k = s.find("#")
            # 文字列の中の # は粗く除く（引用符の数が偶数の位置だけを数える）
            while k >= 0:
                pre = s[:k]
                if pre.count('"') % 2 == 0 and pre.count("'") % 2 == 0:
                    out.append((ln, s[k:]))
                    break
                k = s.find("#", k + 1)
    return out


def main():
    root = sys.argv[1]
    listing = "--list" in sys.argv
    rev = sys.argv[sys.argv.index("--rev") + 1] if "--rev" in sys.argv else None
    if rev:
        files = subprocess.run(["git", "-C", root, "ls-tree", "-r", "--name-only", rev, "formal"], capture_output=True, text=True, check=True).stdout.split()
    else:
        files = subprocess.run(["git", "-C", root, "ls-files", "formal"], capture_output=True, text=True, check=True).stdout.split()
    lines, hit_files = 0, set()
    for f in files:
        if f.endswith(".lean"):
            ext = lean_comments
        elif f.endswith(".py"):
            ext = py_comments
        else:
            continue
        if rev:
            text = subprocess.run(["git", "-C", root, "show", f"{rev}:{f}"], capture_output=True, text=True, check=True).stdout
        else:
            with open(f"{root}/{f}", encoding="utf-8") as h:
                text = h.read()
        seen = set()
        for ln, seg in ext(text):
            ms = [m.group(0) for m in ID_RE.finditer(seg) if m.group(0) not in ALLOW]
            if ms and ln not in seen:
                seen.add(ln)
                lines += 1
                hit_files.add(f)
                if listing:
                    print(f"{f}:{ln}: {' | '.join(ms)}")
    print(f"lines={lines} files={len(hit_files)}")


if __name__ == "__main__":
    main()
