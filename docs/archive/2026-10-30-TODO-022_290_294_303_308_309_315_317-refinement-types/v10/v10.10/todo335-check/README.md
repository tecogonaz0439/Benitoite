# TODO-335の文書追記と限定検査

文字列の長さの一方だけが分かる候補をASCIIで補い、前提と結論を確かめ直す既存動作を英日へ追記した。記述する予算の範囲は、確保するバイト数を共有のstepsへ確保前に計上する処理である。文書追記のコミットは `0facefc36d37d0cf572ebc033bdfa508a806757b`、製品の検査対象はC3 `b34f502269fa717c98150c05cc792f2a10e42012` である。

中央の既存C3 lib test実体で、次の3試験を `--exact --nocapture` により個別に実行した。各回は1成功・0失敗・2,248除外で、計3成功だった。

- `proof::realize::tests::one_string_length_is_completed_with_ascii`: 文字数だけ/バイト数だけが2の二方向で、同じASCII文字列 `aa` を得る。
- `proof::realize::tests::completed_string_failing_recheck_is_unproved`: 補った後にも前提が真か、結論が偽かを評価し直し、不成立なら未証明に戻す。
- `proof::realize::tests::completed_string_respects_steps`: 2^50バイト相当の確保に先立つ計上が100,000 stepsで尽き、確保へ進まない。

実体はdebug、`default, formal-exchange, gc-mark-sweep` 構成で、816,422,176 B/SHA-256 `57bbd1036000762fbd99c68397138447a346b90b9115d0d50d3d0b71359f1219` である。固定したCargo fingerprint、元作業木のC3 commit/treeと清浄状態、実体中のC3完全IDを確認し、実行前後の実体指紋も一致した。試験の元ソースは `b34f502269fa717c98150c05cc792f2a10e42012:crates/benitoite/src/proof/realize.rs` である。入力同一性を [source-identity.json](source-identity.json) に置いた。

保存C2の実change.logにも同じ3試験がある。`test_default_all` のlibとwit_transfer_cost例、`gc-mark-sweep,heap-verify` の同じ二実体、これに `gc-stress` を加えたlibの計5文脈で、3試験が各1回、計15出現すべて成功した。例は同じproofモジュールを読み込んでいる。これらはC2の過去実測として扱い、今回のC3の3試験と分けた。C2とC3のcrates木・依存固定・検査構成は同一であり、[C2の指紋と15出現](c2-observation.json)、[C2原票](../../v10.07/c2-regression/origin.json)、[C3の引用条件](../../v10.07/c3-regression/receipt.json)で辿れる。

文書検査の対象はC3に確定英日2ファイルだけを加えた専用の木である。`crates/formal/scripts/tools/fuzz/docs/design/docs/ja/design` の検査入力集合は、文書追記コミット0faceの集合と同一である。C3との差は検査前後とも英日2ファイルだけだった。通常の `scripts/check.sh --level work --base <C3> --only heading_refs` のdry-runと実行はいずれも終了0、実行は6,085参照中不一致0だった。英日それぞれ49見出しの文字列・水準・順は変更前後で同じであり、英日間の水準と順も一致した。

英語の確定本文は `0facefc36d37d0cf572ebc033bdfa508a806757b:docs/design/02-impl/02-05-typechecker.md`、blobは `e58841c9c18d71c9f5bdf510f8cce6b3d70cd0d9` である。日本語は `0facefc36d37d0cf572ebc033bdfa508a806757b:docs/ja/design/02-impl/02-05-typechecker.md`、blobは `504965387975b35f1205d82582b8e5fa85df132f` である。和文ヘッダがこの英語blobを指すことも確認した。本文指紋・見出し一覧、全コマンド・実時刻・出力は [results.json](results.json) と [command-outputs.json](command-outputs.json) に置いた。これはTODO-335の限定検査であり、D10全体の同期検査は別に扱う。

実行は24 GiB・swap 0のscope内で行い、子が読んだ実cgroup値も照合した。今回の測定範囲は既存実体による3試験と文書検査である。ビルド、回帰全体、正式比較、退避depsの復元・削除は対象に含まない。公開出力では絶対パスを役割名へ置換し、原サイズ/SHAと公開サイズ/SHAを別欄に残した。原受領票のサイズ/SHAもresults.jsonへ記録した。全公開ファイルの指紋は [manifest.json](manifest.json) に置く。
