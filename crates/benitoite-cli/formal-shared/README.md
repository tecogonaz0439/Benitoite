# Inputs shared with BenitoiteFormal

These files are byte-for-byte copies of inputs maintained in `BenitoiteFormal`.
Rust includes them at compile time, including in tests without the
`formal-exchange` feature. They are outside `testdata/` because they are shared
inputs, not processor test data or evidence for the surface expectations.

Do not edit these copies by hand. Refresh them from `BenitoiteFormal`, using
`manifest.json` to pair paths relative to its root (`formal`) with paths
relative to the `Benitoite` root (`processor`). The default layout places
both repositories under the same parent directory.
If a heading reference in a copy breaks, fix it in `BenitoiteFormal` first and
then refresh the copy.

The three exchange documents under `Benitoite/Exchange/ranged-impl/` are the
inputs of a Lean example in `BenitoiteFormal`, written by the exchange export of
this repository. The test `export_ranged_implementations` compares its export
with these copies byte for byte, so a change in the export fails that test. Then
write the documents again in `BenitoiteFormal` from the export and refresh the
copies.
