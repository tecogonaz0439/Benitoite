# R40.24 の実装結果

2026-11-20。基準 B_WORK は `1faddf02a180e361ae36f99d06fd48701acd78da`、ブランチは `m014/r40.d` である。コマンドの作業ディレクトリは `<repo>` である。git の書き込み操作は行っていない。`private/AGENTS.md` は存在しなかった。

AGENTS.md の実装・再帰・テストの規約、test-audit・rtk・japanese-tech-writing の各 SKILL.md、07-03「テストの設計の原則」、00-01、units.md の共通指示と R40.24、detail.md 第2.3・2.4・7.2節、signatures.md 第2.6節、checks.md 第10節、judgments.md 冒頭の判断、先行する R40.05a・.05b・.20・.21・.22・.23 の結果、derive の README と既存の試験入力を確認した。R40.24 の依頼文の写しと units.md の該当節に食い違いはない。work を取りまとめへ委ねる補足を優先した。

## 変更したファイル

| ファイル | 変更と理由 |
|---|---|
| `tools/derive/examples/Bounded.bnt` | 新規。Sample の区間・長さ・文字数を持つ欄について JSON と Property を生成した。前の欄を参照する Span と篩付きの別名 Window について JSON だけを生成した。通常の CLI から実行できる例の試験を4件置いた。 |
| `tools/derive/examples/derive.json` | Sample の JSON/Property と Window の JSON の2対象を追加した。関係を持つ Window には Property・Show・Order を要求していない。 |
| `tools/derive/examples/derive.generated.json` | 認証付きの preview/review/apply で旧記録を移行し、2対象を追加した。手では編集していない。 |
| `tools/derive/README.md` | 例の検査コマンドに Bounded の check/test を追加し、欄の条件・別名の条件・生成の範囲と例の分離を説明した。 |
| `r40/r40.24/results.md` | 本記録。 |

指定外の追随変更はない。People.bnt と Address.bnt は生成本文を含む全バイトが B_WORK と同一である。処理系・標準のソース・生成器・既存の試験と期待・署名の定義には変更がない。Rust の本番の再帰関数に変更はない。

## test-audit の四つの問い

1. そのテストは、どの観察可能な振る舞い、不変条件、独立した契約を守るのか。

チェックインした例が実際の設定と生成記録から再生成でき、生成した JSON の往復と Property の接続を通常の CLI で実行できることを確かめる。size=0 で長さの下限が保たれること、依存する欄と別名の全体条件が違反したときに指定の経路で拒否することも例として示す。

2. どんな現実的な退行（regression）があれば、そのテストは失敗するのか。

生成記録とチェックインした生成本文の不一致、必要な import の欠落、生成器と縮小器の誤った接続、size による最小長の切捨て、依存する欄の条件の脱落、別名の条件の脱落、エラーの経路の誤りで失敗する。

3. 既存のテストがその失敗を捕まえないのはなぜか。一つの契約には、最も適した境界（下の「持ち主の境界」）に主となるテストを一つ置く。別の層にテストを足すのは、その層に固有の危険（持ち主のテストでは届かない失敗）があるときに限る。似たテストを足す代わりに、表の形のテスト（パラメータを並べたテスト）に行を足すか、共有の準備の処理を使う。重複した準備の処理は、同じ変更の中でまとめる。

生成規則そのものの主な試験は既存の test_derive.py と property_library.rs にある。今回はその行を重ねて増やさず、R40.24 で指定された、配布する例とその永続記録の整合を実 CLI で確認する。People/Address には篩付きの欄がないため、Bounded の実ファイルと設定の誤りには届かない。Window の成功と拒否の例は同じ decoder と windowJson を共用する。

4. 本番のコードが必要としない差し込み口（公開の範囲の拡大、フラグ、ラッパー、注入のための引数）を要するか。要するなら、テストを本当の境界へ移す。

不要である。既存の生成器、公開の標準関数、通常の CLI・型検査・VM を使う。処理系に試験専用の公開 API やフラグは追加していない。

追加した例の List と String の最大長は3であり、深い入れ子・長いリストの試験ではない。Bounded の4件を合わせた実 CLI の実行時間は0.406秒であり、長い試験には分類しない。gc-stress 用の大きさの切替えを要する試験は追加していない。

## P1 と期待の根拠

この単位は通常の本体の例と生成記録の移行であり、受理の規則を広げていない。新しい生成器・縮小器の定義や精密な契約を追加していない。今回の具体的な Bounded の入力と同じ Lean の #guard はなく、Lean の実行でこの本体を照合したとは数えない。Property の新しい関数は先行単位のとおり Lean の合成表の外である。

読み取りで `formal/Benitoite/Release/Refinement/Surface/CheckAccept.lean` の `checkProgramAccepted` が `checkProgram` と `acceptProgram` の両方を要求することを確認した。`StandardModelSignatures.lean` の p392 の provider は `checkProvider`、signature は `RefinementCheck.signature` である。`checkProvider` は `PublicNames.checkName` に同じ署名と `RefinementCheck.delta` を対応させる。`PublicNames.checkAdmits` は基の型へ篩を付けた目標型を要求し、`RefinementCheck.run` は core の一致と `accepts = true` の両方がある場合だけ Ok を返す。

Window の正常・欄0・欄1・全体の失敗の期待は、先行 R40.21 と同じ `StandardDecodeBodies.checksBody` の `successful`・`errorReturn 0/1/2` の順と Codec の公開の経路から定めた。各行のコメントに Lean の定義名を書いた。`low=-1, high=-2` は low、`low=5, high=3` は high、`low=0, high=11` は別名だけの違反として root の Error を要求する。成功の `low=0, high=3` と同じ decoder を使い、成功を Option.None として区別する。失敗を空の経路へ置き換えて通す形はない。checks.md 第10節に R40.24 固有の追加行はない。

## 認証付きの移行

先に `cargo build -p benitoite --all-targets` で reader と CLI を含む対象をビルドした。旧記録のまま check を実行し、移行が必要として拒否されることを確認した。

```text
python3 -B tools/derive/derive.py check --root tools/derive/examples --config tools/derive/examples/derive.json
derive.migration_required: preview, review, and apply a version 3 record
exit: 1
```

新規の `<review>` ディレクトリへ preview し、changes.diff と generated.json と manifest の migration を読んでから、その manifest の SHA-256 を指定して apply した。`<review>` は一時のレビュー出力のディレクトリを表す。以下は実行した引数中の手元のパスだけを置き換えた表記である。

```text
python3 -B tools/derive/derive.py preview --root tools/derive/examples --config tools/derive/examples/derive.json --out <review>
<review>/manifest.json
SHA-256: 4dbdb8bdf7bfab8888d295438b765e2df86e78a8609be2cc6419a5fec07197ed
exit: 0; elapsed: 2.024s

python3 -B tools/derive/derive.py apply --root tools/derive/examples --config tools/derive/examples/derive.json --manifest <review>/manifest.json --manifest-sha256 4dbdb8bdf7bfab8888d295438b765e2df86e78a8609be2cc6419a5fec07197ed
applied 1 source file(s)
exit: 0; elapsed: 0.916s
```

manifest の migration は旧記録全体を `previousRecord` に保ち、`semanticHashesComparable: false` とする。旧版の意味のハッシュを新版の承認へ流用していない。移行前は envelope 3・inventory 4・hash 4・generator `3.1.0-syntax-batch5`、移行後は envelope 3・inventory 5・hash 5・generator `3.2.0-refinement` である。Property の template revision は4、libraryVersion は `2.0.0` である。

| 証拠 | バイト数 | SHA-256 |
|---|---:|---|
| 確認して適用した manifest | 191094 | `4dbdb8bdf7bfab8888d295438b765e2df86e78a8609be2cc6419a5fec07197ed` |
| 移行前の永続記録（manifest の recordBeforeSha256） | — | `76566fad1159c6e8155ddc96fabfda1bb674ff9ede0f7ebfb15f0317274e0726` |
| 適用後の永続記録 | 82104 | `6a6a76998ff1e3f5586023ce970dbb43f866b104f011ea8ccdceea115d7c0005` |
| apply の receipt | 1647 | `86138cfedd419930cd26dd8a66e10db2a7bb5e801587df18eeb1a4e0a4037c6a` |

receipt の `manifest_sha256` と `recordSha256` は上の manifest と適用後の記録に一致し、manifest の `recordAfter` と実際の記録の JSON も一致した。大きな manifest の生の内容はここへ写さず、大きさとハッシュを残す。保管する生成物と設定は examples 内の実ファイルである。

| target | 生成本文の outputSha256 |
|---|---|
| People.Person（旧記録と同じ） | `32fee87c0a4da559e3625fdacc7eca130e5c1d3d10e247a9433d78fe5b8a73d1` |
| Address.Address（旧記録と同じ） | `7110aec2b719649b9aab577c42da9ed1d721143b55a78df05b5b40ea2bceff3b` |
| Bounded.Sample | `abc420c8fc98f0d5f2316c50e8f9694790a6778ae6daa94f93ccb552c911d653` |
| Bounded.Window | `4ffc4f3bfa8a2a9699280f79358ff5c909fdb930388c189ddbd2534a9a2662b4` |

preview の source diff は Bounded.bnt だけである。People.bnt と Address.bnt の全体も git show の B_WORK とバイト比較した。SHA-256 はそれぞれ `88aa1cf97c4e2a12da4c3206af49e8e39ae99c08c1cc7dc338c06f194b74fb90` と `b003b5e8c5a4855a1dbe4a91f3d22d64e4365fd67bfc8a7b206ea8ca3a4837ed` である。

## 完了条件の確認

以下は適用後の実ファイルで実行した結果である。CLI はビルドした `target/debug/benitoite` を使った。

| 項目 | 実行したコマンド | 出力の行・終了状態 |
|---|---|---|
| 生成記録と本文の一致 | `python3 -B tools/derive/derive.py check --root tools/derive/examples --config tools/derive/examples/derive.json` | `generated regions and records match`、終了0、0.511秒 |
| People の型検査 | `target/debug/benitoite check tools/derive/examples/People.bnt` | 診断出力なし、終了0、0.300秒 |
| People の実行 | `target/debug/benitoite test tools/derive/examples/People.bnt` | `test result: ok. 2 passed; 0 failed`、終了0、0.447秒 |
| Bounded の型検査 | `target/debug/benitoite check tools/derive/examples/Bounded.bnt` | 診断出力なし、終了0、0.332秒 |
| Bounded の実行 | `target/debug/benitoite test tools/derive/examples/Bounded.bnt` | `test result: ok. 4 passed; 0 failed`、終了0、0.406秒 |
| 交換の書き出し全件 | `cargo test -p benitoite --test desugar_export` | `test result: ok. 68 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 22.41s`、終了0 |
| 既存の例の交換の完全名 | `cargo test -p benitoite --test desugar_export -- --exact named::export_generated_record_property` | `test named::export_generated_record_property ... ok`、`test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 68 filtered out; finished in 0.94s`、終了0 |

Bounded の出力は次のとおりである。

```text
test tools/derive/examples/Bounded.bnt: generatedRoundtrip ... ok
test tools/derive/examples/Bounded.bnt: minimumSizes ... ok
test tools/derive/examples/Bounded.bnt: windowRoundtrip ... ok
test tools/derive/examples/Bounded.bnt: windowRejectsConditions ... ok

test result: ok. 4 passed; 0 failed
```

交換全件の既存の除外1件は `export_desugar_corpus`（`formal: scripts/check-formal.sh が走らせる`）である。除外を追加・変更していない。存在の確認と成功の確認を分け、先に次を実行した。

```text
cargo test -p benitoite --test desugar_export -- --list
named::export_generated_record_property: test
named::export_refined_stdlib_header_and_builtin: test
export_refinement_predicates_match_lean_json: test
69 tests, 0 benchmarks
exit: 0

cargo test -p benitoite --lib -- --list
2154 tests, 0 benchmarks
exit: 0
```

`named::export_generated_record_property` が実際の People.bnt と標準のソースから出した stdlib の宣言48件を読み、`Property.integer` の引数 `low, high` と戻り値 `Result[Gen[Integer{self | low <= self and self <= high}], String]` を確認した。内側の refined の出力は次であり、署名の順から定めた期待との JSON 構造の比較も成功した。自己を0、high を1、low を2とする de Bruijn の添字を保つ。篩型の `base/predicate` と `and/le/var/index` は R40.34・.35a の形式のままである。

```json
{"base":{"base":{"name":"Integer"}},"predicate":{"and":{"left":{"le":{"left":{"var":{"index":2}},"right":{"var":{"index":0}}}},"right":{"le":{"left":{"var":{"index":0}},"right":{"var":{"index":1}}}}}}}
```

```text
Property.integer header: low <= self and self <= high; indices 2, 0, 1: match
stdlib functions: 48
```

全件の出力には `named::export_refined_stdlib_header_and_builtin ... ok` と `export_refinement_predicates_match_lean_json ... ok` もある。交換の試験入力から篩を落とした変更や、標準の写しを使う変更はない。

## 局所の検査

```text
cargo build -p benitoite --all-targets
Finished `dev` profile [unoptimized + debuginfo] target(s) in 1m 06s
exit: 0

cargo clippy -p benitoite --all-targets -- -D warnings
Finished `dev` profile [unoptimized + debuginfo] target(s) in 24.04s
exit: 0; elapsed: 24.160s

cargo fmt --all -- --check
exit: 0; elapsed: 12.459s
```

fmt の差分はなく、cargo fmt による書換えはしていない。preview/apply の間に実行ファイルを作り直すビルドは行っていない。各検査の上限は20分とし、その時間を超えたコマンドはない。

局所の検査の最後に lib 全件を一度実行した。

```text
cargo test -p benitoite --lib
running 2154 tests
test result: FAILED. 2115 passed; 6 failed; 33 ignored; 0 measured; 0 filtered out; finished in 115.52s
exit: 101; elapsed: 115.657s
```

全2,154件の内訳は成功2,115件・sandbox の既知の失敗6件・既存の除外33件である。終了101を全件成功とは数えない。失敗した完全名は以下であり、ソケット操作の `Operation not permitted (os error 1)` または `PermissionDenied, message: "Operation not permitted"` が出た。それ以外の失敗はない。

```text
runtime::io::http::tests::continue_waits_for_writable_before_reading_body_and_sends_once
runtime::io::http::tests::rejected_connection_closes_only_after_discard_limit
runtime::io::http::tests::rejected_connection_closes_when_peer_shuts_down_write
runtime::io::http::tests::rejected_connection_deadline_survives_registration_retry
runtime::io::http::tests::resume_finishes_pending_response_without_replacement_bytes
runtime::io::http::tests::stopping_an_exchange_with_a_pending_or_dispatched_release_closes_without_waiting
```

## 作業末の grep

共通の指示10のコマンドを実行した。

```sh
git diff 1faddf02a180e361ae36f99d06fd48701acd78da -- crates/benitoite/src crates/benitoite/examples | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b|=> true|unwrap_or|filter_map|continue;)'
```

出力0行、grep の終了1である。対象の Rust の本番のソースと examples に差分はないため、試験モジュールの外の該当行も0行である。事実・義務を落とす変更はない。

Bounded の生成する widen は基の型へ渡すが、縮小候補ごとの narrow の Refinement.check は維持する。生成器が基の型の値を受け取る箇所も Refinement.check を行い、Error を成功へ置換しない。既存の生成器が出す `Result.unwrapOr` は、全域の整数の生成器を構築する既存のテンプレートのままであり、今回手で挿入した処理ではない。篩付きの欄と別名の検査を省略していない。

## 計画からのずれと申し送り

計画からのずれ、指定外の追随変更、追加の設計判断待ちはない。People.bnt と Address.bnt には版の移行による本文の差もなかったため、生成記録だけが更新された。新しい生成領域は認証付きの apply で作り、生成本文・記録の手修正はしていない。

標準のソースを変えていないため、gen_skill と標準本体を確認する個別四件は対象外である。checks.md 第2節の work は取りまとめが実施する指定のため担当では未実施である。Lean のビルド・check-formal.sh・既存の形式化用の除外試験・golden の network の10入力・Python の生成器全件は実行していない。担当の途中の検査は単位の指定に限った。取りまとめのレビュー・work 検査・取り込みと受け入れの判断を残す。

本番の Rust/Python と既存の試験の行数の増減は0である。新しい Bounded.bnt は397行（管理領域の生成本文とマーカーが324行、手書きの宣言・例の試験などが73行）であり、README は13行追加、設定は22行追加、生成記録は710行追加・11行削除である。削除は記録の版などを新版へ更新する差分だけであり、試験の削除・新しい ignore・期待の緩和はない。

最後の `git diff --check` は出力なし・終了0だった。設定と生成記録の JSON の読込み、Bounded の管理領域の行数、記録のコードの囲みの対応も確認した。本記録に手元の絶対パスはない。

## 続き（R40.27 の後）

2026-11-20。担当は Claude（Opus 5.5 のサブエージェント、単位 R40.24b）。ブランチは `m014/r40.e`、基準 B_WORK は `ee5e425dc8f89c021b3c09c4169c4f948d5e0930` である。git の書き込み操作は行っていない。

R40.27 の記録（[../r40.27/results.md](../r40.27/results.md) 第5節）で、`tools/derive/test_derive.py` の `PropertyGeneration.test_json_and_property_two_modules_all_basic_types_and_containers` が本単位の変更で落ちると分かった。この試験は例の4ファイルを名前で決め打ちして写していたので、本単位が `derive.json` に加えた `Bounded.bnt` を写さず `No such file or directory` になった。また、写した記録が「版4の旧承認」であることを前提に `derive.migration_required` を期待していたが、本単位の認証付きの移行で例の記録は今の版（inventory・hash 5、generator `3.2.0-refinement`）になった。取りまとめの判断（2026-11-20）に従い、試験の期待を本単位の変更へ追随させた。受理と拒否の規則、`derive.py` などの本番のコード、例のファイルは変えていない。

### 試験の改め方

| 改めた点 | 前 | 後 |
|---|---|---|
| 写すソース | `People.bnt`・`Address.bnt` を決め打ち | 例の `derive.json` の `targets[].source` を読み、重複を除いて写す。設定と記録の2ファイルの名前は従来どおり |
| 保存した記録の扱い | 写した記録がそのまま旧承認であるとして `check` の拒否を期待 | 写した記録の `version`・`inventoryVersion`・`hashVersion`・`generatorVersion` が `derive` の今の定数と一致し、`check` を通ることを確かめる |
| 移行が要る記録 | 例の記録そのもの | 写した記録の版の欄だけを本単位の前の版（inventory・hash 4、generator `3.1.0-syntax-batch5`）に戻した記録を試験の中で書く。同じファイルの `test_older_inventory_record_requires_new_review_and_protects_old_body` の `inventory4` の行と同じ組である |
| 拒否と承認の検査 | `check` が `derive.migration_required` で拒否、preview の diff が空、apply が0件、再 `check` が通る | 左に加え、拒否の前後でファイルが変わらないこと、manifest の `migration.previousRecord` が戻した記録と一致し `semanticHashesComparable` が偽であることを確かめる |

本文と意味のハッシュが同じで版の欄だけが古い記録を拒否し、preview・review・apply を経て初めて照合を通すので、「旧い承認を新しい版の承認として使わない」という検査の意味は保たれる。移行の後の `check`・実 CLI の `check`/`test`・再 preview の diff が空で記録の `version` が3であることの確認は従来どおり残した。変更は `tools/derive/test_derive.py` の当該試験だけで、22行追加・3行削除である。試験の削除・ignore の追加・他の試験の期待の変更はない。

### 確認

`cargo build -p benitoite` で `target/debug/benitoite` を作り直した後（B_WORK の Rust の変更を取り込むための再ビルド。終了0）、次を実行した。

| コマンド | 終了 | 時間 | 出力の行 |
|---|---:|---:|---|
| `python3 -B tools/derive/test_derive.py` | 0 | 129秒 | `Ran 67 tests in 128.869s`、`OK` |
| `python3 -B tools/derive/derive.py check --root tools/derive/examples --config tools/derive/examples/derive.json` | 0 | 1秒未満 | `generated regions and records match` |
| `target/debug/benitoite check tools/derive/examples/People.bnt` | 0 | 1秒未満 | 出力なし |
| `target/debug/benitoite test tools/derive/examples/People.bnt` | 0 | 1秒未満 | `test result: ok. 2 passed; 0 failed` |
| `target/debug/benitoite check tools/derive/examples/Bounded.bnt` | 0 | 1秒未満 | 出力なし |
| `target/debug/benitoite test tools/derive/examples/Bounded.bnt` | 0 | 1秒未満 | `test result: ok. 4 passed; 0 failed` |

単独の実行（`python3 -B tools/derive/test_derive.py -v PropertyGeneration.test_json_and_property_two_modules_all_basic_types_and_containers`）も `Ran 1 test`、`OK` だった。work の検査は取りまとめに委ねる。
