# R60.F1 段末レビューの別名とエフェクトの集合の直し

基準 B_WORK は `8c6577204c8cd448bf65df7b64d4b2e024fa29ee`、作業ブランチは `m014/r60.f1` である。[処置の表](../../reviews/RV-R60-stage-chatgpt-handling.md)のうち、重 1・中 1・情報を扱った。公開の型とシグネチャ、診断の表、交換形式の版、Lean の定義は変更していない。git の書き込み操作は行っていない。

## 所見ごとの処置

| 所見 | 変更 |
|---|---|
| 重 1 | [atom_order.rs](../../../../../crates/benitoite/tests/desugar_export/atom_order.rs) で、旧の表現に戻せる原子は旧の符号の 2 倍、起点付きパス・secrets を持つ原子は `Refinement.code` の 2 倍に 1 を足した符号とした。添字は後者の固定範囲も符号化し、原子の符号を作るときは添字に偶奇を付ける前の値を組み込む。原子を落とさず、一原子の行から集めた原子もプログラム全体の候補の整列で符号化する。表層・コア・区間の各出力とプログラム全体の候補を、入力と Lean の定義から定めた原子列と照合した。 |
| 中 1 | [decls.rs](../../../../../crates/benitoite/src/typeck/decls.rs) の別名展開を `Ty::instantiate_indices` と共有した。範囲を置き換えた原子・失敗型は既存の挿入処理が整列し、構造が等しいものだけを除く。閉じた範囲の重複・逆順・正順の 3 形と、範囲変数の `Double[A,A]`・`Double[B,A]` は、直接の型を持つメソッド実装をすべて受理した。一方が他方を覆う異なる範囲を一方だけの宣言と比較する負例は E0711 一件だった。宣言と実装の原子列は交換でも照合した。 |
| 情報 | 同じ [decls.rs](../../../../../crates/benitoite/src/typeck/decls.rs) で、範囲だけの群とは別に扱う角括弧について、従来の個数の診断を保ったうえで型引数と正規化済みの範囲引数を別に数える。`Mixed["api.example.com", 443]` は範囲引数一つと型引数なしであり、展開前に E0410 一件・終了 2 となる。[負例](../../../../../crates/benitoite/testdata/types/alias-mixed-missing-type.bnt)と[診断の期待](../../../../../crates/benitoite/testdata/types/alias-mixed-missing-type.diag.json)を追加した。主位置は適用全体（5 行 20〜49 桁、バイト 142〜171）である。 |
| 設計書 | [01-06「型の別名（初回リリース版）」](../../../../design/01-spec/01-06-type-system.md#型の別名初回リリース版)に不足の診断と置換後の集合の等しさ、[01-07「閉じた範囲引数」](../../../../design/01-spec/01-07-effects.md#閉じた範囲引数)に明示した重複と置換で生じる重複の違い、[02-05](../../../../design/02-impl/02-05-typechecker.md)の「宣言の検査」「型とエフェクトの表現」に個数の照合と正規化を記した。 |

### 原子の符号の根拠

`formal/Benitoite/Release/Refinement/AtomOrder.lean:6–9,24–27` が範囲の添字と原子の偶奇を定める。`ScopeSyntax.lean:52–56,100–103` により、絶対範囲・範囲変数・行変数の原子は旧の原子に戻せる。拡張された原子には `Codes.lean:62–63,112–146,231–235` の `PathBase`・`RangeExpr`・`RangeIx`・`Atom` の対の符号を使う。対とパスのパターンには `formal/Benitoite/Release/Order/Range.lean:30,128–130`、旧の範囲と添字には同ファイルの 223–227・242–244 行、旧の原子には同ファイルの `nameIxCode`（356 行）と `formal/Benitoite/Release/Order/Atoms.lean:51–53` の規則を使う。閉じた範囲では、起点やパスの木を展開せずに符号化する。

絶対パス・secrets・端点・起点付きパスを組み合わせた入力では、その順で候補に並ぶ。したがって、`File.Read` は secrets では端点より前に、起点付きパスでは端点より後に来る。範囲付きエフェクトが一原子ずつの行に分かれた対照入力では、同じパスの木を持つ `root` と `tmp` も別々の候補として残る。固定した期待順序は、上記の定義を整数の式に当てはめて求めた。

### Lean の実入口で確認したメソッドの照合

以下の行番号は B_WORK のものである。

1. `formal/SurfaceCheck/Main.lean:252–263,269–275,194–200` で交換を展開して検査の材料を作り、通常の全プログラムの経路では `CheckAccept.checkProgramAccepted` を呼ぶ。`formal/Benitoite/Release/Refinement/Surface/CheckAccept.lean:15–21` は `checkProgram` に型付けを委ねる。同じディレクトリの `CheckTables.lean:11–24` が準備後の各実装を `checkImpl` へ渡す。
2. `CheckDeclarations.lean:178–182` の `checkImpl` は `CheckDeclarationBase.lean:218–225` の `checkImplWith` から同ファイル 181–194 行の `checkMethods` に進む。照合するのはメソッドの有無、引数の実名、宣言側の署名で検査した本体である。実装側のヘッダーの型を型クラス側と列で比較してはいない。`formal/Benitoite/Exchange/CheckInput.lean:494–509,2784–2788,2801–2813` で、型クラス側の署名を型として読み、利用者のメソッド実装からは実名と本体を取り出す。
3. `formal/Benitoite/Exchange/CheckSupport.lean:237–242`、`FormationTypes.lean:38–43,102–118` により、入れ子の関数型の名前付き原子と行の原子も `Eff.readAtoms` で所属の述語になる。`Convert.lean:105–110` の `contains` は重複と順序に依存しない。`CheckDeclarationBase.lean:134–137,186–193` はこの署名を具体化・正規化して本体の検査に渡す。`CheckDeclarations.lean:45–53,72–79` と `CheckOpenDeclarations.lean:27–35` により、閉じた署名と範囲変数のある署名で検査器は分かれるが、どちらにも同じ表現の効果を渡す。
4. 効果行を含む型の等しさの規則でも、`formal/Benitoite/Release/Refinement/Surface/CheckCompare.lean:23–24,43–47` の `normTyEq` は `tyEqWith` を使う。`formal/Benitoite/Release/Refinement/FiniteCompare.lean:249,293–300,323–324` では各候補の所属を比較する。型付きの失敗は `formal/Benitoite/Release/Refinement/Finite.lean:43–46` で子の型を正規化してから整列し、重複を除く。したがって、確認した経路には、別名の置換で生じた同一原子の個数や順序に依存する照合がない。これはコードでの確認であり、同じ入力で実入口の受理を実行した結果ではない。

## 別機での書き出しと受け入れ

入力は [絶対・起点付きパス・secrets と端点の組](../../../../../crates/benitoite/tests/desugar_export/fixtures/alias-range-atom-order.bnt)、[一原子の行](../../../../../crates/benitoite/tests/desugar_export/fixtures/alias-range-single-atom.bnt)、[別名と直接の型を書いた五つのメソッド](../../../../../crates/benitoite/tests/desugar_export/fixtures/alias-range-effect-set.bnt) である。試験は [alias_ranges.rs](../../../../../crates/benitoite/tests/desugar_export/alias_ranges.rs) にある。リポジトリの根から次を実行する。

```sh
BENITOITE_DESUGAR_DIFF_DIR=target/r60.f1/exchange \
  cargo test -p benitoite --test desugar_export alias_ranges:: -- --test-threads=1
```

続いて全プログラムの入口に三件を渡す。いずれも期待は終了 0・`result.ok: true` である。区間の材料は同じ出力先の `<name>-interval/interval-material.json` にある。

```sh
cd formal
out=../target/r60.f1/exchange
for name in alias-range-atom-order alias-range-single-atom alias-range-effect-set; do
  lake exe surfaceCheck "$out/$name-corpus.json" \
    "$out/$name-builtins.json" "$out/$name-stdlib.json" \
    golden "$name.bnt" "$out/$name-surface.json" || exit
done
```

次の corpus のバイト数と SHA-256 は、局所で最終版の書き出しを再実行したときの値である。

| 書き出し | バイト数 | SHA-256 |
|---|---:|---|
| `alias-range-atom-order-corpus.json` | 12094 | `3eb0b6743b3543f2683406efd336e70d199bcb814c10bfdf6bf118adc059261c` |
| `alias-range-single-atom-corpus.json` | 10385 | `697b4a1b8c57e43ee57406d9665ba83cfced78c849f8b62914497953f6af5f80` |
| `alias-range-effect-set-corpus.json` | 15872 | `954698593fc2e6b4729ac540b4ca76759c17e23714943f1aa54a9d0d45bafb8c` |

## テスト追加時の関門と修正前の観測

1. 書き出しの試験は三層の原子の値と順序、候補の連なり、型クラスの契約と直接書いた実装の受理を交換の境界で確認する。CLI のゴールデンは診断一件の符号・文・位置・終了状態を確認する。
2. 拡張原子を符号化できない、または符号の違いによって端点との順が逆になると書き出しの試験が失敗する。別名展開で重複や逆順が残る場合と、被覆するだけの異なる原子を除く場合はメソッドの受理・拒否が変わる。型引数を範囲の字句で補った場合は負例が終了 3 になる。
3. 既存の別名の交換は絶対範囲と範囲変数を検査するが、起点付きパス・secrets を候補にする入力や、同じ名前の原子の重複・逆順を持つ別名をメソッドの照合へ渡す入力はなかった。既存の個数のゴールデンにも、実引数の字句数と別名のパラメータ数がたまたま等しい例はなかった。
4. 本番への差し込み口は追加していない。実処理系の `pipeline::check_files`、交換の入口、CLI を使う。

修正前に `cargo build -p benitoite --bin benitoite` は終了 0（1 分 32 秒）だった。この CLI で重 1 の二入力は終了 0、中 1 は `same`・`reversed`・`sameVar`・`reversedVar` の E0711 四件・終了 2（`ordered` は診断なし）、情報の負例は終了 3（`internal compiler error`）だった。修正前の `cargo test -p benitoite --test desugar_export alias_ranges:: -- --nocapture` は `0 passed; 3 failed`。組の書き出しは `order effect atoms: unknown range`、一原子の行は全体の候補を作る `catalog exchange parts: unknown range`、メソッドは上記の E0711 で失敗した。一原子の入力には修正後の確認で、同じパスの木を持つ別の起点も加えた。

## 局所検査

基準と変更後の CLI の `benitoite check --diagnostics=json <入力>` に、型と範囲の名前を与えた `Mixed[Integer, R]`、名前だけで個数が不足する `Mixed[Integer]`、不正なホスト、型パラメータが二つの別名に端点だけを渡す適用、型パラメータと path を持つ別名に `"/data/**"` だけを渡す適用を渡した。終了状態と標準出力・標準エラーが五形すべてでバイト単位で一致した。順に、終了 0、E0410、E0520、E0410、E0410 であった。

診断の表・構文の章は変えていないため `gen_skill` は実行していない。`skill_docs` の `generated_documents_are_up_to_date` は成功した。

初回の修正後の全交換試験は `104 passed; 1 failed; 4 ignored` であった。一原子の列にも符号の計算を要求したため、交換の対象外を示す添字 `"unit"` を出す既存の境界試験が `missing atom field rvar` で止まった。一原子の列は整列で順が変わらないため、その場で符号を使わない従来の動作を保った。プログラム全体の候補の整列はそのまま使い、対象外の試験の期待も変えていない。

| コマンド | 終了 | 出力の要点 |
|---|---:|---|
| `BENITOITE_GOLDEN_FILTER=alias-mixed-missing-type cargo test -p benitoite --test golden golden_suite -- --exact --nocapture` | 0 | `golden: 1 cases`、`formatter properties: 1 checked, 0 excluded`、`1 passed; 0 failed` |
| `cargo test -p benitoite --test spec_examples --test skill_docs --test reference_examples` | 0 | `spec_examples` 7 件、`skill_docs` 8 件、`reference_examples` 1 件。すべて成功（設計書の最終版で再実行） |
| `cargo test -p benitoite --test golden -- --nocapture` | 101 | `golden: 939 cases`、差分 296 件一致、コア IR 83 件一致、整形の性質 754 件。通信の 10 入力のみ不一致（下記） |
| `cargo test -p benitoite --lib` | 101 | `2167 passed; 6 failed; 34 ignored`（テスト 121.51 秒）。HTTP の六件のみ失敗（下記） |
| `cargo test -p benitoite --test desugar_export` | 0 | `105 passed; 0 failed; 4 ignored`。既存の対象外の境界試験と新規 3 件が成功 |
| 別機用の書き出しコマンド（前節） | 0 | `3 passed; 0 failed`。corpus・builtins・stdlib・区間の材料を各 3 組生成 |
| `cargo build -p benitoite --all-targets` | 0 | ``Finished `dev` profile``（初回 85.60 秒、最終版も成功） |
| `cargo clippy -p benitoite --all-targets -- -D warnings` | 0 | ``Finished `dev` profile``、警告なし |
| `cargo fmt --all -- --check` | 0 | 整形の差分なし |

ゴールデンの既知の失敗は、`testdata/network/` の `address-in-use`、`redirect`、`respond-twice`、`routes-and-post`、`status-above-range`、`status-below-range`、`status-informational`、`todo194-json-parse-server`、`todo198-cancelled-accept-reregisters`、`unanswered-exchange` の各 `.bnt` である。Direct・Request の両方式で `Operation not permitted (os error 1)` が発生した。他のゴールデン入力に不一致はなかった。

lib の既知の失敗は次の `runtime::io::http::tests` の六件である。いずれも待受けまたは接続の準備が `Operation not permitted` で拒否された。

- `continue_waits_for_writable_before_reading_body_and_sends_once`
- `rejected_connection_closes_only_after_discard_limit`
- `rejected_connection_closes_when_peer_shuts_down_write`
- `rejected_connection_deadline_survives_registration_retry`
- `resume_finishes_pending_response_without_replacement_bytes`
- `stopping_an_exchange_with_a_pending_or_dispatched_release_closes_without_waiting`

本番の Rust は 34 行追加・80 行削除、交換の道具・試験・入力とゴールデンは 369 行追加・18 行削除である。既存の試験と期待値の削除・弱化はない。

## 計画からのずれと申し送り

指定された局所の範囲で実行した。通信を要する既知の 16 件を除いて、追加した試験、全交換試験、ビルド、静的検査、文書検査は成功した。Lean の受理と作業末の work は、取りまとめの指定どおり局所では実行していない。

| 残りの手順 | 見込み | 担当と受け入れ |
|---|---|---|
| 三入力の交換を作り、Lean の `surfaceCheck` で全プログラムを検査 | 書き出しの局所実測はビルド済みで 12 秒以内。別機のビルドと Lean の検査時間は不明 | 取りまとめ。三件すべてで終了 0・`result.ok: true` を確認する |
| 作業末の work で lib 全件、割り当てた統合試験、静的検査を実行 | 別機の時間は不明 | 取りまとめ。局所で通信制限により失敗した 16 件も確認する |
| 段末の再レビューと取り込みの判断 | 不明 | 取りまとめ。実入口と work の結果を添えて再レビューへ渡す |

## レビューの処置

[R60.F1 の処置表](../../reviews/RV-R60.F1-handling.md)の R60.F1b を扱う。基準は `1aee528fa96fa923d8b457270b2cd29d3b96ea88` である。

### 修正前の再現

基準のソースを `cargo build --offline -p benitoite --bin benitoite` でビルドした（終了 0、13.85 秒）。中 1 は [交換入力](../../../../../crates/benitoite/tests/desugar_export/fixtures/alias-range-type-argument.bnt)の `innerA` と `innerB` を各ファイルに一つずつ置き、共通の import・別名・main とともに `target/debug/benitoite check <入力>` で検査した。レビューの略記とは異なり、型引数中の関数型は `uses` の列と次の引数を区別するため括弧で囲む。負例では、別名適用の外に書いたコールバック引数 `g` の効果だけを、別名の本体の効果と同じ範囲に書き換えた。

| 別名の適用 | 実引数 `g` の効果 | 修正前の出力と終了状態 |
|---|---|---|
| `M[(function() -> Unit uses File.Read[A]), B]` | `File.Read[A]` | 終了 2・E0519。一件。`File.Read[A]` is not covered by `File.Read[B]` |
| 同上 | `File.Read[B]` | 終了 0・診断なし。型引数の `A` が `B` に置き換わったことによる誤受理 |
| `M[(function() -> Unit uses File.Read[B]), A]` | `File.Read[B]` | 終了 3。`internal compiler error`、`alias range argument has no image in a type` |
| 同上 | `File.Read[A]` | 終了 3。同じ内部エラー |

原因は、展開前の別名の唯一の範囲パラメータ `P` と、使用箇所の `A` がともに添字 0 になることである。型引数を先に代入すると、その中の `A` まで `P` として置換する。逆に `B` の添字 1 に対応する像は別名の置換の列にないため、内部エラーになる。

範囲パラメータを持たない別名でも、型引数に使用箇所の範囲変数を含めると同じ内部エラーになることを追加で確認した。基準のソースを別の一時ディレクトリに展開し、同じコマンドでビルドしてから、交換入力の `Id` と `typeOnly` の側だけを検査した。出力は `internal compiler error` と `alias range argument has no image in a type`、終了 3 だった。基準のソースの抽出に同梱のライセンス二ファイルが不足していた初回はビルドが終了 101（94.02 秒）となり、二ファイルを加えた再実行は終了 0（39.99 秒）だった。

軽 1 は次の入力を `scoped-same-range.bnt` として同じ CLI で検査した。標準出力・標準エラーは空で終了 0 だった。範囲変数を二つの位置に渡す場合と閉じた範囲を渡す場合の両方を検査した。結果の関数型に効果行を持つ場合も過剰な拒否はなかった。

```bnt
import Benitoite.Unofficial.Scope
import Benitoite.Unofficial.IO.File

function gather[range P: path, range Q: path](left: Scope.PathIn[P], right: Scope.PathIn[Q], f: function() -> Unit uses File.Read[P], File.Read[Q]) -> Unit uses File.Read[P], File.Read[Q]
  f()
end function

function forward[range A: path](p: Scope.PathIn[A], f: function() -> Unit uses File.Read[A]) -> Unit uses File.Read[A]
  gather(left: p, right: p, f: f)
end function

function closed(p: Scope.PathIn["/data/**"], f: function() -> Unit uses File.Read["/data/**"]) -> Unit uses File.Read["/data/**"]
  gather(left: p, right: p, f: f)
end function

function select[range P: path, range Q: path](left: Scope.PathIn[P], right: Scope.PathIn[Q], f: function() -> Unit uses File.Read[P], File.Read[Q]) -> function() -> Unit uses File.Read[P], File.Read[Q]
  return f
end function

function forwardResult[range A: path](p: Scope.PathIn[A], f: function() -> Unit uses File.Read[A]) -> function() -> Unit uses File.Read[A]
  return select(left: p, right: p, f: f)
end function

function main() -> Unit
  ()
end function
```

利用者が定義した関数の呼び出しは、`scoped_calls.rs` の `signature_at_call` で未具体化の署名を返し、`calls.rs` の `user_instantiated_function` で `RangeSignature::instantiate_indices_user` を呼ぶ。ここで `EffectSet::instantiate_indices` が呼ばれ、同じ範囲になる二原子は照合の前に一つになる。一方、所見の `instantiate_open` を呼ぶ箇所のうち、`signature_at_call` で開いた添字を選ぶ `symbolic_ranges` は `IoShape::Single` に限られる。`signature.rs` の `io_shape_valid` はその形に範囲パラメータ一つ、効果原子一つ、Fail と行変数なしを要求する。遅延した操作の側も `scope_shape` が同じ形に限って登録し、具体化には一要素の列を渡す。早期の効果検査 `open_effects_covered_at` は原子ごとの被覆、後の `solve.rs` の `effect_accepts` は被覆または所属で比べ、原子列全体を構造の等号で比べない。過剰な拒否を再現しなかったため、`scoped_calls.rs` とその試験は変更しない。

情報 2 は同じ別名 `M` に対し、`M[Integer, A]` が終了 0、`M[Integer, "/data/**"]` が E0520 一件・終了 2 になることを確認した。パラメータを `[range P: path, T]` とした別名に `M["/data/**", Integer]` を渡しても E0520 一件・終了 2 だった。

### テスト追加時の関門

1. 二つの範囲変数のどちらを型引数の中で使っても、別名の本体の置き換えから独立することを確認する。受理した形では、交換の表層・コア・区間に残った内外の効果も照合する。
2. 型引数を先に代入すると、一形は正しいコールバックを拒否して誤ったコールバックを受理し、もう一形は添字の像がなく内部エラーになる。型検査だけが正しくても、交換の組み立てで添字を誤れば三出力との照合が失敗する。
3. 既存の別名の交換試験は別名本体の範囲の置き換えを確認するが、利用箇所の範囲変数を含む型引数は渡していない。
4. 実処理系と既存の交換の入口を使い、本番に試験のための変更を加えない。

型検査器の変更前に `cargo test --offline -p benitoite --test desugar_export alias_ranges:: -- --nocapture` を実行した。既存の三件は成功した。追加した二件は、交換に渡す側と誤ったコールバックを断る側の両方で `alias range argument has no image in a type` の内部エラーを検出し、終了 101（成功 3 件、失敗 2 件）だった。

### 修正後の受理と拒否

別名の本体だけで範囲を具体化し、その結果に型引数を代入した。範囲の具体化には引き続き集合を正規化する既存の処理を使う。公開の型、シグネチャ、診断の表示、交換形式、Lean の定義は変更していない。01-06「型の別名（初回リリース版）」には、型パラメータと範囲パラメータを併せ持つ別名での範囲引数の書き方を一文加えた。

| 入力 | 修正前 | 修正後の CLI |
|---|---|---|
| `innerA` に `File.Read[A]` のコールバックを渡す | E0519・終了 2 | 診断なし・終了 0 |
| `innerA` に `File.Read[B]` のコールバックを渡す | 診断なし・終了 0 | E0519 一件・終了 2。`File.Read[B]` は `File.Read[A]` に覆われない |
| `innerB` に `File.Read[B]` のコールバックを渡す | 内部エラー・終了 3 | 診断なし・終了 0 |
| `innerB` に `File.Read[A]` のコールバックを渡す | 内部エラー・終了 3 | E0519 一件・終了 2。`File.Read[A]` は `File.Read[B]` に覆われない |
| `typeOnly` に `Id[function() -> Unit uses File.Read[A]]` を書く | 内部エラー・終了 3 | 診断なし・終了 0 |

変わるのは、型引数に別名の使用箇所の範囲変数を含み、従来はその番号が別名の置換先に書き換わるか、置換先が見つからなかった形である。別名の本体の添字は従来と同じ範囲引数に置き換え、外側の効果の検査は変えない。軽 1 の入力は修正後も終了 0 だった。

### レビュー処置分の別機での書き出しと受け入れ

[交換入力](../../../../../crates/benitoite/tests/desugar_export/fixtures/alias-range-type-argument.bnt)には、新しく受理する三形を置いた。[交換試験](../../../../../crates/benitoite/tests/desugar_export/alias_ranges.rs)で、`innerA` のコールバックの効果は添字 0、外側の効果は添字 1、`innerB` ではその逆であることを表層・コア・区間の三出力で照合する。`typeOnly` では、コールバックの効果が添字 0 であることを照合する。リポジトリの根から次を実行する。

```sh
BENITOITE_DESUGAR_DIFF_DIR=target/r60.f1b/exchange \
  cargo test -p benitoite --test desugar_export alias_ranges:: -- --test-threads=1
```

続いて全プログラムの入口に追加分の corpus を渡す。期待は終了 0・`result.ok: true` である。区間の材料は同じ出力先の `alias-range-type-argument-interval/interval-material.json` にある。

```sh
cd formal
out=../target/r60.f1b/exchange
name=alias-range-type-argument
lake exe surfaceCheck "$out/$name-corpus.json" \
  "$out/$name-builtins.json" "$out/$name-stdlib.json" \
  golden "$name.bnt" "$out/$name-surface.json"
```

局所で書き出した `alias-range-type-argument-corpus.json` は 12067 バイト、SHA-256 は `f860afbe478799b4b90ed5ae620bd4cdb16a123d60af9be5caa1ae44ee620e46` だった。追加した三形はいずれも交換で対象外とならなかった。`surfaceCheck` は局所では実行していない。

### レビュー処置分の局所検査

| コマンド | 終了 | 外側の時間と結果 |
|---|---:|---|
| `cargo build --offline -p benitoite --all-targets` | 0 | 初回 19.96 秒、試験の最終版 2.38 秒 |
| 上記の交換の書き出し（Cargo に `--offline` を追加） | 0 | 最終版 4.17 秒。既存 3 件と追加 2 件が成功 |
| `BENITOITE_GOLDEN_FILTER=types/alias- cargo test --offline -p benitoite --test golden golden_suite -- --exact --nocapture` | 0 | 1.57 秒。別名のゴールデン 11 入力、コア IR 5 件、整形の性質 11 件 |
| `cargo test --offline -p benitoite --test golden -- --nocapture` | 101 | 129.43 秒。939 入力、差分 296 件一致、コア IR 83 件一致、整形の性質 754 件。下記の通信 10 入力のみ不一致 |
| `cargo clippy --offline -p benitoite --all-targets -- -D warnings` | 0 | 初回 13.10 秒、試験の最終版 1.25 秒。警告なし |
| `cargo fmt --all -- --check` | 0 | 最終版 4.56 秒。初回は追加試験の折り返しに差分があり、整形後は差分なし |
| `cargo test --offline -p benitoite --test spec_examples --test skill_docs --test reference_examples` | 0 | 11.71 秒。順に 7、8、1 件が成功 |

ゴールデンの通信の失敗は `testdata/network/` の `address-in-use.bnt`、`redirect.bnt`、`respond-twice.bnt`、`routes-and-post.bnt`、`status-above-range.bnt`、`status-below-range.bnt`、`status-informational.bnt`、`todo194-json-parse-server.bnt`、`todo198-cancelled-accept-reregisters.bnt`、`unanswered-exchange.bnt` である。Direct・Request とも `Operation not permitted (os error 1)` が出た。これらは前回と同じ入力である。

本番の Rust は 9 行追加・8 行削除、試験と交換入力は 87 行追加・17 行削除である。既存試験の削除や期待値の弱化はない。

作業末の work は局所検査の割り当てに含めず、Lean の実入口の検査とともに取りまとめに引き継ぐ。git の書き込み操作は行っていない。

| 残りの手順 | 見込み | 担当と受け入れ |
|---|---|---|
| 追加分の交換を作り、Lean の `surfaceCheck` で全プログラムを検査 | 局所の書き出しはビルド済みで約 5 秒。別機でのビルドと Lean の検査時間は不明 | 取りまとめ。終了 0・`result.ok: true` を確認する |
| 作業末の work で lib 全件・関係する統合試験・静的検査を実行 | 不明 | 取りまとめ。通信を要する入力も確認する |
| 再レビューと取り込みの判断 | 不明 | 取りまとめ。Lean の受理と work の結果を添える |

## 診断の証拠の一覧

R60.23 の照合台本（`verify_expectations.py`）が読む、この単位で足したゴールデンの診断の証拠である。別機で走らせた照合で一覧の漏れとして出たので、取りまとめが加えた（2026-11-27）。

| 証拠（`testdata/` からの相対パス） | 旧バイト数 | 旧 SHA-256 | 新バイト数 | 新 SHA-256 |
|---|---:|---|---:|---|
| `types/alias-mixed-missing-type.diag.json` | — | — | 314 | `4dcbf6d4d6d0339dfdbc5db8553de75488f2967b3a16bda09266e0b04c41e56d` |
