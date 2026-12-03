# R50-L.06am の結果

基準 B_WORK は `15eb56200c65dcf80c7873eaa5b9e42cebfb59c0`、ブランチは `m014/r50-l.06am` である。版17・18の corpus と表8・9の読者を撤去し、六入口が corpus 19・table 10・網羅性8だけを読むようにした。table 10 の record の印の検証漏れ（R50-L.06al の申し送り）も直した。ビルドと試験はすべて別機で走らせた。Lean の検査と Lean の道具を呼ぶ試験は推論サーバで走らせた。Rust のファイルは変えていない。

## 変えたファイル

| ファイル | 変更 |
|---|---|
| `formal/Benitoite/Exchange/Refined.lean` | 版の定数を `corpusVersion = 19`・`tableVersion = 10`・`coverageVersion = 8` とし、`sidecarVersion`（9）を除いた。`readVersion` の例を、旧版 corpus 16〜18・表8・9・網羅性7の拒否と現行版の受理、拒否の診断の文言に改めた |
| `formal/Benitoite/Exchange/Version.lean` | `V19` の版の定数を `Refined` の定数に揃えた。`exchangeJson` は網羅性の二文書だけを読み、corpus・builtins・stdlib を `unknown exchange kind` で断る。Result の名前の写しも返さない。本文の検査を `validateBody` に分けた。旧版の `readCorpus`（corpus 18 の文書の読者）を撤去し、版を持たない材料の読者 `readCorpusMaterial` を置いた |
| `formal/Benitoite/Exchange/Builtins.lean` | 旧版の `readLegacyBuiltins` と、版と標準表の欄の有無で旧読者へ分岐する `readBuiltins` を撤去した。`readBuiltins` は table 10 の `V19.materializeBuiltins` だけを呼ぶ。行の検査を `BuiltinInput.validateMaterial`、data の形の検査を `DataEntry.validateShape` に分け、材料の読者 `readBuiltinMaterial` を置いた。table 10 の入力の data の宣言にも `validateShape` を適用した |
| `formal/Benitoite/Exchange/Syntax.lean`、`formal/Benitoite/Exchange/CheckInput.lean` | 旧版の文書の型 `Exchange.Corpus`（版・演算子の列・入力）と `CheckInput.StdlibCorpus`（版・入力）を除いた。どちらも撤去後に使う所がない |
| `formal/DesugarDiff/Main.lean` | 二引数（corpus と報告）の旧 arity の腕と、変換なしで比べる `compareInput` を撤去した |
| `formal/BuiltinCheck/Main.lean` | 三引数の旧 arity の腕、`runLegacy`、`legacy` の印による旧表専用の検査（kind/opEff、旧要約の名前の照合）を撤去した。`validate` は table 10 の経路の検査だけを行う |
| `formal/SurfaceCheck/Main.lean`、`formal/SurfaceCheck/Batch.lean` | 版と標準表の欄の有無で旧読者へ分岐する経路（`runLegacy`、旧 `prepare` の呼び出し、`selectInput`）を撤去した。常に三文書を `StandardDocument.readInputs` で読む |
| `formal/CoverageProgramDiff/Main.lean` | 旧表と組にするための Result の名前の写しの分岐を撤去した。表は `readBuiltins`（table 10 のみ）で読む |
| `formal/Benitoite/Exchange/StandardBodyBundles/Check.lean` | `readMaterial` は、版18・9を名乗る文書を組み立てて旧読者に通す代わりに、`readCorpusMaterial` と `readBuiltinMaterial` を使う。検査の中身（欄・範囲・整数・view・行の検査、Result の名前の写し）は変えていない |
| `formal/Benitoite/Exchange/{BuilderExamples,RangeExamples,ObserveExamples,FormatExamples,UserRefinedEntryExamples}.lean` | 旧読者を通していた例を、`V19.readCorpus`・`V19.readHeader`・`V19.readStdlib`・`validateBody`・材料の読者へ移した。旧版の拒否の例は新版の読者で残し、旧版の形（演算子の列を持ち標準表の識別子を持たない corpus 18、標準表の識別子を持たない表9）の拒否も加えた。`FormatExamples` に `validateShape` の正負の例を加えた |
| `formal/Benitoite/Interval/Exchange.lean` | 区間の交換が埋め込む表層の版を `Refined.corpusVersion` から切り離し、独自の定数 `embeddedSurfaceVersion = 18` とした。受理する値は基準と同じである |
| `formal/tests/test_try_exchange.py` | `test_old_document_shape_is_refused_by_version` を加えた |
| `formal/tests/test_extensible_exchange.py` | `test_record_flags_in_both_documents_must_agree_with_constructor_fields` を加えた |
| 本記録 | 新規 |

## 撤去した入口と試験

| 対象 | 撤去前 | 撤去後 |
|---|---|---|
| `desugarDiff` | `corpus report` の二引数で corpus 18 を旧読者で読む腕 | 三文書と報告の四引数だけ |
| `builtinCheck` | `corpus builtins report` の三引数で表9を旧読者で読む腕、`legacy` の印の検査 | 三文書と報告の四引数だけ |
| `surfaceCheck`・`surfaceCheckAll` | 版が19でなく標準表の欄もない文書を旧読者で読む経路 | 常に `readInputs` で読み、旧版は版の誤りで断る |
| `coverageProgramDiff` | 表の版が10でないとき旧読者の表と Result の名前の写しを使う分岐 | table 10 だけを読む |
| `coverageDiff` | 旧版の分岐はなかった | 変更なし（網羅性8） |
| Lean の読者 | `Refined.sidecarVersion`、`exchangeJson` の corpus・builtins・stdlib、`Exchange.readCorpus`、`readLegacyBuiltins`、`Exchange.Corpus`、`CheckInput.StdlibCorpus` | 撤去 |
| Lean の例 | `exchangeJson "corpus"` で版18を受理する例、`sidecarVersion == 9` の例 | 新版の読者の受理と旧版の拒否の例に置き換えた |

試験の削除はない。旧版の受理を確かめていた例は、同じ境界を新版の読者で確かめる例に置き換えた。

## 完了条件

| 条件 | 結果 |
|---|---|
| 19/10のみ受理 | 満たした。六入口の corpus・builtins・stdlib の読取は `V19.readHeader` の版の検査だけを通る。網羅性の二文書は版8だけを受ける。`exchangeJson` は corpus・builtins・stdlib を受けない（`RangeExamples` の例） |
| 旧17/8・18/9を版検査で拒否 | 満たした。標準表の識別子を持つ文書の版だけを変えた場合（既存の `test_current_input_and_old_version_refusal`、28対照）と、旧版の形の文書（新しい `test_old_document_shape_is_refused_by_version`、網羅性の文書を除く26対照）のどちらも、六入口が `unsupported <kind> exchange version: <n>; regenerate with version <19 または 10>` で終了2にした。Lean の例でも同じ文言を照合した |
| 旧読取の起動参照が0 | 満たした。下記の `git grep` で、旧読者・旧 arity・旧版の定数の参照が `formal`・`scripts`・`crates/benitoite/tests`・`tools` に残らないことを確かめた |
| 旧 fixture の起動参照が0 | 満たした。版17・18の corpus と表8・9を六入口へ渡す呼び出しはない。残る版17の `formal/tests/try-exchange/corpus.json` は Rust の lib の規則試験だけが読む（R50-L.06al の記録） |
| record の印の検証漏れの処置 | 満たした。corpus と table 10 の `Rec` の印をともに偽にし構成子の欄を残した入力を、`desugarDiff`・`builtinCheck`・`surfaceCheck`・`surfaceCheckAll`・`coverageProgramDiff` が `data isRecord/fields mismatch` で終了2にした |

`git grep` は次のとおりで、該当は `Version.lean` の `V19.corpusVersion` の定義と、読まれない manifest の `sidecarVersion` の欄だけであった。

```sh
git grep -n -E "readLegacy|runLegacy|readLegacyBuiltins|sidecarVersion|StdlibCorpus|validateWith|exchangeJson \"(corpus|builtins|stdlib)\"|Refined\.corpusVersion|Exchange\.readCorpus|regenerate with version (18|9)\b|version := 18|version := 9\b" -- formal scripts crates/benitoite/tests tools ':!*.md'
```

## 検査

`<bin>` は別機の写しの `formal/.lake/build/bin`、`<tmp>` は一時ファイルの置き場である。

| コマンド | 結果 |
|---|---|
| `lake build`（別機の写しの `formal/` で） | 終了0、`Build completed successfully (2613 jobs).`。`declaration uses 'sorry'` は0件。変えたファイルの警告は0件（警告は基準から続く `CoverageRefinement` と `SurfaceCheckedMainExamples` の再生だけ）。メモリの上限は `lakefile.toml` の `-M 12288` |
| `lake env lean -M 12288 <tmp>/axioms*.lean`（別機。5ファイル） | いずれも終了0。下記のとおり |
| `python3 -B formal/tests/test_<群>_exchange.py`（別機の写しの根で） | named 13、try 9、batch2 8、batch3 6、batch4 15、batch5 8、extensible 22、width 4、range 9 の計94件がすべて `OK`。try と extensible は今回加えた各1件を含む |
| `python3 -B formal/tests/test_interval_exchange.py`（同上） | 失敗。`invalidInput: unsupported Surface version` で止まる。試験の入力は `surfaceVersion=17`、Lean の読者は基準でも18（`Refined.corpusVersion`）を要求していたので、基準から続く失敗である。本単位は受理する値を変えていない |
| `git diff --check` | 終了0 |
| `git diff 15eb56200c65dcf80c7873eaa5b9e42cebfb59c0 -- crates/benitoite/src \| grep -E '^\+.*(\.unwrap\(\)\|\.expect\(\|\bas (usize\|u64\|u32\|i64\|i32\|u8\|u16\|i128)\b)'` | `grep` 終了1、該当0行。Rust のファイルは変えていない |

`#print axioms` の出力（端末の表示の行を除く）は次のとおりである。許可した三公理のほかはない。

```text
'Benitoite.Exchange.Refined.readVersion' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.V19.readHeader' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.V19.readCorpus' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.V19.readStdlib' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.validateBody' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.exchangeJson' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.readCorpusMaterial' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.readBuiltinMaterial' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.BuiltinInput.validateMaterial' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.DataEntry.validateShape' depends on axioms: [propext]
'Benitoite.Exchange.readBuiltins' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.V19.StandardDocument.readInputs' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Interval.Exchange.decodeCorpus' depends on axioms: [propext, Classical.choice, Quot.sound]
'Benitoite.Exchange.StandardBodyBundles.readMaterial' depends on axioms: [propext, Classical.choice, Quot.sound]
'SurfaceCheck.Batch.run' depends on axioms: [propext, Classical.choice, Quot.sound]
'run' depends on axioms: [propext, Classical.choice, Quot.sound]            -- BuiltinCheck.Main
'run' depends on axioms: [propext, Classical.choice, Quot.sound]            -- DesugarDiff.Main
'CoverageProgramDiff.run' depends on axioms: [propext, Classical.choice, Quot.sound]
'run' depends on axioms: [propext, Classical.choice, Quot.sound]            -- SurfaceCheck.Main
'timedCheck' depends on axioms: [propext, Classical.choice, Quot.sound]     -- SurfaceCheck.Main
```

既定のビルドの `FormatExamples` も `CheckInput.prepare`・`readBuiltinMaterial`・`readBuiltins` に三公理、`DataEntry.validateShape` に `propext` だけを出力した。

## test-audit の作成時の関門

| 問い | 旧版の形の拒否（`test_old_document_shape_is_refused_by_version`） | 両文書の record の印（`test_record_flags_in_both_documents_must_agree_with_constructor_fields`） |
|---|---|---|
| 守る契約 | 六入口は corpus 19・table 10 だけを読む。標準表の識別子を持たない旧版の形の文書も、旧読者へ分岐せずに版の誤りで断る | table 10 の入力の data の record の印は構成子の欄と一致する。corpus と表の印が一致していても、欄と食い違えば断る |
| 捕まえる退行 | 版と標準表の欄の有無で旧読者へ分岐する経路の復活、旧版の形を別の欄の誤りで断る、版の診断の文言・終了状態の変化 | 表の読者が印だけを信用する、corpus と表の印の一致だけで受理する、入口の一部だけが検査する |
| 既存試験で届かない理由 | 既存の `test_current_input_and_old_version_refusal` は標準表の識別子を持つ文書の版だけを変えるので、撤去前の分岐でも新版の経路を通っていた | 既存の `test_record_flag_must_agree_with_constructor_fields` は単独の網羅性文書の検査である。表と corpus の片方だけを変えると、二文書の照合が先に断る |
| 差し込み口 | 不要。既存の六入口に固定入力を一欄ずつ変えて渡す | 不要。既存の五入口に同じ変異を渡す |

Lean の例の置き換えは、同じ境界を新版の読者で確かめるもので、新しい差し込み口はない。`FormatExamples` の `validateShape` の例は、印の偽・欄の欠落・構成子が二つの三通りの拒否と、表の行に加えた場合の `readBuiltinMaterial` の拒否を確かめる。

## 編集の範囲の追加

| ファイル | 理由 |
|---|---|
| `formal/Benitoite/Exchange/Syntax.lean` | 旧版の文書の型 `Exchange.Corpus` が撤去後に使われないため除いた |
| `formal/Benitoite/Exchange/StandardBodyBundles/Check.lean` | 旧読者に版18・9の文書を組み立てて渡していたため、材料の読者へ移した。判定の中身は変えていない |
| `formal/Benitoite/Exchange/{BuilderExamples,RangeExamples,ObserveExamples,FormatExamples,UserRefinedEntryExamples}.lean` | 旧読者を呼ぶ例を新版の読者へ移した |
| `formal/Benitoite/Interval/Exchange.lean` | `Refined.corpusVersion` を19にすると区間の交換の受理が変わるため、区間の独自の定数へ切り離した（再設計の「区間独自の版は別契約」） |
| `formal/tests/test_try_exchange.py`、`formal/tests/test_extensible_exchange.py` | 取りまとめが求めた負例の試験を、六入口を通す既存の試験に加えた。`formal/tests` は広げてよい範囲（`formal/Benitoite/`・`crates/benitoite/`）の外なので、取りまとめの確認を求める |

`CheckInput.lean` の変更は、使われなくなった `StdlibCorpus` の5行の削除だけである。`prepare`（標準名へ写さない準備）と `FromJson StdlibInput` は残した。前者は材料の読者を使う例と定理（`prepare_sound` など）が使い、後者は同じファイルの例が使う。どちらも版を持つ文書の読者ではない。

## 計画からのずれと申し送り

- 材料の読者 `readCorpusMaterial`・`readBuiltinMaterial` は、撤去した旧読者のうち版と文書の上位の欄の検査を除いた部分である。標準本体の採取資料と例だけが使い、六入口からは呼ばれない。旧読者と同じ Result の名前の写し（`CanonicalNames.resultJson`）を保った。採取資料の名前を標準鍵へ揃えた後に写しを外せるかは、標準本体の作業（R50-L.06ad〜ak）と L.06an に申し送る。
- 区間の交換の `surfaceVersion` は、Lean が18、Rust の書き出しと Python の台本（`interval_*.py`、`test_interval_exchange.py`、`prepare-range.py`）が17で、基準から食い違う。`test_interval_exchange.py` はこのため失敗する。本単位は受理する値を変えず、定数を corpus の版から切り離しただけである。R50.13 と R50.16b に申し送る。
- 設計書 07-04「交換の形式の版」「区間解析の独立交換の読者」と `formal/README.md` は、版16〜18・表8の読者と、区間の Surface の版を `corpusVersion` と照合する記述のままである。本単位の編集の範囲の外なので変えていない。設計書へ反映する単位に申し送る。
- `formal/tests/batch3-exchange/manifest.json`・`batch4-exchange/manifest.json`・`crates/benitoite/tests/desugar_export/batch3/manifest.json` の `corpusVersion`・`sidecarVersion` の欄は旧版の値を持つが、どの台本も読まない。manifest の整理を受け持つ R50.18a に申し送る。
- `builtinCheck` の要約の比較の繰り返し（`b.summaries`）は残した。table 10 は要約を伝送しないので比較件数は0であり、R50-L.06al の記録と同じである。
- 並行の R50-L.06i2 へ: `CheckInput.lean` で触ったのは `StdlibCorpus` の削除だけである。束2〜5 へ: `StandardBodyBundles/Check.lean` の `readMaterial` の型と戻り値は変えていない。
- 作業末の work、sandbox の外の試験、全比較、独立レビューは未実施である（取りまとめが行う）。Rust の試験は、Rust のファイルを変えていないので走らせていない。
