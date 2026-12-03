# R50.08c の結果

基準 B_WORK は `0bd66037c80ed1a7e11f591a02531f86ab9d9785`、ブランチは `m014/r50.08c` である。builtins table 10 の入力ごとの必須欄が未確定であるため、書き手の切替を止めた。変更したファイルは本記録のみである。

## 停止箇所

1. C7 は標準宣言をカタログから得ることを定める。builtins table 10 で残す入力固有の欄の必須集合とその復号は未確定である。`V19.readHeader` は版と標準表識別子を照合し、`inputs=42` の文書でも成功する。行まで読む `readBuiltins` は同じ文書を `unsupported builtins exchange version: 10; regenerate with version 9` で拒否した。`surfaceCheck` は corpus 19 を終了 2 で拒否した。`coverageProgramDiff` も同じ `readBuiltins` を呼ぶ。 [L.06h の申し送り](../r50-l.06h/results.md#計画との差と申し送り)・[版の読者](../../../../../formal/Benitoite/Exchange/Version.lean#L94)・[組込み表の読者](../../../../../formal/Benitoite/Exchange/Builtins.lean#L389)・[網羅性の入口](../../../../../formal/CoverageProgramDiff/Main.lean#L137)
2. 型引数付きの不透明型を読むには、正規化で実引数を保持する表現が要る。Rust の `V19BuiltinKey::source` は実引数を入力内の名前に含める。Lean の `checkOpaqueBinding` は arity が正の標準不透明型を拒否する。局所では `Task` と整数の実引数を持つ行が `parameterized standard opaque name has no canonical application: Task` になった。 [Rust の交換名](../../../../../crates/benitoite/tests/desugar_export/builtins.rs#L257)・[Lean の正規化](../../../../../formal/Benitoite/Exchange/CanonicalNames.lean#L72)
3. 三文書に入れる識別子には、全件カタログの生成資料の確定バイト列が要る。基準には L.06c/d の採取、L.06f の正規 data 列、L.06m の参照行生成がある。`standard_reference_row` は入力内の実 ID に対応する鍵の割り当てを引数に取り、L.06m の試験は代表行だけを渡す。新版の読者に供給するカタログの定義、対応する全件の鍵の割り当てと `revision/profile/digest` の組は基準から得られなかった。 [C18](../signatures.md#c18-バージョンと読者)・[L.06m の申し送り](../r50-l.06m/results.md#計画との差と申し送り)・[参照行生成](../../../../../crates/benitoite/tests/desugar_export/exchange.rs#L5675)

## 完了条件

| 項目 | 局所の結果 |
|---|---|
| corpus 19・table 10・coverage 8 の書き手と読者の接続 | 未完了。下記の局所試行で Rust の 5 入力が `V19.readCorpus` で復号された。三文書を使う実入口は版検査で終了 2。coverage 8 と table 10 の組の受理は未実施 |
| 標準本体の鍵、所有者と種別 | 局所試行は終了 0。L.06m が出した `fn:160` から `%List.map.refined` の核本体を引いた。メソッドの本体鍵を同じ実装の親辞書の鍵に変えた行と、`Option` の種別を `data` から `opaque` に変えた行を、それぞれ所属と種別の診断で拒否した |
| C19 の必須欄 | `V19.readCorpus` で 12 件を欄ごとの診断で拒否。入力の 2 欄、利用者の効果の `ops/issuers/declaredRange`、操作の `declaredRange`、ハンドラ観測行の 6 欄をそれぞれ一つずつ消した。builtins table 10 での所属と必須欄の検査は未実施 |
| C19 の発行、差し引き、範囲 | Rust の既存対照で型検査・IR の受理 5 件、拒否 `E0519/E0201/E0510`、Process 未読込時の `issuerEffects=[]` を確認した。局所の `normalizeV19` で発行の本体と観測の正規鍵、および元の定義名・位置・観測値の保持を確認した。新版の実入口での `B.effects` との所属照合、Lean の差し引きの再計算、範囲の受理・拒否の比較は未実施 |
| 独立 corpus 10 と区間の版 | 基準の契約で `typed_try_exchange_matches_independent_corpus_ten` と区間の既定統合試験が成功した |

## 局所検査

Rust は `<repo>` で `CARGO_NET_OFFLINE=true` として実行した。

| コマンド | 終了と出力 |
|---|---|
| `cargo test -p benitoite --no-fail-fast --test desugar_export --test coverage_export -- --nocapture` | 終了 0。 `desugar_export` は `82 passed; 0 failed; 2 ignored`、`coverage_export` は `3 passed; 0 failed; 1 ignored` |
| `cargo test -p benitoite --lib exchange_tests` | 終了 0、`12 passed; 0 failed; 1 ignored; 2155 filtered out` |
| `cargo build -p benitoite --all-targets` | 終了 0、``Finished `dev` profile [unoptimized + debuginfo] target(s) in 43.58s`` |
| `cargo clippy -p benitoite --all-targets -- -D warnings` | 終了 0、``Finished `dev` profile [unoptimized + debuginfo] target(s) in 23.95s`` |
| `cargo fmt --all -- --check` | 終了 0、整形差分なし |
| `git diff --check 0bd66037c80ed1a7e11f591a02531f86ab9d9785` | 終了 0、出力なし |

統合試験の初回は、書き出し先にリポジトリ外の一時ディレクトリを指定したため `output must stay inside this repository` で 29 件が失敗した。環境変数を解除して試験バイナリを直接実行した際は、作業ディレクトリがクレート外だったため `export_extensible_source` が相対パスを読めず `E0101` で失敗した。環境変数を解除し、表の Cargo コマンドから実行し直した結果が上記の件数である。

`cargo test -p benitoite --lib` は未実施。Rust に変更がないため、既知の sandbox の失敗 6 件も今回の実測件数には含めていない。作業末の work、sandbox 外、別機、全比較、独立レビューは未実施である。

指定の Rust 本体の差分検査は終了 1、該当 0 行であった。

```sh
git diff 0bd66037c80ed1a7e11f591a02531f86ab9d9785 -- crates/benitoite/src | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b)'
```

### Lean の局所試行

基準のビルド済みのモジュールを用い、`<repo>/formal` で固定版の Lean 4.34.1 を実行した。`<tmp>` に試行用の JSON と Lean ファイルを作った。識別子は局所試行用に revision 2・profile `writer-probe`・digest は小文字の `a` 64 桁とし、読者にも同じ独立の値を渡した。

- `desugar_export` の `v19 stdlib input:` 行の JSON を、L.06m の手順で stdlib table 10 に包んだ。同じ試験の `effect exchange:` が指す `effects-corpus.json` から、Rust が受理した 5 件の入力行をそのまま取り出した。上位を `version/standardTable/inputs` の corpus 19 にした。各負例はこの文書から一つの欄だけを削除した。
- `V19WriterProbe.lean` は [L.06m の試行のソース](../r50-l.06m/results.md#l06h-との局所接続の再現)を使用した。所有者を違えた既存の対照に加え、`Option` の data 参照の種別だけを `opaque` とした。別の対照では、局所カタログに arity 1 の `Task` を置き、`opaque` の参照 `["42:[{\"base\":\"Integer\"}]","Task"]` を検査した。
- C19 の正規化には `environment-complete` と、L.06m が書いた `IO.Process.Environment → Process.Environment` および `Benitoite.IO.Process.pathBases → Example.pathBases` の 2 行を使った。`group/name` をその入力に合わせた stdlib 行を `CheckInput.normalizeV19` に渡し、`issuerEffects` と観測の効果名、核の発行、定義名 `probe (fn:43)`、位置 `[0,0,1,0]`、Rust の観測値 `true/false/false` を固定値と比べた。

| コマンド | 終了と出力 |
|---|---|
| `LEAN_PATH=.lake/build/lib/lean lean -M 12288 --run <tmp>/V19WriterProbe.lean <tmp>/refs.json <tmp>/corpus19.json` | 終了 0。 `resolved fn:160 to %List.map.refined; implementation, members and builtins agree`、`standard implementation member ownership or order mismatch: impl:7452`、`standard reference kind mismatch: Option`、`parameterized standard opaque name has no canonical application: Task`、`normalizeV19: issuerEffects and observation use Process.Environment; issuePathBases uses Example.pathBases`、`normalizeV19: definition and path match; Rust observations are true/false/false` |
| `LEAN_PATH=.lake/build/lib/lean lean -M 12288 --run <tmp>/EntryProbe.lean <tmp>/{corpus19,issuerEffects,handlerObservations,issuers,effectRange,opRange,effectOps,definition,path,effect,issuesSelected,rustTypeckHandled,rustIrHandled}.json` | 終了 0。 `V19.readCorpus: five Rust inputs, observation counts [1,1,1,1,0]`。各負例は下記の診断。 `V19.readHeader builtins: passed with inputs=42`、`readBuiltins: unsupported builtins exchange version: 10; regenerate with version 9` |
| `.lake/build/bin/surfaceCheck <tmp>/corpus19.json <tmp>/builtins10-invalid.json <tmp>/refs.json effects environment-complete <tmp>/report.json` | 終了 2、`surfaceCheck: unsupported corpus exchange version: 19; regenerate with version 18`。 `builtins10-invalid.json` は正しい局所識別子を持ち、`inputs` を 42 とした文書である |

`EntryProbe.lean` は元文書と負例を `V19.readCorpus` に渡し、次の診断の一部をそれぞれ照合した。`builtins` の対照では同じ JSON を `V19.readHeader` と `readBuiltins` に渡した。

```text
missing exchange field: issuerEffects
missing exchange field: handlerObservations
EffectEntry.issuers: expected JSON array, got 'null'
EffectEntry.declaredRange: unknown symbolic range position
OpEntry.declaredRange: unknown symbolic range position
EffectEntry.ops: expected JSON array, got 'null'
HandlerObservation.definition: String expected
HandlerObservation.path: expected JSON array, got 'null'
HandlerObservation.effect: unknown effect atom
HandlerObservation.issuesSelected: Bool expected
HandlerObservation.rustTypeckHandled: Bool expected
HandlerObservation.rustIrHandled: Bool expected
```

### test-audit の作成時の関門

リポジトリに試験を追加・変更した件数は 0 件である。一時試行の契約を下表に示す。

| 問い | 答え |
|---|---|
| 守る契約 | Rust が書いた行を新版の局所読者が復号し、標準の本体鍵・種別・所有者と C19 の必須欄を検査する。発行と観測を正規化して元の定義・位置・真偽値を保つ |
| 捕まえる退行 | 別の種別や所有者の本体を選ぶ、欠けた欄を補って復号する、発行か観測の一方だけを正規化する、元の位置・観測値を変える |
| 既存試験で届かない理由 | 基準の Rust 統合試験は旧形式を書き出す。L.06h は Lean で入力を組み立て、L.06m の対照は stdlib の参照行を主に検査する。今回は採取した Rust の入力行も同じ Lean の正規化に渡した |
| 差し込み口 | 不要。既存の書き出しと `V19.readCorpus/readStdlib/readHeader`、`canonicalNames`、`normalizeV19`、`surfaceCheck` を使った |

## 編集の範囲の追加

該当なし。`Exchange/CheckInput` を含む Lean と Rust のソースに差分はない。

## 計画との差と申し送り

書き手の版切替と新版の実入口の成功は未完了である。builtins table 10 の入力固有の欄を合意し、行を読む処理と型引数付き不透明型の正規化を接続する必要がある。新しい三文書を生成する際は、読者が使うカタログと同じ確定資料から識別子と鍵の割り当てを渡す。標準 data の参照先は L.06f が固定した正規列である。標準本体全件の証明と旧読取経路・fixture の撤去は各後続単位の割り当てどおりである。

| 残りの手順 | 検査・受け入れ | 見込み |
|---|---|---|
| builtins table 10 の欄と型引数付き不透明型の形を取りまとめと確定し、使用するカタログと採取資料を固定する | 書き手と読者の同じ署名・欄・表識別子を照合する | 不明 |
| R50.08c の切替 | 局所 Rust 検査、新しい組の実入口の正例、所有者・種別・C19 の負例、C19 の差し引きと範囲の対照を確かめる | 元の単位全体で 80〜130 分。再開分は不明 |
| 取りまとめの work、後続の al/am と群 C の受け入れ | 統合試験と lib 全件を含む work、旧経路の撤去、群 C の独立レビューと処置の確認 | [検査の割り当て](../checks.md)。接続の受け入れまでの待ち時間は不明 |

## 再開（2026-11-22）

再開基準 B_WORK は `24a17a67d02440cecf084be307b1059b8d1ff0a3`、ブランチは `m014/r50.08c` である。C19 の Rust からの書き出しを新版の `surfaceCheck` に渡し、正例 5 件を受理し、範囲の負例 1 件を拒否した。網羅性の `coverageProgramDiff` は coverage 8 と builtins table 10 を同じ引数で読んだ。

### 交換の契約の確定

builtins table 10 の上位は `version/standardTable/inputs`、各入力は `group/name/primitives/effects/dataDecls` である。すべて必須である。`primitives` の各行は `{name,kind,owner}` で、`kind` は `primitive`・`operation`・`issuer` のいずれかとする。所有者を持たない primitive の `owner` は `null` である。読取時に種別・所属・一意性を照合し、選んだ効果の操作と発行がすべて揃うことを確かめる。

| table 9 の欄 | table 10 での扱いと理由 |
|---|---|
| `group`, `name` | 入力固有の識別子として残す。三文書の入力数と順序を含めて照合する |
| `prims` | 入力が使う組込みと、読込済みの効果の全所属を `primitives` の鍵で選ぶ。署名、型・範囲の引数、実行区分、操作・発行の所属、IO の形は標準表から引く。書き手は採取した署名と表の行を照合する |
| `effects` | 入力で有効な標準効果の鍵を残す。各効果の `ops/issuers/declaredRange` は標準表が持つ。たとえば Process 未読込の入力では Environment を選ばず、読込済みなら発行が未使用でも全所属を選ぶ。受理するプログラムは空の所属を持つ State を選ぶ |
| `resources`, `opaqueNames` | 型の登録・資源の印・正規鍵・arity は標準表に置く。実際の型の出現は `opaqueApp` の `name/args/ix` とし、名前は正規鍵、`args` は交換の型の列とする。参照行 `kind=opaque` は宣言の鍵だけを持つ。読者は arity を照合する。既存の型検査器は対象種別と保持する内容を組込み表から引く |
| `dataDecls` | 入力が宣言した data だけを残す。標準の data・構成子・欄・変性は L.06f の正規鍵と Rust の採取行を照合する。同じ宣言の列を実入口で検査する |
| `summaries` | 交換欄から外し、検査の入力になった標準と入力固有の宣言の列から要約を再計算する |
| `statePure` | 実行登録の情報を標準表から引き、入力で選んだ組込みに適用する |
| `supplementalData`, `supplementalPrims` | 標準の宣言と所属から引く。書き手が既存の採取処理で割り当てた入力内の番号は、stdlib の種別付きの参照行に写す |
| `effKinds`, `valKinds`, `valContents` | 標準表から引く。書き手は登録された種類、`RequestIn` が保持する `ClientRequest`、資源の登録を採取行と照合する |
| `admitsR` | Rust が採取した追加条件を標準表に保持する。範囲パラメータが 0 個の場合、採取値が `Any` であることを確かめ、Lean の表の追加条件は登録しない。既存の `RangeAdmissible` で通る実引数列は空だけであり、共通の Top 条件が真になることを `V19.rangeAdmissible_without_params` で示した。範囲パラメータがある署名は採取した規則を使う |

corpus は入力固有の宣言と C19 の観測を保持する。演算子の登録と標準宣言は標準表から引く。stdlib は標準関数と実装の本体鍵、所有者のメンバーの順序、種別付き参照を保持する。coverage は版 8 のまま、照合・束縛の出現と入力順を保つ。新版の `readBuiltins` が標準と入力固有の data を組み立てるので、`coverageProgramDiff` の引数を変えずに使える。独立 corpus 10 と区間の各文書の版は、それぞれの検査で確認した。

### 採取資料と変更ファイル

標準表は [catalog.json](../../../../../formal/Benitoite/Exchange/standard/catalog.json) の確定 UTF-8 バイト列である。revision は 1、profile は `default`、1,845,468 バイト、SHA-256 は `28f39c9621fbe0bd90a3c60002f1f98ea7831d92b4be9dc2dea2dbca9c6632a8` である。採取値は組込み 590 行（既定の形式化対象外 7 行を含む）、効果 14 行、data 67 行、不透明型 13 行、演算子 109 行、型クラス 13 行、実装 84 行、本体 552 行である。宣言種別と出どころの組 1,027 件に重複はなかった。効果別名 1 行と型別名 1 行も採取した。

| ファイル | 変更 |
|---|---|
| `crates/benitoite/tests/desugar_export/{catalog,catalog_identity,builtins,exchange}.rs` | 独立した標準採取と SHA-256、解決済み ID から選んだ参照、標準行との照合、型引数の構造化 |
| `crates/benitoite/tests/{desugar_export,coverage_export}.rs`、`desugar_export/{named,range_budget,scope_tables}.rs` | 通常の corpus のストリーム、名前付きの宣言表、C19 の対照、範囲の対照、網羅性のプログラム対照の出力を新版へ接続 |
| `formal/Benitoite/Exchange/{StandardSource,StandardDigest,StandardCatalog,Builtins}.lean` | 採取資料の SHA-256 をビルド時に `sha256sum` で照合し、同じ資料を埋め込む。table 10 の復号、標準表からの宣言の取得、形成用の材料の組立て |
| `formal/Benitoite/Exchange/{Syntax,Convert,FormationTypes,CanonicalNames,CheckInput}.lean` | 構造化した不透明型を復号し、arity を照合する。`CheckInput.lean` の差分は `normalizeV19` で照合を呼ぶ 1 行 |
| `formal/SurfaceCheck/Main.lean` | 同じ引数で版 19 を選び、表の鍵と順序を照合して既存の形成器・型検査器を呼ぶ |
| `formal/Benitoite/Exchange/standard/{Keys.lean,generate.py,catalog.json}`、本記録 | 採取結果と L.06f の正規鍵から資料を生成し、結果を記録する |

生成は `cargo test -p benitoite --test desugar_export exchange::export_standard_bodies -- --exact --ignored --nocapture` が採取先を表示する。採取先を `CAPTURE`、一時ディレクトリを `T` とし、`<repo>/formal` で `lake env lean -M 12288 --run Benitoite/Exchange/standard/Keys.lean "$CAPTURE/catalog-capture.json" > "$T/keys.json"`、`python3 Benitoite/Exchange/standard/generate.py "$CAPTURE/catalog-capture.json" "$CAPTURE/standard-bodies.json" "$T/keys.json" Benitoite/Exchange/standard/catalog.json` を実行する。Rust の書き手は資料のバイト列から SHA-256 を計算し、Lean は同じバイト列と生成した `StandardDigest.lean` をビルド時に照合する。

最終の書き手で採取をやり直した。試験は終了 0、`1 passed; 0 failed; 0 ignored; 84 filtered out` であった。一時ディレクトリへ再生成し、`cmp` で `catalog.json` と `StandardDigest.lean` がバイト単位で一致することを確かめた。どちらも終了 0 であった。書き手は実装のメソッドと super の件数を照合し、組込みの実行区分と範囲の追加条件は入力が選ぶ行の列全体を照合する。

一時コピーのカタログに改行を 1 つ追加して `lean -M 12288 <tmp>/StandardSource.lean` を実行した。終了 1、`standard catalog digest differs from the generated digest` であった。

### 新版の実入口での正負例

以下の `D` は Rust の `effect exchange:` 行が指す出力先、`T` は一時ディレクトリ、`L` は `<repo>/formal/.lake/build/bin` である。表層の各行は `"$L/surfaceCheck" "$D/effects-corpus.json" "$D/effects-builtins.json" "$D/effects-stdlib.json" effects "$NAME" "$T/report.json"` で実行した。

| `NAME` | 終了と報告 |
|---|---|
| `environment-complete`、`environment-unused-issuer` | 各 0、`result.ok=true`。観測はいずれも元の `probe (fn:43)/[0,0,1,0]`。Rust と Lean は発行の所属あり、差し引きなし |
| `ordinary-complete` | 0、`result.ok=true`。発行なし、両側とも差し引きあり |
| `ordinary-partial` | 0、`result.ok=true`。発行なし、両側とも差し引きなし |
| `ranged-valid` | 0、`result.ok=true`。範囲付きの `fetch` と `File.writeTextIn` の実引数を保持した |
| `ranged-rejected` | 1、`result.ok=false`、位置 `[0,0,1]`、`type or certificate check failed`。Rust の元ソースの拒否は `E0519`、`reason: notCovered` |
| Process 未読込の `independent-program` | 0、`result.ok=true`。同じコマンドの文書を `independent-program-*`、group と name を `golden independent-program` とした |
| `path-in`、`named-declarations` | 各 0、`result.ok=true`。三文書の接頭辞と name は各対照の名前、group は `golden` |
| `request-in` | 1、`result.ok=false`。三文書の接頭辞と name は `request-in`、group は `golden`。取得関数の呼出しで `call signature is invalid` |

環境の観測の Rust 欄を三つとも反転した入力は終了 0 で、`issuesSelected=false, rustTypeckHandled=true, rustIrHandled=true, leanIssuesSelected=true, leanHandled=false` を報告した。ファイルを一つずつ変えて同じ入口に渡した形成の負例は 23 件を終了 2 で拒否した。

| 負例 | 診断 |
|---|---|
| C19 の入力欄、効果・操作の欄、観測行の欄を一つずつ削除した 12 件 | 上の停止時に記録した `missing exchange field: issuerEffects` から `HandlerObservation.rustIrHandled: Bool expected` までと同じ欄別の診断 |
| 組込み参照の種別・所有者・鍵を変更 | `builtin reference kind mismatch: Console.write`、`builtin reference owner mismatch: Console.write`、`unknown builtin catalog key: Console.missing` |
| 所属メンバーを削除 | `missing standard effect member: Console.Write` |
| 必須欄 `primitives` の削除、余分な `issuers` の追加 | `missing exchange field: primitives`、`unexpected exchange field: issuers` |
| builtins の SHA-256、版を変更 | `builtins standard table identity mismatch`、`unsupported builtins exchange version: 9; regenerate with version 10` |
| `Option` の参照種別だけを変更、実装メソッドの本体鍵を同じ実装の super へ差し替え | `standard reference kind mismatch: Option`、`standard implementation member ownership or order mismatch: impl:7452` |
| `Scope.PathIn` の型実引数を 1 件追加 | `standard opaque type argument count mismatch: Scope.PathIn` |

`coverageProgramDiff` は `"$L/coverageProgramDiff" "$D/$NAME-program.json" "$D/$NAME-builtins.json" "$T/coverage.json"` で実行した。この検査の `D` は `<repo>/target/formal-t1-integer` である。 `accepted` は終了 0、`inputs=1 matches=2 bindings=0 matched=2 mismatched=0 outOfScope=0 fuelExhausted=0`。 `hole` は終了 1、`inputs=1 matches=1 bindings=0 matched=0 mismatched=1 outOfScope=0 fuelExhausted=0` であった。

### 局所検査と test-audit

Rust は `CARGO_NET_OFFLINE=true` で実行した。Lean はリポジトリが固定する Lean 4.34.1 で実行した。

| コマンド | 終了と出力 |
|---|---|
| `cargo test -p benitoite --no-fail-fast --test desugar_export --test coverage_export -- --nocapture` | 終了 0。 `desugar_export` 83 成功・2 ignored、`coverage_export` 3 成功・1 ignored |
| `cargo test -p benitoite --lib exchange_tests` | 終了 0、`13 passed; 0 failed; 1 ignored; 2155 filtered out` |
| `cargo build -p benitoite --all-targets` | 終了 0、dev プロファイルの終了行 |
| `cargo clippy -p benitoite --all-targets -- -D warnings` | 終了 0、dev プロファイルの終了行 |
| `cargo fmt --all -- --check` | 終了 0、整形差分なし |
| `cargo test -p benitoite --lib` | 終了 101、`2129 passed; 6 failed; 34 ignored; 0 measured; 0 filtered out`。6 件はいずれも `runtime::io::http::tests` の `PermissionDenied` で、sandbox の既知の失敗 |
| `lake build surfaceCheck coverageProgramDiff` | 最終差分で終了 0、`Build completed successfully (2127 jobs).`。共有ロック待ち 287 秒、実行 23 秒 |
| `lake build` | 最終差分で終了 0、`Build completed successfully (2594 jobs).`。共有ロック待ち 1067 秒、実行 11 秒 |
| `LEAN_PATH=<tmp>/modules lean -M 12288 --run SurfaceCheck/Main.lean` と上記の実入口と同じ引数 | 最終の `CanonicalNames.lean` を `lean -M 12288 -o <tmp>/modules/Benitoite/Exchange/CanonicalNames.olean Benitoite/Exchange/CanonicalNames.lean` で検査・コンパイルし、ほかのモジュールにはビルド済みのものを参照した。最終の書き出しで C19 の正例 5 件は終了 0、範囲の負例は終了 1、形成の負例 23 件は終了 2 |
| `LEAN_PATH=.lake/build/lib/lean lean -M 12288 --run <tmp>/ContractProbe.lean` | 終了 0。標準表の形成で対象内の組込み 583 件、効果 14 件、data 67 件、実装 84 件を確認。 `Task[T]` の交換の実引数を復号・正規化で保持した。下記の核への変換の境界も確認した |
| `git diff --check 24a17a67d02440cecf084be307b1059b8d1ff0a3` | 終了 0、出力なし |

lib 全件は Clippy の指摘を直す前に一度実行し、最終差分で交換の lib 対象 13 件を全件再実行した。初回の統合試験では手書きの `named-types` の注釈欄が欠けて失敗した。固定対照に明示して再実行した。Clippy の初回は標準 data の照合が `map().flatten()` であったため失敗し、標準行の照合と固有行の追加をループ内で行う形に変更した。

lib の sandbox の既知の失敗は `continue_waits_for_writable_before_reading_body_and_sends_once`、`rejected_connection_closes_only_after_discard_limit`、`rejected_connection_closes_when_peer_shuts_down_write`、`rejected_connection_deadline_survives_registration_retry`、`resume_finishes_pending_response_without_replacement_bytes`、`stopping_an_exchange_with_a_pending_or_dispatched_release_closes_without_waiting` である。

指定の Rust 差分検査は終了 1、該当 0 行であった。

```sh
git diff 24a17a67d02440cecf084be307b1059b8d1ff0a3 -- crates/benitoite/src | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b)'
```

追加した Rust の試験は `standard_opaque_application_keeps_type_arguments_in_corpus` の 1 件である。 `desugar_export` と lib のそれぞれで、同じ交換器を通す。

| 作成時の関門 | 答え |
|---|---|
| 守る契約 | 実際の型検査・脱糖を経た `Task[T]` と `Task[Integer]` の `opaqueApp` が正規鍵・範囲・それぞれの実引数列を保持する |
| 捕まえる退行 | 型引数を文字列に戻す、型変数・具象型の一方を落とす、型名の参照行を実引数ごとに分ける |
| 既存試験で届かない理由 | L.06m の `File.Reader` は arity 0 である。実ソースの型引数を持つ出現と、宣言の参照行の両方を同じ新版の出力で確かめる必要がある |
| 差し込み口 | 不要。通常の型検査、脱糖、書き出しを使い、期待はソースの型から固定した |

### 編集範囲の追加と申し送り

標準全件の採取・型の復号・読者を接続するため、単位の元の行にある書き手に加えて、上表の `catalog*.rs`、`exchange.rs`、`builtins.rs` と Lean の交換モジュールを変更した。`surfaceCheck` の入口はこのリポジトリでは `formal/SurfaceCheck/Main.lean` にある。`CheckInput.lean` は `normalizeV19` の不透明型の変換 1 行を L.06i に申し送る。C19 の範囲付き操作とメソッドに必要な有限の原子の具体化は、新版の材料を作る段で既存の `atomsFor` と `instAtoms` から得た。

型引数付き不透明型の交換と arity の照合は完了した。開いた `Task[T]` の核での型検査には追加の規則が要る。局所試行で `Ty.opaque "Task[T]"` に整数を置換しても名前が変わらない等式を確かめた。Rust が型検査する `relay[T]` とその具体化の出力を構造のまま保持し、核へ写す段では `parameterized opaque type outside the core calculus: Task` を返す。資源の実行規則と主定理の文には差分がない。

範囲の書き出しの既定 Rust 試験は成功した。追加対照の `path-in` と `named-declarations` は、正規化で `PathIn` を `.scoped` に置き換えた最初の実装では、既存の組込み署名の `.opaque` と合わず、検査が終了 1 であった。既存の組込み署名と同じ型へ変換する試行では 2 件とも終了 0 となり、C19 の `ranged-valid/ranged-rejected` はそれぞれ終了 0 と 1 であった。そこで交換の正規化は arity を照合し、型を保持することにした。対象種別と保持する内容は既存の組込み表から引く。`request-in` は標準の取得関数 `Http.ClientRequest.url` を呼ぶ位置 `[0,0,1,1,0,0,1,0,0]` で、引き続き `call signature is invalid`（終了 1）となった。標準本体の後続の証明と比較の接続、旧入口・fixture の撤去は計画の各単位に引き継ぐ。

作業末の work、sandbox 外の試験、別機の実行、全比較、独立レビューは未実施である。

## 取りまとめの作業末の work（2026-11-22）

基準 `0bd66037c80ed1a7e11f591a02531f86ab9d9785`、HEAD `5e24af3cae96be2b9c83f11cf12ff2b27760aceb`。コマンドは `scripts/check.sh --level work --base 0bd66037c80ed1a7e11f591a02531f86ab9d9785 --test desugar_export --test coverage_export`（Lean のロックの置き場所を `LAKE_LOCK_DIR` で指定）。選ばれた単位は fmt・lint_default・lib_default・tests_related・source_rules・skill_generated・spec_tally・formal_build。終了 0、外側 245 秒。lib は 2,135 件成功・34 件 ignored、`coverage_export` は 3 件成功・1 件 ignored、`desugar_export` は 83 件成功・2 件 ignored。計画からのずれはない。
