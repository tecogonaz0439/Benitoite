# RV-R10b.38c4b-perf 処置の確認

対象は処置のコミット `8276ea9ed8e062b3ad52f91924fdd9550c2de100`、親は `9c0075adc5e2d7132f0abdbba10a9b2d8ef48d42`、比較の基準は `ce34a0eec25f16a700c86ad65156ac8be4f16d90` である。2026-11-16 に、[本レビュー](RV-R10b.38c4b-perf-report.md)と[処置の説明](RV-R10b.38c4b-perf-handling.md)を照合し、依頼された処置の確認を一回行った。ソース・試験の変更と git の書き込み操作は行っていない。

所見は1件である。F1の報告済み入力と対照は基準と一致した。一方、義務自身の型が参照する局所を文脈の省略条件に含めておらず、別の入力で終了3から終了0への変化が残る。節ごとの判定を再利用すること自体には所見は無い。

| 番号 | 重さ | 内容 | 根拠の区分 |
|---|---|---|---|
| C1 | 受理・拒否が変わる | 義務の型が参照する `BindVar` の検査を省く場合が残る | コードの読解と基準との実行比較で確認 |

## C1: 常に残す節だけでは義務の文脈を決められない

**場所:** `crates/benitoite/src/typeck/context.rs:2924`〜`:2926` の省略条件、同ファイル`:1523` の `always_kept_resolved`。関連箇所は`:3440` からの `obligation_context_refs`、特に`:3454` 以降の義務の型・値からの局所の収集と、`:3502` の束縛の選別である。重さは「受理・拒否が変わる」である。再現した差は、利用者の型の誤りによる終了2からの変化ではなく、内部診断による終了3から受理への変化である。

### 読めば確定する不足

`always_kept_resolved` は、常に残す節の型と事実だけを調べる。その結果が全て `Plain` なら、又はそのような節が一つも無ければ `Some(true)` を返す。しかし従来の `obligation_context_refs(..., false)` は、義務の `from`・`to` と値の項が参照する局所を最初に集め、その局所の `BindVar` も残す。常に残す節が局所を参照しなくても、義務自身の型が参照すれば `BindVar` は残る。

`trivial` は、出どころの頂上の篩の述語が局所を参照することを禁じていない。先行する文脈外の局所の検査も、参照した局所が文脈内に在ることを確認するものであり、その束縛の型の確定までは確認しない。このため、常に残す節だけを調べる新しい条件でも、従来なら残して検査する未確定の `BindVar` を飛ばせる。

同ファイル`:1441` の `recorded_obligation_context` には、義務の型・値から局所を集め、空の場合だけ常に残す節の速い経路を使う条件がある。今回の `skip_context` は、この関数より前で文脈全体の作成を省くため、その条件を通らない。`always_kept_resolved` の「常に残す節がどれも局所を参照しなければ、従来の経路も `bind` の局所を残さない」というコメントには、義務自身の参照が空であるという前提が足りない。

これはF1の処置に残る不足である。親の性能対策も自明な義務の文脈を無条件に省いていたので、処置で初めて発生した別の退行とは分類しない。

### 実行して確認した入力と結果

次が、一時領域へ置いた `block-tester-return.bnt` の全文である。

```text
data Opt[T]
 Some(T)
 None
end data
function main() -> Unit
 ()
end function
function f() -> Boolean
 bind p <- Opt.None
 bind b <- Opt.isSome(p)
 return block
 b
 end block
end function
```

`p` のdataの型引数は未確定である。`b` の型の篩には、`p` が `Opt.Some` かどうかとBooleanの結果を対応させる述語が残る。ブロックを返す位置の義務は、篩を持つBooleanから宣言の `Boolean` への忘却であり、値の項は無い。義務の型は局所 `p` を参照するが、常に残す節は無い。

| 入力 | 基準release | 処置後release | 処置後debug |
|---|---|---|---|
| 上の全文 | 終了3、内部診断1件 | 終了0、診断無し | 終了0、診断無し |
| `bind p` に `Opt[Integer]` の型注釈を加える | 終了0、診断無し | 終了0、診断無し | 終了0、診断無し |
| ブロック経由の返却を `return b` へ替える | 終了3、内部診断1件 | 終了3、内部診断1件 | 終了3、内部診断1件 |

全行の標準出力は空である。終了3の標準エラーは、同じ入力を渡した各版で全文が一致した。最初の入力の基準の標準エラーは次のとおりである。

```json
{"kind":"internal","severity":"error","code":null,"message":"internal compiler error","primary":null,"secondary":[],"notes":["benitoite 0.0.13","the error occurred in the check stage","refine obligation context has an unresolved type","this is a bug in the implementation; please report it with the script that caused it, after removing any secrets"],"helps":[]}
```

型注釈の対照は `bind p <- Opt.None` を `bind p: Opt[Integer] <- Opt.None` に替えただけである。直接返す対照は、`return block`・`b`・`end block` の3行を `return b` に替えたものである。後者は値の項を持つため、今回の自明な義務の省略条件には入らない。

処置後のdebugのライブラリを使う一時の読み取り用Rustプログラムでも、公開入口 `pipeline::check_path` の結果を確認した。`f` の出力の義務は1件で、`reason.kind = Return`、`to = Boolean`、`value = None`、`ctx = []`、判定は `Accepted { usage: [] }` だった。`from` の篩にある `ConstructorIs` の対象は `Var(Local(...))` であり、名前解決の表でその束縛は `p`、種類は `Local(BindVar)` だった。この補助プログラムは一時領域に置き、処理系の内部の関数や状態は変更していない。

したがって、単に記録の文脈が空になっただけでなく、基準が出す内部診断と終了状態が変わることを確認した。処置後の受理が言語仕様に反することや、Leanがこの入力を拒否することまでは確認していない。本レビューのF1と同様、内部診断を改善する判断を採るなら、性能だけの変更とは区別して扱う必要がある。

### 修正案と試験

義務自身の型・値が参照する局所も、省略できる条件に含める。最小の処置としては、確定した `from`・`to` から局所を集め、空でない義務では `always_kept_resolved` による文脈の省略をせず、`recorded_obligation_context` と `out_context_entries_checked` へ進めればよい。自明な義務は値の項が無いので、この位置では型からの収集で足りる。参照がある場合にも省略したいなら、常に残す節に加え、その参照から従来が残す束縛の閉包も検査する必要がある。

試験は、型検査入口から返る終了相当の成否・診断を対象とし、上の再現入力と型注釈の対照を既存の表に加える方法が適している。`kept_entry_state` だけを直接確認する試験では、義務自身の参照を呼び出し側が渡していない不足を捕まえられない。今回は依頼どおり試験を変更していない。

## F1の報告済み入力と対照

前回の `outer-refined.bnt` は、基準・処置後release・処置後debugの全てが終了3、同じ内部診断1件となった。`lambda(x)` を `lambda(x: Integer)` に替えた対照は、全て終了0、診断無しである。標準出力も含め、入力ごとに両版の全文が一致した。したがって、報告済みのラムダ引数の経路は処置できている。

`kept_entry_state` は、ラムダ引数のように必ず残る `Binding` の未確定の型を `Unresolved` とする。`always_kept_resolved` は `Some(false)` を返し、呼び出し側は基準と同じ文の内部診断を出して記録を飛ばす。この流れが前回の再現入力の結果を戻している。

## 条件ごとの検査と記録

C1以外の追加所見は無い。以下をコードで確認した。

- `kept_entry_state` の一節に対する規則は従来と一致する。`Binding` は `unresolved_type`、`Arg` は同じ検査と `defaultable_slot_core` の例外を使い、確定後の型から局所を集める。局所を含む事実は `Local` として従来へ戻す。ここでは局所が実際に文脈内に在るかを決めず、常に残す節の性質だけを判定している。
- `Unresolved` に先に達した場合、その節は従来も必ず残るため、従来も文脈の収集で `None` となる。逆に `Local` に先に達した場合は従来の処理へ戻り、残す束縛の閉包と未確定の型を再検査する。節の順序によって、基準がE0474を出す前に内部診断へ変えてしまう経路は見つからなかった。従来も型の確定検査が文脈外の局所の除去より先である。
- 義務自身からの局所の参照が空で、調べた節が全て `Plain` の場合、従来の収集でも `BindVar` は追加されない。その範囲では型が確定し、変換する節にも局所が無いので、`out_context_entries_checked` が文脈外の局所を理由にE0474を出すことはない。C1はこの前提を呼び出し側が確認していない問題である。
- `Local` 等で従来へ戻った場合は、同じ `recorded_obligation_context` と `out_context_entries_checked` によって記録を作り、失敗なら同じ診断と `continue` を使う。文脈を省けた場合の空の記録は、今回の性能対策が意図した変更として扱った。未確定の型で失敗した場合は記録を追加しない。
- 義務と結果の番号は同じ反復で作って追加する。C1では基準が飛ばす義務を処置後が記録するため、記録数は不変ではないが、義務と結果の番号の組を取り違える差分ではない。

## `kept_states` の再利用

所見は無い。`kept_states` は、この本体の前処理が終わってから、義務の反復の直前に作る。呼び出し結果の閉鎖、枝と腕の事実の確定、リストの要素の具体化、スロットと束縛の値の関係の追加、合流の義務の展開は全てその前に終わる。

義務の反復中は、値の文脈の節と `Solver` を変更する処理は見つからなかった。`zonk`・`finalize`・型の確定判定・文脈の作成は共有参照で読み、局所の除去は複製した義務と型を変更する。判定は複製した `RefineOutcome` を使う。変更するのは、その義務の `present`、診断、断った呼び出しの報告済み集合、出力を追加する局所の列などである。

キャッシュの鍵は節の番号であり、値は節自身の型・述語の性質だけである。義務ごとの参照集合や、その節がどの文脈で使われたかを `Plain`・`Local`・`Unresolved` の判定へ混ぜていない。このため、一度調べた節の判定を同じ反復中に再利用すること自体は妥当である。C1は古いキャッシュを使う問題ではない。

## 実行した検査と確認範囲

基準は本レビュー時に指定ハッシュから `git archive` で展開した一時ソースを使い、`context.rs` が基準のファイルと同一であることを再確認してビルドした。処置後はHEADが対象コミットで、追跡対象に差分が無いことを確認してビルドした。以下の `<repo>` はリポジトリ、`<tmp>` は一時領域を表す。各コマンドは `rtk` 経由で実行した。

```sh
cargo build --offline --release -p benitoite --bin benitoite \
  --manifest-path <tmp>/rv-r10b38c4b-perf-base/Cargo.toml \
  --target-dir <repo>/target/r10b38c4/base/target
cargo build --offline --release -p benitoite --bin benitoite
cargo build --offline -p benitoite --bin benitoite
cargo test --offline -p benitoite --lib typeck::
```

全て終了0だった。型検査の試験は519件成功・2件ignore・1,452件除外である。通常の判定、局所とスロットの閉包、未確定の型引数、記録と結果の対応を含む既存試験は通るが、C1の入力の差は検出していない。

CLIでは28入力について終了状態・標準出力・標準エラーの全文を比較した。前回の14入力に、通常の束縛・型注釈・型引数が未確定のリストとdata・判定関数・ブロック経由の返却と対照を加えた。基準と処置後の差はC1の1入力だけであり、残り27入力は一致した。処置後releaseとdebugは28入力全てで一致した。

```sh
<repo>/target/r10b38c4/base/target/release/benitoite check --diagnostics=json <tmp>/rv-r10b38c4b-perf-confirm/block-tester-return.bnt
<repo>/target/release/benitoite check --diagnostics=json <tmp>/rv-r10b38c4b-perf-confirm/block-tester-return.bnt
<repo>/target/debug/benitoite check --diagnostics=json <tmp>/rv-r10b38c4b-perf-confirm/block-tester-return.bnt
```

処置の説明にある2,678入力の再比較、HTTPの試験、goldenの `network/`、work全件、clippy、全体のLean比較、性能測定は実行していない。C1以外に、処置で新しく入った受理・拒否・診断の変化は今回の範囲では見つからなかった。ソースの変更を伴わない処置の確認として、報告書の作成後にRustの作業末の検査を重ねてはいない。
