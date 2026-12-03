#!/usr/bin/env python3
"""四ツールの公式資料を採取する。取得成功を勧告の評価済みとはしない。"""
import argparse
from pathlib import Path
import sys
import urllib.request
from urllib.parse import urlparse
from common import fp, fresh_out, gate, require, stamp, write

SOURCES = [
    ("rust-advisories", "https://github.com/rust-lang/rust/security/advisories"),
    ("cargo-advisories", "https://github.com/rust-lang/cargo/security/advisories"),
    ("rust-blog", "https://blog.rust-lang.org/"),
    ("rust-cygwin", "https://github.com/rust-lang/rust/security/advisories/GHSA-rv9c-3mvf-cw9h"),
    ("cargo-credentials", "https://github.com/rust-lang/cargo/security/advisories/GHSA-p688-r7jv-fm6f"),
    ("cargo-cache", "https://github.com/rust-lang/cargo/security/advisories/GHSA-jq42-7mfv-hm57"),
    ("lean-advisories", "https://github.com/leanprover/lean4/security/advisories"),
    ("lean-releases", "https://github.com/leanprover/lean4/releases"),
    ("lean-cve-72844", "https://raw.githubusercontent.com/CVEProject/cvelistV5/main/cves/2026/72xxx/CVE-2026-72844.json"),
    ("lean-cve-72711", "https://raw.githubusercontent.com/CVEProject/cvelistV5/main/cves/2026/72xxx/CVE-2026-72711.json"),
    ("lean-kernel-fix", "https://github.com/leanprover/lean4/commit/a39eab69e1eee9ad38f4efe507907b1026a77808"),
    ("lean-kernel-free-var", "https://github.com/leanprover/lean4/pull/14498"),
    ("lean-backport", "https://lean-lang.org/doc/reference/latest/releases/v4.35.0/"),
    ("lean-count-index", "https://github.com/leanprover/lean4/pull/16279"),
    ("elan-advisories", "https://github.com/leanprover/elan/security/advisories"),
    ("elan-releases", "https://github.com/leanprover/elan/releases"),
]
HOSTS = {"github.com", "raw.githubusercontent.com", "lean-lang.org", "blog.rust-lang.org"}


def main():
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("--repo", type=Path, required=True)
    p.add_argument("--candidate", required=True)
    p.add_argument("--tree", required=True)
    p.add_argument("--out", type=Path, required=True)
    p.add_argument("--timeout", type=int, default=30)
    args = p.parse_args()
    repo = args.repo.resolve()
    identity = gate(repo, args.candidate, args.tree)
    out = fresh_out(repo, args.out)
    rows = []
    for name, url in SOURCES:
        row = {"name": name, "url": url, "started": stamp(), "state": "unverified"}
        try:
            with urllib.request.urlopen(urllib.request.Request(url, headers={"User-Agent": "Benitoite-release-evidence/1"}), timeout=args.timeout) as response:
                require(urlparse(response.url).hostname in HOSTS, "公式資料外への転送")
                data = response.read(16 * 1024 * 1024 + 1)
                require(len(data) <= 16 * 1024 * 1024, "資料の大きさ上限")
                (out / (name + ".raw")).write_bytes(data)
                row.update(state="fetched-not-reviewed", finalUrl=response.url, httpStatus=response.status, contentType=response.headers.get("Content-Type"), path=name + ".raw", **fp(data))
        except Exception as exc:
            row["reason"] = str(exc)
        row["finished"] = stamp()
        rows.append(row)
    write(out / "sources.json", dict(schemaVersion=1, **identity, sources=rows, assessment="資料採取のみ。版範囲・修正版・利用経路・新規/既知/未確認の評価は未実施。", finished=stamp(), candidateAccepted=False))
    return 0


if __name__ == "__main__":
    sys.exit(main())
