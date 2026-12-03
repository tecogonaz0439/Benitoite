"""ELF のインタプリタと依存名を、固定の readelf・ldd 出力で確かめる。"""

from pathlib import Path
import unittest
from unittest.mock import patch

from check_distribution import verify_elf_paths


class ElfPaths(unittest.TestCase):
    def test_interpreter_and_resolved_libraries(self):
        headers = "  INTERP\n      [Requesting program interpreter: /lib64/ld-linux-x86-64.so.2]\n"
        libraries = (
            "  linux-vdso.so.1 (0x00007ffa)\n"
            "  libc.so.6 => /lib64/libc.so.6 (0x00007ffb)\n"
            "  /lib64/ld-linux-x86-64.so.2 (0x00007ffc)\n"
        )

        def resolve(path, *, strict):
            self.assertTrue(strict)
            return Path("/usr") / path.relative_to("/")

        with patch.object(Path, "resolve", resolve):
            verify_elf_paths(headers, libraries)
            with self.assertRaisesRegex(ValueError, "non-system ELF interpreter"):
                verify_elf_paths(headers.replace("/lib64/", "/opt/lean/lib64/"), libraries)
            with self.assertRaisesRegex(ValueError, "non-system ELF dependency"):
                verify_elf_paths(headers, libraries.replace("/lib64/libc", "/lib64-copy/libc"))
            with self.assertRaisesRegex(ValueError, "expected one ELF program interpreter"):
                verify_elf_paths(headers + headers, libraries)


if __name__ == "__main__":
    unittest.main()
