"""Add a temporary filter to the full export while preserving its ordinary input path."""
from pathlib import Path
import sys
path = Path(sys.argv[1])/'crates/benitoite/tests/desugar_export.rs'
original = path.read_text()
start = original.index('fn export_desugar_corpus() {')
end = original.index('\n}', start)
source = original[start:end]
source = source.replace('    let start = Instant::now();', '''    let selection = std::env::var("BENITOITE_REVIEW_SHARD").unwrap();
    let golden = selection == "golden";
    let seeds = if golden {
        0..0
    } else {
        let (start, end) = selection.split_once(':').unwrap();
        let start = start.parse().unwrap();
        let end = end.parse().unwrap();
        assert!(start < end && end <= 1000);
        start..end
    };
    let start = Instant::now();''')
source = source.replace('    for path in discover(', '    for path in discover(').replace('    ) {\n        let relative', '    ).into_iter().filter(|_| golden) {\n        let relative')
source = source.replace('    for seed in 0..1000 {','    for seed in seeds {')
assert 'filter(|_| golden)' in source and 'for seed in seeds' in source
path.write_text(original[:start]+source+original[end:])
