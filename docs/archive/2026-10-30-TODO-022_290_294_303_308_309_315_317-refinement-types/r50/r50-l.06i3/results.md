# R50-L.06i3 辞書付きの名前の値化

ブランチは `m014/r50-l.06i3`、再開の基準 B_WORK は `ab5595395446232a9af1592e761f1aaa9ba4be19` である。再開の基準には、中断時点の実装と検査用の一時テストが含まれる。単位全体の差分は、その直前の `28403c5712181c8f61dfd7ce19ef228371977707` と比較する。

## 変更

| 対象 | 変更 |
|---|---|
| 閉じた表層と開いた表層 | `funDicts`・`methName`・`opDicts` に、全仮引数の下で読む結果の型と潜在効果を持たせた。`E_DictValueDep` は先行する仮引数を参照する列に `dependentFn` を与える。その文脈で呼び出しの引数、結果の部分型関係、潜在効果の被覆を検査する。 |
| 脱糖 | 三つの名前の値化で `dictLam` を使う。先行する仮引数を参照する列は `dependentLam`、それ以外は引数の型を外側に戻した `lam` になる。どちらの本体も辞書を捕捉し、束縛した引数で呼び出す。 |
| corpus 19 の交換 | 三つの構成子に必須の `ret` を加えた。書き手は型検査済みの依存列から `params`・`ret`・`eff` を書く。核の合成ラムダには値化する名前の位置から同じ署名を引く。パイプの裸の名前と直接呼び出しの頭では合成ラムダ用の注釈を登録しない。 |
| メソッドと操作の署名表 | 型検査済みの署名と核の署名を、篩を消去した関数型と残りの宣言情報について照合する。署名の交換には型検査済みの篩を含める。 |
| 設計書 | 01-12「型クラス」と操作の値化、07-04 の値化の規則と交換の記述を同期した。 |

処理系の核 IR は引き続き `dictionary_lambda` で合成ラムダを作る。交換の書き手が、そのラムダの型検査済みの署名を使って `dependentLam` を組み立てる。表層の脱糖と核 IR の各書き手から得た核を `desugarDiff` に渡す。

## 編集の範囲の追加

- `formal/Benitoite/Exchange/standard/catalog.json` と `StandardDigest.lean` は、読者が組み込む標準本体を新版で復号するため再生成した。追加は `methName` 27箇所と `funDicts` 4箇所の `ret` である。生成結果からこの31欄を除いた JSON を旧版と比較し、等値を確認した。標準 data の変性を含む宣言表もこの比較に含む。
- `formal/Benitoite/Interval/SurfaceSyntax.lean` は、区間解析用の構文と依存型を持つ表層の間の変換を新しい引数に合わせた。区間解析用の構文から持ち上げるときは `Unit` と空の効果を補う。
- `formal/Benitoite/Release/Refinement/Surface/` では、開いた表層の転送、名前と範囲の改名、述語の評価の証明、既存の範囲と呼び出しの例を構文と規則に追随させた。`formal/SurfaceCheck/Batch.lean` は走査に使うパターンの引数個数を合わせた。
- `formal/Benitoite/Release/Refinement/Surface/CheckBuilderRejection.lean` は、構築器の式には値化の署名がないことを新しい規則の場合にも簡約する。
- `crates/benitoite/tests/desugar_export.rs` に中断時点で残っていた一時テストは、作業木の外で書き出しに使い、製品のテストターゲットから除いた。

## 試行で見つけた問題

| 試行 | 結果と処置 |
|---|---|
| メソッド・操作の交換 | 篩のあるスキームを核 IR の篩を消したスキームと直接比べ、表を書き出す前に停止した。篩の消去を照合に反映した。 |
| 非依存の値化にも署名を記録した後の統合試験 | パイプ右辺の裸の名前を合成ラムダとして扱い、4件が `unmatched lambda` になった。裸の名前にパイプ節点の呼び出し文脈を設定すると、4件を含む85件が通った。この実行は標準本体の採取を含み、全 corpus の書き出しを除く。 |
| 共有 Cargo ターゲットでの同名の成果物 | 再試行のフィルタで0件になった。その実行は証拠に使わず、この単位で引数をそのままコンパイラに渡す `CARGO_BUILD_RUSTC_WORKSPACE_WRAPPER` を指定し、成果物のファイル名を区別した。作業木に生成物を置く既存の統合試験は、一時ディレクトリに写した同じソースから実行した。 |

## 処理系の検査

| コマンド | 結果 |
|---|---|
| `cargo build -p benitoite --bin benitoite` | 終了 0。27.46 秒。 |
| `cargo clippy -p benitoite --all-targets -- -D warnings` | 終了 0。41.63 秒。 |
| `cargo fmt --all -- --check` | 終了 0。 |
| `cargo test -p benitoite --test desugar_export -- --include-ignored --skip export_desugar_corpus` | 終了 0。標準本体の採取を含む85件が成功し、全 corpus の書き出し1件を除いた。 |
| `cargo test -p benitoite --lib exchange_tests` | 終了 0。成功13件、ignored 1件。 |
| `cargo run -q -p benitoite -- check <入力>` | 正例9件は終了 0。関数・メソッド・操作の負例3件は、各入力の `upper: 1` で `E0474`、終了 2。 |
| `git diff --check 28403c5712181c8f61dfd7ce19ef228371977707` | 終了 0。 |

Cargo は共有の `CARGO_TARGET_DIR` を指定し、オフラインで実行した。既定の lib テストがソースツリーに作った空の `target/f18-tests` と `target/l13-unit` は、検査後に親ディレクトリごと取り除いた。採取を二回行い、`catalog-capture.json` と `standard-bodies.json` のバイト列が一致した。カタログの SHA-256 は `45b70f67be1c903bea1656e82fac7ebc27d5ad8a510aa3db8e31873d37c456b5` である。

### 作業末の検査

`scripts/check.sh --level work --base ab5595395446232a9af1592e761f1aaa9ba4be19 --test desugar_export --dry-run` の選択に従った。既定の Lean ビルドは共有ロックで別に起動済みなので、Rust と文書の検査を `--only` で先に実行した。

`fmt` と既定の Clippy（lib・tests・examples）は終了 0。既定の lib 全件は終了 101（`work` は終了 1）で、成功2,130件、失敗6件、ignored 34件であった。失敗は次の HTTP の試験で、ループバックのソケットを用意するときに sandbox が `Operation not permitted (os error 1)` を返した。取りまとめが sandbox 外で同じ構成を検査する条件に該当する。 [検査の割り当て](../checks.md)

- `runtime::io::http::tests::continue_waits_for_writable_before_reading_body_and_sends_once`
- `runtime::io::http::tests::rejected_connection_closes_only_after_discard_limit`
- `runtime::io::http::tests::rejected_connection_closes_when_peer_shuts_down_write`
- `runtime::io::http::tests::rejected_connection_deadline_survives_registration_retry`
- `runtime::io::http::tests::resume_finishes_pending_response_without_replacement_bytes`
- `runtime::io::http::tests::stopping_an_exchange_with_a_pending_or_dispatched_release_closes_without_waiting`

中断以降の検査は `--only tests_related,source_rules,skill_generated,spec_tally,spec_examples` で実行し、終了 0 であった。`desugar_export` は成功84件、ignored 2件。ソースの規約、同梱 Skill の再生成、仕様の対応の集計は通り、仕様の例は7件が通った。

## 値化の入力

関数の正例には `bind g <- bound` と、束縛に関数型を注釈した対照を含む。関数・メソッド・操作の正例では、後ろの引数の篩は `lower <= x` で、値を束縛した後に `lower: 0, upper: 1` を渡す。負例は `lower: 2` に置き換えた。処理系の書き出しで拒否された入力行は `excluded` に入るため、Lean に篩の拒否まで進ませる試行には、正例の交換の表層に同じ置き換えを施す。

値化だけを検査する入力では、束縛した値の呼び出しを削った。操作の例ではハンドラも外し、効果付きの関数型の注釈を持つ束縛を `main` に置いた。型注釈の負例は、束縛の注釈だけから `{x | lower <= x}` を外した。実 CLI はこの正例3件を受理し、負例3件は `E0474` で拒否した。

三つの直接呼び出しも対照に使った。値を束縛する行を削り、次の呼び出しの頭を元の名前に置き換えた。試行は通常の CLI と corpus の書き出しを使う。以前の統合試験は、先行する仮引数を参照する辞書付きの値化を通したときの、依存列の位置や `ret` の欠落を検出できなかった。本番の型検査・脱糖への差し込み口は不要である。新しい恒久テストは置いていない。

<details>
<summary>fn-value.bnt</summary>

```text
trait Label[T]
 function label(value: T) -> Integer
end trait
implement Label[Integer]
 function label(value: Integer) -> Integer
  return value
 end function
end implement
function bound[T: Label](item: T, lower: Integer, upper: Integer{x | lower <= x}) -> Integer
 return upper + Label.label(value: item)
end function
function main() -> Unit
 bind g: function(item: Integer, lower: Integer, upper: Integer{x | lower <= x}) -> Integer <- bound
 bind n <- g(item: 1, lower: 0, upper: 1)
end function
```

</details>

<details>
<summary>meth-value.bnt</summary>

```text
trait Clamp[T]
 function clamp(item: T, lower: Integer, upper: Integer{x | lower <= x}) -> Integer
end trait
implement Clamp[Integer]
 function clamp(item: Integer, lower: Integer, upper: Integer{x | lower <= x}) -> Integer
  return upper
 end function
end implement
function main() -> Unit
 bind m: function(item: Integer, lower: Integer, upper: Integer{x | lower <= x}) -> Integer <- Clamp.clamp
 bind n <- m(item: 1, lower: 0, upper: 1)
end function
```

</details>

<details>
<summary>op-value.bnt</summary>

```text
trait Label[T]
 function label(value: T) -> Integer
end trait
implement Label[Integer]
 function label(value: Integer) -> Integer
  return value
 end function
end implement
effect Pick
 function pick[T: Label](item: T, lower: Integer, upper: Integer{x | lower <= x}) -> Integer
end effect
function main() -> Unit
 bind n <- handle
  bind p: function(item: Integer, lower: Integer, upper: Integer{x | lower <= x}) -> Integer uses Pick <- pick
  p(item: 1, lower: 0, upper: 1)
 with
 case pick(item, lower, upper) -> resume(upper)
 end handle
end function
```

</details>

関数の注釈なしの入力 `bare-bind.bnt` は、上の `fn-value.bnt` の `bind g: … <- bound` を `bind g <- bound` に置き換えたものである。

注釈なしの束縛で値化だけを検査する対照では、`fn-value.bnt` の `main` を次の二定義に置き換えた。実 CLI、`surfaceCheck`、`checkCanonical` が受理し、`desugarDiff` は5定義で一致した。

```text
function acceptValue(f: function(item: Integer, lower: Integer, upper: Integer{x | lower <= x}) -> Integer) -> Unit
 return ()
end function
function main() -> Unit
 bind g <- bound
 acceptValue(f: g)
end function
```

## Lean の検査

| 検査 | 結果 |
|---|---|
| ロック経由の既定 `lake build`、初回 | 共有ロック待ち5,182秒、実行2,059秒、終了 1。二つの証明でエラーが出た（下記）。 |
| ロック経由の既定 `lake build`、修正後 | ビルド終了 0、2,615ジョブ。ビルドの `declaration uses 'sorry'` は0件。 |
| 公理 | 進行、保存、エフェクトの健全性、`desugar_typed`、表層の受理の健全性、`Check.dictValueDep_step`、`CheckOpen.dictValueDep_step`、`OpenSurface.dictValueDep_core`、`desugarExpr_dictValue`、`prepareCanonical_wellFormed`、`checkCanonical` の11件はすべて `propext`、`Classical.choice`、`Quot.sound` を用いる。`sorryAx` は0件。 |
| `surfaceCheck` と `checkCanonical`、値化の正負 | 関数・メソッド・操作の値化だけを含む3件を受理し、束縛の型注釈から篩を外した3件を型の検査で拒否した。処理系の書き出しと Lean の読者は corpus 19・table 10 を使用した。 |
| `surfaceCheck`、必須欄 `ret` | 三つの値化の欄を一件ずつ取り除く対照は、各入力の復号で終了 2。 |
| `desugarDiff` | 値化後の呼び出しも含む9プログラム、33定義が一致し、不一致・対象外は0件。Rust が拒否した負例3件は `excluded`。値化だけの3プログラム、10定義も全件一致した。 |
| 標準カタログの再生成 | `Keys.lean` と既存の生成器でカタログを再生成し、カタログと `StandardDigest.lean` の両方が作業木のファイルとバイト単位で一致した。 |

既定のビルドは指定の共有ロックを通し、`lakefile.toml` の `-M 12288` を適用した。一ファイルの公理と実入口の検査も同じロックを通して `lean -M 12288` で実行した。初回にエラーが出た `CheckBuilderRejection.lean` の `Check.builderOp_empty_rejected` では、構築器の式について `dictValueSig` を簡約するようにした。`Monad2Examples` の有効範囲の証明では、メソッドの引数型の列について `paramsIndependent` を簡約するようにした。進行、保存、エフェクトの健全性、`desugar_typed` は従来の言明で検査した。

### 値化した後の呼び出し

証明書を付けない交換では、直接呼び出し3件と非依存の値化1件を受理し、依存する値を経由した呼び出し5件を `type or certificate check failed` で拒否した。関数の例で値化の後続を単位値に置き換えると受理したため、拒否を値の呼び出しに切り分けた。間接呼び出しでは、名前付き引数を収めた一時変数を使って `lower <= upper` を検査する。既定の候補だけでは、これらの変数とリテラルの等式から不等式の証明書を構成できなかった。

既存の `Certificate.substitute` を二回使う証明書を交換の `logicCertificates` に付けた。まず上限を 1、下限を 0 に置き換え、閉じた `0 <= 1` を検査する。参照した等式は仮定の番号 2 と 5 である。証明書の鍵は、次表の式の位置に `[22, 2, 2, 1]` を足した位置と番号 0 である。証明書の `actions` は空列である。

| 入力 | 式の位置 | `surfaceCheck` |
|---|---|---|
| `fn-value.bnt`、`bare-bind.bnt` | `[0, 1, 1, 1, 0]` | 各終了 0 |
| `fn-value-noann.bnt` | `[0, 1, 1, 0, 0]` | 終了 0 |
| `meth-value.bnt` | `[0, 0, 1, 1, 0]` | 終了 0 |
| `op-value.bnt` | `[0, 0, 1, 0, 0, 1, 0]` | 終了 0 |
| 下限を 2 に変えた関数・メソッド・操作 | 各正例と同じ位置 | 同じ証明書を渡すと各終了 1 |

`checkCanonical` でも、証明書を付けた5件と対照4件の計9件を受理した。下限を 2 に変えた3件は、同じ証明書を渡すとすべて型の検査で拒否した。この追試は共有ロック待ち1,629秒、実行16秒、終了 0 であった。値化後の呼び出しに要る証明書の取得は、J50-2 の問い合わせと応答の対象である。 [計画](../../plan.md)
