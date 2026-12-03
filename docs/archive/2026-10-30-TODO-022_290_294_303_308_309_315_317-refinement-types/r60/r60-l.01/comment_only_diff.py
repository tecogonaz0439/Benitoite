#!/usr/bin/env python3
"""基準からの差分がコメントだけであることを示す。

各変更ファイルの旧版と新版を字句で分け、文字ごとに「コメントの中か」を印す。
1. `git diff -U0` の追加・削除の行を分類する: 行の空白以外の全ての文字がコメントの中なら comment、
   そうでなければ code。code が一つでもあれば失敗。
2. 補強として、コメントを除いた残り（コード）が旧版と新版で一致することを確かめる。
Lean は `--` の行コメントと `/- -/`（入れ子あり。`/--`・`/-!` を含む）、Python は `#` のコメントと
三重引用符の文書文字列（文の位置にあるもの）をコメントとして扱う。文字列リテラルの中はコメントにしない。
使い方: comment_only_diff.py <リポジトリの根> <基準のコミット>（formal/ の下の変更だけを読む）
"""
import io
import re
import subprocess
import sys
import tokenize


def lean_mask(text):
    mask = [False] * len(text)
    i, n = 0, len(text)
    while i < n:
        c = text[i]
        if text.startswith("--", i):
            j = text.find("\n", i)
            j = n if j < 0 else j
            for k in range(i, j):
                mask[k] = True
            i = j
            continue
        if text.startswith("/-", i):
            depth, j = 1, i + 2
            while j < n and depth:
                if text.startswith("/-", j):
                    depth += 1
                    j += 2
                elif text.startswith("-/", j):
                    depth -= 1
                    j += 2
                else:
                    j += 1
            for k in range(i, j):
                mask[k] = True
            i = j
            continue
        if c == '"':
            j = i + 1
            while j < n and text[j] != '"':
                j += 2 if text[j] == "\\" else 1
            i = j + 1
            continue
        if c == "'" and i + 2 < n and text[i + 2] == "'":
            i += 3
            continue
        i += 1
    return mask


def py_mask(text):
    mask = [False] * len(text)
    starts = [0]
    for line in text.splitlines(keepends=True):
        starts.append(starts[-1] + len(line))

    def off(pos):
        return starts[pos[0] - 1] + pos[1]

    prev = None
    for tok in tokenize.generate_tokens(io.StringIO(text).readline):
        is_doc = tok.type == tokenize.STRING and (prev in (None, tokenize.NEWLINE, tokenize.NL, tokenize.INDENT, tokenize.DEDENT)) \
            and re.match(r"^[rRuU]?('''|\"\"\")", tok.string)
        if tok.type == tokenize.COMMENT or is_doc:
            for k in range(off(tok.start), off(tok.end)):
                mask[k] = True
        if tok.type not in (tokenize.COMMENT,):
            prev = tok.type
    return mask


def line_kinds(text, mask):
    kinds, pos = [], 0
    for line in text.split("\n"):
        ok = all(mask[pos + k] for k, ch in enumerate(line) if not ch.isspace())
        kinds.append("comment" if ok else "code")
        pos += len(line) + 1
    return kinds


def code_only(text, mask):
    # 空白を全て除いて比べる（空白の違いは 1. の行の分類で、コメントの中に限られることを確かめる）。
    return "".join(ch for ch, m in zip(text, mask) if not m and not ch.isspace())


def show(root, rev, path):
    return subprocess.run(["git", "-C", root, "show", f"{rev}:{path}"], capture_output=True, text=True, check=True).stdout


def main():
    root, base = sys.argv[1], sys.argv[2]
    files = subprocess.run(["git", "-C", root, "diff", "--name-only", base, "--", "formal"], capture_output=True, text=True, check=True).stdout.split()
    totals = {"added_comment": 0, "added_code": 0, "removed_comment": 0, "removed_code": 0}
    failures = 0
    for f in files:
        if f.endswith(".lean"):
            maskf = lean_mask
        elif f.endswith(".py"):
            maskf = py_mask
        else:
            print(f"NG {f}: neither Lean nor Python")
            failures += 1
            continue
        old = show(root, base, f)
        with open(f"{root}/{f}", encoding="utf-8") as h:
            new = h.read()
        om, nm = maskf(old), maskf(new)
        ok_kinds, nk_kinds = line_kinds(old, om), line_kinds(new, nm)
        diff = subprocess.run(["git", "-C", root, "diff", "-U0", base, "--", f], capture_output=True, text=True, check=True).stdout
        for m in re.finditer(r"^@@ -(\d+)(?:,(\d+))? \+(\d+)(?:,(\d+))? @@", diff, re.M):
            os_, oc = int(m.group(1)), int(m.group(2) or 1)
            ns, nc = int(m.group(3)), int(m.group(4) or 1)
            for ln in range(os_, os_ + oc):
                k = ok_kinds[ln - 1]
                totals["removed_" + k] += 1
                if k == "code":
                    print(f"NG {f}: removed line {ln} is not inside a comment")
                    failures += 1
            for ln in range(ns, ns + nc):
                k = nk_kinds[ln - 1]
                totals["added_" + k] += 1
                if k == "code":
                    print(f"NG {f}: added line {ln} is not inside a comment")
                    failures += 1
        if code_only(old, om) != code_only(new, nm):
            print(f"NG {f}: code outside comments differs")
            failures += 1
    print(f"files={len(files)} " + " ".join(f"{k}={v}" for k, v in totals.items()) + f" failures={failures}")
    sys.exit(1 if failures else 0)


if __name__ == "__main__":
    main()
