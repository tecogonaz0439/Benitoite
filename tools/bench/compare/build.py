"""Persistent, isolated git archives and release builds (stdlib only)."""
from __future__ import annotations
import hashlib
import io
import json
import os
from pathlib import Path
import platform
import re
import shutil
import subprocess
import sys
import tarfile
import time

ROOT = Path(__file__).resolve().parents[3]
CACHE = ROOT / 'target/bench/builds'


def sha(data):
    return hashlib.sha256(data).hexdigest()


def git(*args):
    return subprocess.check_output(['git', *args], cwd=ROOT)


def clean_env():
    env = os.environ.copy()
    for key in ('RUSTFLAGS', 'CARGO_ENCODED_RUSTFLAGS', 'CARGO_BUILD_RUSTFLAGS',
                'CARGO_BUILD_TARGET', 'CARGO_TARGET_DIR'):
        env.pop(key, None)
    env['BENITOITE_DEV_IO_MODE'] = 'direct'
    # The `.cargo/config.toml` that Cargo reads sets `build.warnings = "deny"`. A newer compiler
    # can warn about the sources of an archived revision (deprecations), which would stop its
    # build although the measured program is unchanged. The environment overrides the config
    # file. The current tree's warnings stay guarded by the regular lint checks.
    env['CARGO_BUILD_WARNINGS'] = 'warn'
    return env


def probe_libraries(release):
    """Return the benitoite rlib and the dependency directories that the probe links against.

    Cargo up to 1.99 keeps the dependencies in `release/deps`. From Cargo 1.100 each unit has its
    own `release/build/<crate>/<hash>/out`. The probe takes the rlib uplifted to `release/`, and
    every directory of either layout that holds a library as a dependency directory, so a target
    that has both layouts (an old `deps/` left before a toolchain upgrade) still links: rustc picks
    the dependencies by the hashes recorded in the rlib and ignores the other candidates.
    """
    dirs = [release/'deps'] if (release/'deps').is_dir() else []
    dirs += [out for out in sorted(release.glob('build/*/*/out'))
             if any(next(out.glob(pattern), None) for pattern in ('lib*.rlib', 'lib*.rmeta', 'lib*.dylib', 'lib*.so'))]
    return release/'libbenitoite.rlib', dirs


def evidence(states):
    commits = {}
    for spec in states:
        name, sep, revision = spec.partition('=')
        if not sep or not re.fullmatch(r'[a-zA-Z0-9_-]+', name) or not revision or name in commits:
            raise ValueError(f'expected unique NAME=REVISION: {spec}')
        commits[name] = git('rev-parse', '--verify', f'{revision}^{{commit}}').decode().strip()
    if not commits:
        raise ValueError('at least one --state NAME=REVISION is required')
    lock_bytes = {s: git('show', f'{c}:Cargo.lock') for s, c in commits.items()}
    normalized = {s: sha(dependency_records(data)) for s, data in lock_bytes.items()}
    if len(set(normalized.values())) != 1:
        raise RuntimeError('Cargo.lock dependency records differ across comparison states')
    return dict(commits=commits, cargo_locks={s: sha(data) for s, data in lock_bytes.items()},
                dependency_lock_sha256=normalized, lock_workspace_packages_ignored=True)


def dependency_records(data):
    """Return the lock header and the packages that come from a registry or git.

    The workspace's own packages have no `source` line. Their names, versions and dependency
    lists change when the workspace is split into crates or its version is raised, while the
    third-party packages that every state compiles stay the same, so only those are compared.
    """
    head, *packages = re.split(rb'\n(?=\[\[package\]\]\n)', data)
    kept = [package.rstrip(b'\n') for package in packages if b'\nsource = ' in package]
    return b'\n'.join([head.rstrip(b'\n'), *kept])


def environment():
    cpu = subprocess.run(['sysctl', '-n', 'machdep.cpu.brand_string'], capture_output=True, text=True) if platform.system() == 'Darwin' else None
    return dict(os=platform.platform(), cpu=cpu.stdout.strip() if cpu else platform.processor(),
                # In the repository root, so rustup reports the toolchain that the builds use.
                rust=subprocess.check_output(['rustc', '-Vv'], text=True, cwd=ROOT),
                cargo=subprocess.check_output(['cargo', '-V'], text=True, cwd=ROOT).strip(),
                python=platform.python_version(), io='BENITOITE_DEV_IO_MODE=direct',
                cargo_rust_environment={k: v for k, v in clean_env().items() if k.startswith(('CARGO_', 'RUST'))},
                inherited_cargo_config='Cargo also reads user configuration; inspect before the full run')


def build_key(commit, mode, compiler, cargo, lock_hash):
    return dict(commit=commit, mode=mode, rustc=compiler, cargo=cargo, cargo_lock_sha256=lock_hash)


def probe_api(archive):
    """Select public call adapters from this revision's archive, never the worktree."""
    path = archive/'crates/benitoite/src/syntax/parser/mod.rs'
    source = path.read_text() if path.exists() else ''
    signature = re.search(r'\bpub\s+fn\s+parse\s*\((.*?)\)\s*->', source, re.S)
    pending = bool(signature and re.search(r'\bpending\s*:', signature.group(1)))
    types_path = archive/'crates/benitoite/src/types/mod.rs'
    types_source = types_path.read_bytes() if types_path.exists() else b''
    ty = re.search(r'\bpub\s+enum\s+Ty\s*\{(.*?)\n\}', types_source.decode(), re.S)
    range_index = bool(ty and re.search(
        r'\bCon\s*\(\s*TyCon\s*,\s*Vec\s*<\s*Ty\s*>\s*,\s*'
        r'(?:builtin\s*::\s*)?RangeIndex\s*,?\s*\)', ty.group(1)))
    core_ir_path = archive/'crates/benitoite/src/ir/core_ir.rs'
    core_ir_source = core_ir_path.read_bytes() if core_ir_path.exists() else b''
    program = re.search(r'\bpub\s+struct\s+Program(?:\s*<[^>]*>)?\s*\{(.*?)\n\}',
                        core_ir_source.decode(), re.S)
    range_signatures = bool(program and re.search(r'\bpub\s+range_signatures\s*:', program.group(1)))
    issuer_effects = bool(program and re.search(r'\bpub\s+issuer_effects\s*:', program.group(1)))
    return dict(parser_pending=pending, parser_sha256=sha(source.encode()),
                range_index=range_index, types_sha256=sha(types_source),
                range_signatures=range_signatures, issuer_effects=issuer_effects,
                core_ir_sha256=sha(core_ir_source))


def split_into_crates(archive):
    """Whether this revision's workspace is split into several crates.

    Before the split, the package `benitoite` held the executable and the single library. After it,
    the package `benitoite-cli` holds the executable `benitoite`, and the library is divided among
    several crates.
    """
    return (archive/'crates/benitoite-cli/Cargo.toml').exists()


def executable_package(archive):
    """Cargo arguments that build the `benitoite` executable of this revision."""
    if split_into_crates(archive):
        return ['-p', 'benitoite-cli', '--bin', 'benitoite']
    return ['-p', 'benitoite']


def split_layout(archive):
    """Return why the timing probe cannot link this revision, or None when it can.

    The probe calls the stages of the single library crate `benitoite` (parser, checker, lowering,
    VM). A revision split into several crates has no such library, so its stage timings are not
    measured; the CLI comparison still runs.
    """
    if split_into_crates(archive):
        return 'the workspace is split into several crates and has no single library crate benitoite'
    return None


def build_all(commits, alloc=False, cache=CACHE, imports=()):
    from bridge_probe import prepare
    records = {}
    # In the repository root, like the builds below, so the key names the toolchain that builds.
    compiler = subprocess.check_output(['rustc', '-Vv'], text=True, cwd=ROOT)
    cargo = subprocess.check_output(['cargo', '-V'], text=True, cwd=ROOT)
    imported = [json.loads(p.read_text()) for p in imports]
    for state, commit in commits.items():
        mode = 'alloc-stats' if alloc else 'default'
        target = cache / f'{commit}-{mode}'
        archive = target / 'source'
        stamp = archive / '.compare-commit'
        target.mkdir(parents=True, exist_ok=True)
        if not stamp.exists():
            if archive.exists(): shutil.rmtree(archive)
            archive.mkdir(parents=True, exist_ok=True)
            with tarfile.open(fileobj=io.BytesIO(git('archive', commit))) as tf:
                tf.extractall(archive)
            stamp.write_text(commit)
        if stamp.read_text() != commit:
            raise RuntimeError(f'archive commit changed: {archive}')
        lock = git('show', f'{commit}:Cargo.lock')
        if (archive/'Cargo.lock').read_bytes() != lock:
            raise RuntimeError(f'archive lock changed: {archive}')
        key = build_key(commit, mode, compiler, cargo, sha(lock))
        path = target / 'build.json'
        cached = json.loads(path.read_text()) if path.exists() else {}
        binary = target / 'release/benitoite'
        reuse = cached.get('key') == key and binary.exists() and sha(binary.read_bytes()) == cached.get('sha256')
        # Use the caller's toolchain/config for every archived revision.
        # Running in the archive could select that revision's rust-toolchain.toml.
        command = ['cargo', 'build', '--release', '--locked', *executable_package(archive),
                   '--manifest-path', str(archive/'Cargo.toml'), '--target-dir', str(target)]
        if alloc:
            command += ['--features', 'alloc-stats']
        log = target/'build.log'
        started = time.perf_counter()
        adopted = None
        if not reuse:
            for candidate in imported:
                features = candidate.get('features')
                src = Path(candidate['binary'])
                # An import is explicit and must supply the toolchain and verifiable bytes.
                if (candidate['commit'] == commit and candidate.get('rustc') == compiler and
                    candidate.get('cargo') == cargo and candidate.get('cargo_lock_sha256') == sha(lock) and
                    features == (['alloc-stats'] if alloc else ['default']) and src.exists() and
                    sha(src.read_bytes()) == candidate['sha256']):
                    shutil.copytree(src.parent, target/'release', dirs_exist_ok=True)
                    adopted = candidate
                    break
            if adopted is None:
                with log.open('w') as stream:
                    subprocess.run(command, env=clean_env(), cwd=ROOT, stdout=stream, stderr=subprocess.STDOUT, check=True)
        record = dict(key=key, commit=commit, binary=str(binary), sha256=sha(binary.read_bytes()),
                      archive=str(archive), features=['alloc-stats'] if alloc else ['default'],
                      command=command, rustc=compiler, cargo=cargo, cargo_lock_sha256=sha(lock), log=str(log), reused=bool(reuse),
                      seconds=cached['seconds'] if reuse else adopted['seconds'] if adopted else time.perf_counter()-started,
                      build_invocation_seconds=time.perf_counter()-started)
        if adopted:
            record['imported_from'] = adopted
        # 時間と確保は異なる構成の probe を使う。
        source = Path(__file__).with_name('timing_probe.rs')
        probe = target/'timing-probe'
        split = split_layout(archive)
        if split:
            bridge_source, bridge_hashes, bridge_unavailable = None, {}, None
        else:
            bridge_source, bridge_hashes, bridge_unavailable = prepare(archive, target)
        api = probe_api(archive)
        # 分けた後の版には probe_api の読む路が無く、値はすべて偽になる。旧い API と取り違えないよう記録しない。
        record['probe_api'] = None if split else api
        # The builder is part of the key: a change in how the probe is compiled must not reuse a cached result.
        probe_key = sha(source.read_bytes()) + sha(json.dumps([key, bridge_hashes, api, sha(Path(__file__).read_bytes())],
                                                              sort_keys=True).encode())
        if reuse and cached.get('probe_key') == probe_key:
            if cached.get('probe') and probe.exists() and sha(probe.read_bytes()) == cached.get('probe_sha256'):
                record.update({k: cached[k] for k in ('probe', 'probe_sha256', 'probe_key', 'probe_command', 'bridge_sources')})
            elif cached.get('probe_unavailable'):
                record.update(probe_key=probe_key, probe_unavailable=cached['probe_unavailable'])
        if 'probe' not in record and 'probe_unavailable' not in record and split:
            # 分割の後の版には probe が繋ぐ単一のライブラリが無い。rustc も変換の単位も使わない。
            record.update(probe_key=probe_key, bridge_sources=bridge_hashes,
                          probe_unavailable=f'public API helper not built: {split}')
        if 'probe' not in record and 'probe_unavailable' not in record and bridge_unavailable:
            # 写した変換の単位が probe の crate から見えない部品を指すときは、rustc を呼んでも
            # 必ず失敗する。理由をそのまま残し、CLI の比較は続ける（README の段別時間の説明）。
            record.update(probe_key=probe_key, bridge_sources=bridge_hashes,
                          probe_unavailable=f'public API helper not built: {bridge_unavailable}')
        if 'probe' not in record and 'probe_unavailable' not in record:
            library, dependency_dirs = probe_libraries(target/'release')
            probe_command = ['rustc', '--edition=2024', '-O', str(source), '--extern', f'benitoite={library}']
            for directory in dependency_dirs:
                probe_command += ['-L', f'dependency={directory}']
            probe_command += ['-o', str(probe)]
            json_libs = sorted((lib for directory in dependency_dirs for lib in directory.glob('libserde_json-*.rlib')),
                               key=lambda p: p.stat().st_mtime, reverse=True)
            if json_libs:
                probe_command += ['--extern', f'serde_json={json_libs[0]}']
            if alloc:
                probe_command += ['--cfg', 'feature="alloc-stats"']
            if api['parser_pending']:
                probe_command += ['--cfg', 'benitoite_parser_pending']
            if api['range_index']:
                probe_command += ['--cfg', 'benitoite_range_index']
            if api['range_signatures']:
                probe_command += ['--cfg', 'benitoite_range_signatures']
            if api['issuer_effects']:
                probe_command += ['--cfg', 'benitoite_issuer_effects']
            env = clean_env()
            env['BENITOITE_COMPARE_BRIDGE'] = str(bridge_source.resolve())
            with log.open('a') as stream:
                # Run in the repository root, like Cargo above, so rustup picks the toolchain that built the rlib.
                p = subprocess.run(probe_command, env=env, cwd=ROOT, stdout=stream, stderr=subprocess.STDOUT)
            record.update(probe_key=probe_key, probe_command=probe_command, bridge_sources=bridge_hashes)
            if p.returncode:
                record['probe_unavailable'] = f'public API helper build failed ({p.returncode}); see {log}'
            else:
                record.update(probe=str(probe), probe_sha256=sha(probe.read_bytes()))
        path.write_text(json.dumps(record, indent=2)+'\n')
        records[state] = record
        if record.get('probe_unavailable'):
            # manifest の unavailable_probes だけでは見落とすので、実行中にも知らせる。
            print(f'probe unavailable {mode}/{state}: {record["probe_unavailable"]}', file=sys.stderr, flush=True)
        print(f'build {mode}/{state}: {commit[:12]} ({"cached" if reuse else "imported" if adopted else "built"})', flush=True)
    return records
