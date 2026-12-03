#!/usr/bin/env python3
"""D10 区分 B のコメントと仕様印を見出しの対応表で置換する。"""

import argparse
import csv
from pathlib import Path
import sys
import unittest


HERE = Path(__file__).resolve()
ROOT = next(parent for parent in HERE.parents if (parent / "AGENTS.md").is_file())
sys.path.insert(0, str(ROOT / "scripts/check"))
from check_headings import design_headings, references, source_paths


def translation_table(path, headings):
    table = {}
    with path.open(encoding="utf-8", newline="") as stream:
        rows = csv.DictReader(stream, delimiter="\t")
        if rows.fieldnames != ["chapter", "level", "ja_heading", "en_heading"]:
            raise ValueError(f"{path.name}: invalid header")
        for row in rows:
            chapter, level, old, new = (row[field] for field in rows.fieldnames)
            key = (chapter, old)
            if key in table:
                raise ValueError(f"{path.name}: duplicate key {key!r}")
            if int(level) not in headings.get((chapter, new), set()):
                raise ValueError(f"{path.name}: heading not found at level {level}: {chapter} {new}")
            table[key] = new
    return table


def plan_file(path, content, table, headings):
    edits, unknown = [], []
    for ref in references(path, content):
        key = (ref.chapter, ref.name)
        if key in table:
            if table[key] != ref.name:
                edits.append((ref, table[key]))
        elif key not in headings:
            unknown.append(ref)
    return edits, unknown


def apply_edits(content, edits):
    for ref, new in sorted(edits, key=lambda edit: edit[0].start, reverse=True):
        content = content[:ref.start] + new + content[ref.end:]
    return content


def write_report(path, header, rows):
    with path.open("w", encoding="utf-8", newline="") as stream:
        report = csv.writer(stream, delimiter="\t", lineterminator="\n")
        report.writerow(header)
        report.writerows(rows)


def migrate(root, table_path, report_dir, apply, skip_lean):
    headings = design_headings(root)
    table = translation_table(table_path, headings)
    changes, unmatched, pending = [], [], []
    for path in source_paths(root):
        if skip_lean and path.suffix == ".lean":
            continue
        content = (root / path).read_bytes().decode("utf-8", errors="surrogateescape")
        edits, unknown = plan_file(path, content, table, headings)
        for ref, new in edits:
            changes.append((path.as_posix(), ref.line, ref.kind, ref.chapter, ref.name, new))
        for ref in unknown:
            unmatched.append((path.as_posix(), ref.line, ref.kind, ref.chapter, ref.name))
        if apply and edits:
            pending.append((path, apply_edits(content, edits)))
    report_dir.mkdir(parents=True, exist_ok=True)
    header = ["path", "line", "kind", "chapter", "before"]
    write_report(report_dir / "heading-replacements.tsv", [*header, "after"], changes)
    write_report(report_dir / "heading-unmatched.tsv", header, unmatched)
    for path, content in pending:
        (root / path).write_bytes(content.encode("utf-8", errors="surrogateescape"))
    print(f"{'Replaced' if apply else 'Planned'} {len(changes)} headings in "
          f"{len({row[0] for row in changes})} files, {len(unmatched)} unmatched")


class MigrationTest(unittest.TestCase):
    def test_exact_chapter_key_and_byte_preservation(self):
        old = (b"\xef\xbb\xbf// spec: 01-02 old\r\n"
               + "// 01-02「old」・「other」「unknown」、01-05「old」\r\n".encode()
               + b"// Keep \xff\r\n")
        table = {("01-02", "old"): "first", ("01-02", "other"): "another",
                 ("01-05", "old"): "second"}
        text = old.decode("utf-8", errors="surrogateescape")
        edits, unknown = plan_file(Path("sample.bnt"), text, table, {})
        new = apply_edits(text, edits).encode("utf-8", errors="surrogateescape")
        self.assertEqual(new, b"\xef\xbb\xbf// spec: 01-02 first\r\n"
                         + "// 01-02「first」・「another」「unknown」、01-05「second」\r\n".encode()
                         + b"// Keep \xff\r\n")
        self.assertEqual([(ref.line, ref.chapter, ref.name) for ref in unknown],
                         [(2, "01-02", "unknown")])
        english = {(chapter, name): {3} for (chapter, _), name in table.items()}
        edits, unknown = plan_file(Path("sample.bnt"), new.decode("utf-8", "surrogateescape"),
                                   table, english)
        self.assertEqual(edits, [])
        self.assertEqual([ref.name for ref in unknown], ["unknown"])


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--apply", action="store_true")
    parser.add_argument("--self-test", action="store_true")
    parser.add_argument("--skip-lean", action="store_true")
    parser.add_argument("--report-dir", type=Path)
    args = parser.parse_args()
    if args.self_test:
        suite = unittest.defaultTestLoader.loadTestsFromTestCase(MigrationTest)
        return int(not unittest.TextTestRunner().run(suite).wasSuccessful())
    if args.report_dir is None:
        parser.error("--report-dir is required for migration")
    migrate(ROOT, HERE.parents[1] / "headings.tsv", args.report_dir, args.apply, args.skip_lean)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
