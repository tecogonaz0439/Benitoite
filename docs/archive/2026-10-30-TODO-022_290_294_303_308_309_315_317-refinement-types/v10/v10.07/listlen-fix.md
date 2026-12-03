# V10.07 リストの値の長さを `listValueLength` の葉で示す

設計者の決定（2026-12-01、調査の推す案 c2「Rust の証明器の探索に `listValueLength` の葉を加える。Lean は変えない」で今直す）に従い、リストのリテラルの長さの義務を、処理系の型検査と応答器が同じ探索で、Lean の核が再検査する登録済みの補題の葉で示すようにした。Lean の定義・定理・交換の形式は変えていない。

- ブランチ: `m014/v10-listlen`（起点 `2d004a7bee5f9bc55952fdffe653cbca2da01c35`。篩の参照の直しの枝の上に積む）
- 実装のコミット: `049d6c2c5`（本体・応答器・テスト・o069 の期待・台帳の指紋・02-05 と 07-04 の両版）

## 不一致と原因

[readable-fix.md](readable-fix.md) の「残る課題」の前からの違いを調べた。次の形を、処理系の `check` は受理し、`formal-check`（処理系の検査・書き出し、Lean の `surfaceCheck`、処理系の応答器、Lean の再検査）では Lean の実入口が拒否した。

- `NonEmptyList.head([seed])`
- 依存する結果の篩を `same(xs: [seed])` で開いた事実を、後の義務で使う形
- `0 < List.length(a)`・`List.length(a) <= 2` の篩の引数への `[seed]`・`[seed, seed]`
- `List.at(xs: [seed, other], i: 1)`
- 束縛の注釈 `List[T]{v | 0 < List.length(v)}`・結果型の篩への `[seed]`
- 括弧付きのリテラル、値と変数が混ざった要素、変数との和 `k < List.length(xs) + k`
- `List.length(ys) = List.length(xs)` の右辺への `[seed, seed]`
- `String.fromCharacters` の結果の篩（`['a', 'b', 'c']`・`[c, c]`）

要素の型（Integer・String・型パラメータ）は結果に関係しなかった。Lean の交換は、応答 6 件がすべて `unsupported/UnsupportedKey`（一件は `unproved`）になり、`no progress` で終端の拒否になった。

原因は次の二つの組み合わせである。

1. 処理系の型検査（`typeck::refine_query` の `with_list_value_lengths`）は、問い合わせの項に現れるリストの値ごとに `List.length(listValue slots) = n` を前提へ加えていた。この仕組みは R40.15（`706810b4b`）で入った。
2. Lean の照会（`assumptions Γ Φ a`）は、この事実を前提に含まない。Lean の規則は同じ事実を登録済みの補題 `listValueLength` の葉（`Refutation.builtin`、`listValueLength_sound_at`）として導けるが、実入口の内部の探索はこの葉を作らない。処理系の応答器も、R50.17a（`f4e1e9bce`）で加えた三つの形（目標がちょうど `L(listValue s) = |s|`、Bytes の長さの書き換え、同じ向きの前提が一つの不等式）しか答えなかった。

規則の上では処理系の受理は Lean の規則の範囲内である（設計書 01-12 の登録表の `listValueLength` の行、02-05 の旧版の「the same fact as registered `listValueLength`」）。食い違いは、Lean の実入口へ証明書を渡す側の探索が狭かったことにある。全比較の入力（golden 938 件・生成 1000 件・固定の入力）には、変数の要素のリテラルや上の目標の形が無かったので、全比較は見逃した（生成の入力は篩型を作らない。golden で長さの事実が生じるのは o069 の拒否の 1 件だけだった）。

## 直し

- `proof/certificate.rs` の `BuiltinLemma` に `ListValueLength` を加えた（Rust が出力・検査する構成子は 15）。`builtin::schema::candidates` は Lean の `BuiltinSchema.candidates .listValueLength [.listValue slots]` と同じく `List.length(listValue slots) = slots.length` の一候補を作り、引数が一つのリストの値でなければ空を返す。生の検査（`builtin::check_raw`）は Lean の一般の腕と同じく参照を空に限り、候補との構造の一致で照合する。交換の証明書には `"listValueLength"` と書く。
- 探索（`proof/search/atoms.rs`）は、枝の線形の事実の鍵に空でないリストの値の長さ `List.length(listValue slots)` があると、契機 `ListValueLength` から葉を加える。空のリストの値は従来どおり長さ 0 の閉じた葉を使う。どちらも同じ鍵の非負性の葉より先に試す。葉を加えた後は算術をやり直す、既存の葉と同じ手順である。
- `typeck::refine_query` から `with_list_value_lengths` を外した。型検査と応答器は同じ `proof::decide` の探索で証明書を作る。
- 応答器の長さの特別な探索（`tests/desugar_export/proof_query_lengths.rs`）を外した。R50.17a の三つの形も、探索が加える葉で示せる（下の表の `closed-binding`・`bytes-from-list`・`contravariant-bound`）。外したことで受理が狭まった形は無かった。

## 一致の表

直した版（`049d6c2c5`）の `check` と `formal-check --lean-bin formal/.lake/build/bin/surfaceCheck` の結果である。Lean はこの枝の版でビルドした（`lake build`、2759 件、`sorry` なし、210 秒）。Lean が受理した入力の応答は、すべて `proved` で、Lean の再検査が採用した。

| 形 | 要素の型 | 直す前 Rust / Lean | 直した版 Rust / Lean |
|---|---|---|---|
| a `NonEmptyList.head([seed])` | Integer・String・U | 受理 / **拒否** | 受理 / 受理 |
| a4 `NonEmptyList.head([1])` | 閉じた値 | 受理 / 受理 | 受理 / 受理 |
| b 依存する結果 `same(xs: [seed])` の後 `needOne(acc: ys)` | Integer・String・U | 受理 / **拒否** | 受理 / 受理 |
| c `needOne(acc: [seed])`（`L = 1`） | Integer・String・U | 受理 / 受理 | 受理 / 受理 |
| d `0 < L(a)` に `[seed]` | Integer・String・U | 受理 / **拒否** | 受理 / 受理 |
| e `L(a) <= 2` に `[seed, seed]` | Integer・String・U | 受理 / **拒否** | 受理 / 受理 |
| f `List.at(xs: [seed, other], i: 1)` | Integer・String・U | 受理 / **拒否** | 受理 / 受理 |
| f2 `List.at(xs: [10, 20], i: 1)` | 閉じた値 | 受理 / 受理 | 受理 / 受理 |
| g 束縛の注釈 `0 < L(v)` に `[seed]` | Integer・String・U | 受理 / **拒否** | 受理 / 受理 |
| h 束縛の注釈 `L(v) = 1` に `[seed]` | Integer・String・U | 受理 / 受理 | 受理 / 受理 |
| i `needSame(xs: [s, s], ys: [s, s])` | Integer・String・U | 受理 / 受理 | 受理 / 受理 |
| p1 括弧付き `([seed])` を `0 < L` へ | Integer | 受理 / **拒否** | 受理 / 受理 |
| m1 `[seed, 1]` を `0 < L` へ | Integer | 受理 / **拒否** | 受理 / 受理 |
| l1 `k < L(xs) + k` に `[1, 2]` | Integer | 受理 / **拒否** | 受理 / 受理 |
| g1 `L(ys) = L(xs)` に `[seed, seed]` | Integer | 受理 / **拒否** | 受理 / 受理 |
| v1 結果型 `0 < L(v)` へ `return [seed]` | Integer | 受理 / **拒否** | 受理 / 受理 |
| v2 結果型 `L(v) = 1` へ `return [seed]` | Integer | 受理 / 受理 | 受理 / 受理 |
| `String.fromCharacters(cs: ['a', 'b', 'c'])` を `characterCount = 3` へ | Character | 受理 / **拒否** | 受理 / 受理 |
| `String.fromCharacters(cs: [c, c])` を `characterCount = 2` へ | Character | 受理 / **拒否** | 受理 / 受理 |
| 文字列のリテラルの `0 < characterCount` | ― | 受理 / 受理 | 受理 / 受理 |
| 閉じた `[1, 2]` を `0 < L` へ | 閉じた値 | 受理 / 受理 | 受理 / 受理 |
| 長さを越える主張（`L = 0` に `[seed]`、`2 < L` に `[s, s]`、`List.at(…, i: 2)`、注釈 `L = 2` に `[seed]`、依存する結果の `L = 1` に `[s, s]`） | Integer・U | E0474 / 走らず | E0474 / 走らず |
| 入れ子 `[[seed]]`・pipe `[seed] \|> head`・record の欄 `Box(items: [seed])`・文字列と変数の和 | Integer | E0474 / 走らず | E0474 / 走らず |

「走らず」は、処理系が拒否したので `formal-check` が Lean を起動しなかったことを表す。直す前の列は調査（同じ日、`b777e6b64` の処理系と Lean）の結果である。直した版では Rust だけが受理する形は残らなかった。最後の行の形は Rust のほうが狭い（リストの値として扱わない）ので P1 に反しない。

## 期待と固定値の変更

- `testdata/types/refinement-o069-standard-signature.diag.json`: E0474・位置・反例は変わらず、「known facts」の注記から `List.length([0, 1]) = 2` が消えた。この事実は外した `with_list_value_lengths` が前提に加えていたものであり、ほかの変化は無い（直す前の版で同じ入力の注記にこの事実だけが余分に出ることを、golden の差分で確かめた）。
- `scripts/check/fixtures/formal-surface-expectations.json`: o069 の行の証拠の `.diag.json` の `bytes`（644 から 617）と `sha256`（`98bd262b…` から `51a6df74…`）だけを直した。指紋（`bytes`・`sha256`）を除いた全行・全欄が直す前と一致することを照合した。判定・承認の欄は変えていない。
- `tests/fixtures/formal-check/list-length-premise.json`: 照会は前の固定値と同じである。応答の証明書を、`entry-acceptance/contravariant-paren-head-counterpart.bnt` を直した版の `formal-check` に通して Lean が採用した応答（`listValueLength` の葉を含む探索の証明書）に取り直した。元の作業場所の `queries-0/queries.json`（6,122 バイト、SHA-256 `9bf489917aa27aaec1a111b6a3598c554b6cbc57ef5626805c8ca00d24530e85`）と `answers-1.json`（829,511 バイト、`ef7c69ccfed48d557121589127f017d7d61768a77a57b39828986062cacbf41d`）から写した。取り直しは、`--lean-bin` に、本物の `surfaceCheck` を実行した後に作業場所を写す包みの台本を渡して行った。
- `exchange-manifest.json`・`routing-manifest.json`: 変わらない（o069 の行は診断の本文を含まない）。

## テスト

作成時の関門（スキル `test-audit`）の答えは次のとおりである。

| テスト | 守る契約 | 捕まえる退行 | 既存のテストで捕まらない理由 |
|---|---|---|---|
| `proof::builtin` の `list_value_length_follows_lean_examples` | `listValueLength` の候補と生の検査が Lean の BuiltinLogicExamples と同じ表で受理・拒否する | 長さ・引数・参照・向き・Set の値の葉を受理する | 補題を足す前の表に、この補題の行が無い |
| `proof::search` の `list_value_length_leaf_closes_literal_lengths` | 前提に事実を足さずに、探索が葉で長さの義務を閉じ、検査器が受理する。偽の主張は閉じない | 葉が足されず、型検査が別の経路の事実に頼る | 型検査の表（`refinement_domains`）は直す前も前提の事実で通っていた |
| 応答器の `collection_literal_length_exchange` の行 | R50.17a の形と、`0 <`・上限・等しいリストを通す長さの照会に、葉を含む証明書で答える | 応答器が探索の葉を使わない | 前の行は特別な探索の証明書の形を固定していた |
| `formal/tests/test_list_value_length.py` | 上の表の代表 16 入力（受理 13、拒否 3）で、処理系の受理と Lean の実入口の受理が一致する | Rust だけが受理する形の再発（P1） | Lean を走らせる既存の試験の入力にこの形が無い |

新しい台本は全比較の段には繋いでいない。実行には `formal-exchange` の機能の `benitoite` と、同じ版の `surfaceCheck` を渡す。直す前の処理系（調査の版）ではこの台本の受理の 13 入力のうち 9 入力が Lean の拒否になることを、調査の表で確かめている（`length-equal` と R50.17a の三つの形は直す前も一致していた）。

## 全比較の入力（golden）に足す場合

足していない。足す場合は次が要る。

- 受理の入力（上の表の a・b・d・e・f・g・p1・m1・l1・g1・v1・`String.fromCharacters` の二つ）: `exchange-manifest.json` の `programs` の行（`group` は golden、`name`、`excluded` は空、`definitions`・`scopes`・`coverage`・`implementations`・`surfaceChecks` は全件の書き出しで求める）と、`routing-manifest.json` の行（`version` 21、`scopes`・`coverage`）。期待台帳の行は要らない（両側の受理は `matched` に数える）。
- 拒否の入力（長さを越える主張の五つ）: 上に加え、期待台帳に o069 と同じ形の行（`comparison` は `excluded`、`rust` は `rejected`・`E0474`・`location` は篩を満たさない引数の範囲、`lean` は `notRun`、`reason` は `rustDiagnostic`、`evidence` は `.diag.json` と `.mode` の `bytes`・`sha256`、`approval` は設計者の日付と判断）。台帳の行の追加は設計者の承認を要する。

## 検査

すべて mpgz690edgew で、作業木 `<home>/src/benitoite-m014/v10bug` をこの枝に切り替えて行った。

| 検査 | コマンド | 終了 | 時間 |
|---|---|---|---|
| Lean の既定のビルド | `(cd formal && lake build)`（`-M 12288` は lakefile） | 0（2759 件、`sorry` なし） | 210 秒（`b777e6b64` の `.lake` から） |
| 作業末 | `scripts/check.sh --level work --base 2d004a7bee5f9bc55952fdffe653cbca2da01c35 --test refinement_domains --test golden --test spec_examples --test cli_process`（dry-run の後） | 0 | 408 秒 |
| 応答器の試験 | `CARGO_TARGET_DIR=target/formal-exchange cargo test -p benitoite --features formal-exchange --example answer_proof_queries` | 0（20 件） | 8 秒 |
| `formal-exchange` の clippy | `CARGO_TARGET_DIR=target/formal-exchange cargo clippy -p benitoite --features formal-exchange --all-targets -- -D warnings` | 0 | 51 秒 |
| `formal-check` の試験 | `cargo test -p benitoite --features formal-exchange --test cli_process formal_check::` | 0（4 件） | 13 秒 |
| 証明書の走査 | `python3 -B formal/tests/test_certificate_scan.py` | 0 | 13 秒 |
| 再検査 | `python3 -B formal/tests/test_proof_recheck.py formal/.lake/build/bin/surfaceCheck` | 0 | 38 秒 |
| 欄の射影 | `python3 -B formal/tests/test_record_projection.py formal/.lake/build/bin/surfaceCheck target/formal-exchange/debug/examples/answer_proof_queries` | 0 | 5 秒 |
| 長さの一致 | `python3 -B formal/tests/test_list_value_length.py target/formal-exchange/debug/benitoite formal/.lake/build/bin/surfaceCheck` | 0（両側の受理 13、Rust の拒否 3） | 30 秒 |
| 照会の交換の Lean の試験 | `(cd formal && lake env lean -M 12288 tests/CertificateScan.lean)` | 0 | 3 秒 |

作業末は fmt・clippy・lib 全件（2215 件）・名指しの四つの統合試験（refinement_domains 81 件、golden 2 件、spec_examples 7 件、cli_process 78 件）・ソースの規則・Skill の生成物・仕様の集計・見出しの参照（6033 件）・方針の自己検査（44 件）・Lean の既定のビルドを選んだ。作業の途中で、fmt の折り返し一行を直した後に作業末を一度走らせた。

## レビューの処置（RV-V10.07-listlen）

処置の詳細は [処置の記録](../../reviews/RV-V10.07-listlen-handling.md) にある。この節は、上の記述を改めた点だけをまとめる。

- 判定器 `proof::decide` は、入力の検査の後、閉じた評価・前提の正規化・探索の前に、目標が `listValueLength` の候補そのものなら葉一枚の証明書を作る（独立の検査器は通す）。
- 上限の扱い: 前の応答器が同じ上限で証明した照会でも、同じ上限での成功は保たない。前の応答器は特別な探索の 16 操作で答えて Rust の検査器を通さなかったが、共有の判定器は葉を必ず独立の検査器に通す。前提なし・sort `[null]`・`L(listValue [var 0]) = 1` の照会は 58 操作を要し、上限 20・57 では止まる。比較の上限は本番の上限の 10 倍である。
- 使用数の増分は照会の形で決まる。照合まで進んで形が違う照会は形を見る一歩の 1、リストの値の長さの等号で右辺の数が違う照会は長さの比較を加えた 2 だけ増える。照合の前に止まる照会は増えず、形が一致する照会は判定の経路そのものが変わる。golden の e0481 の使用数の注記（6202 → 6203、二箇所。目標が `v = 0` なので増分は 1）と期待台帳の指紋を直した。
- 目録を変えたので、期待台帳の全行の全証拠の指紋を今のファイルと照合して直した（[ledger-evidence-check.py](ledger-evidence-check.py)。処置の記録の「処置の確認への処置」）。
- 受理の 13 形を golden に足し、書き出しの固定の目録と表層のバッチの固定件数を合わせた（golden 938 → 951）。上の「全比較の入力（golden）に足す場合」の受理の入力の項は、この処置で行った。

## 残る課題

- 全比較（`check-formal.sh`）は走らせていない。応答器の答えが変わったので、表層の入力の前回の応答の再利用（07-03 の「応答器で照会に答え直し、保存した応答とバイト単位で一致すること」）は成り立たない。次の全比較は表層の入力を答え直す必要がある。長さの義務を含む照会の証明書と操作数が変わる（例: `contravariant-paren-head-counterpart` の照会 0 は、前の特別な形の証明書から探索の証明書になり、操作数は 3,043）。
- `formal/tests/test_list_value_length.py` は全比較の段に繋いでいない。受理の 13 形は golden として全比較の表層の比較に入る。
