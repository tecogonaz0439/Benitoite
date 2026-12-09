"""Many test entries in one directory, checked by a single `test --check` invocation."""
from model import Case, common

# Each entry is the same small program, so the time per entry is dominated by the prelude and the
# per-entry setup rather than by the entry itself. The runner also passes main.bnt, so there are n+1 entries.
ENTRY = '''import Benitoite.Unofficial.IO.Console

function main() -> Unit uses Console.Write
  Console.writeLine("hello")
end function
'''


def cases(quick=False, repeats=1, fixtures=None):
    result = []
    for n in ((2, 10) if quick else (10, 100, 300, 1000)):
        extra = {f'entries/e{i}.bnt': ENTRY for i in range(1, n + 1)}
        result.append(Case(f'check-entries-{n}', '16.10', 'directory', n, common(ENTRY, extra),
                           command='test', arguments=('--check', '{input}/entries'),
                           params=dict(input_unit='test entries in one directory')))
    return result


def short_point(case):
    return case.n == 300
