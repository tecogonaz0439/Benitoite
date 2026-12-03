#!/usr/bin/env python3
"""実行前後の清浄な作業木と起動環境を、実際に観測して記録する。"""

import hashlib
import json
import os
from pathlib import Path
import platform
import shutil
import subprocess
import sys

ENVIRONMENT = ("PATH", "CARGO_HOME", "CARGO_TARGET_DIR", "CARGO_INCREMENTAL", "CARGO_BUILD_TARGET",
               "CARGO_PROFILE_DEV_DEBUG", "CARGO_PROFILE_RELEASE_DEBUG", "CARGO_PROFILE_TEST_OPT_LEVEL",
               "CARGO_ENCODED_RUSTFLAGS", "RUSTFLAGS", "RUSTC", "RUSTC_WRAPPER", "RUSTC_WORKSPACE_WRAPPER",
               "RUSTUP_HOME", "RUSTUP_TOOLCHAIN", "CC", "CXX", "AR", "LDFLAGS", "SOURCE_DATE_EPOCH",
               "BENITOITE_BUILD_COMMIT", "BENITOITE_BUILD_DIRTY")


def capture(expected, out):
    env = dict(os.environ, GIT_OPTIONAL_LOCKS="0")

    def git(*args):
        return subprocess.check_output(["git", *args], env=env, text=True).rstrip("\n")

    root = Path.cwd()
    head = git("rev-parse", "HEAD")
    if head != expected or Path(git("rev-parse", "--show-toplevel")).resolve() != root:
        raise ValueError("採取の作業木または HEAD が指定と違う")
    if git("status", "--porcelain", "--untracked-files=all"):
        raise ValueError("採取の作業木が清浄でない")
    python = Path(shutil.which("python3")).absolute()
    data = python.read_bytes()
    version = subprocess.check_output([str(python), "--version"], text=True).strip()
    value = dict(head=head, node=platform.node(), worktree=str(root),
                 python=dict(path=str(python), bytes=len(data), sha256=hashlib.sha256(data).hexdigest(),
                             version=version),
                 environment={key: env.get(key) for key in ENVIRONMENT})
    with out.open("x", encoding="utf-8") as stream:
        json.dump(value, stream, ensure_ascii=False, indent=2)
        stream.write("\n")


if __name__ == "__main__":
    try:
        _, head, path = sys.argv
        capture(head, Path(path))
    except (OSError, ValueError, TypeError, subprocess.CalledProcessError) as error:
        sys.exit(f"状態の採取を停止: {error}")
