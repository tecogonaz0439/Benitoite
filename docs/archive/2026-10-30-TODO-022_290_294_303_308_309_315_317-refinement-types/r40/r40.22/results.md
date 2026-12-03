# R40.22 の実装結果

2026-11-20。基準 B_WORK は `3300d518441daf8578b12038ea77bad56772ab72`、ブランチは `m014/r40.d` である。コマンドの作業ディレクトリは `<repo>` である。git の書き込み操作は行っていない。

初回の停止時点の記録を以下に残す。2026-11-20 の続きの依頼による変更と検査は、末尾の「続き1」を正とする。

## 停止した理由

依頼の取りまとめの補足は、「受理の規則・公開の API・既存の試験の期待を変える必要が出たら止めて報告する」と指定している。R40.22 の単純区間の生成を実装するには、`tools/derive/test_derive.py` の `Management.test_property_refined_target_refusal_precedes_generation_and_leaves_files` の既存の期待を更新する必要がある。

この試験は `Integer{x | x >= 0}` の直接の欄と、同じ篩を持つ依存先の欄について、`derive.structure` と preview が `derive.unsupported_refinement` で失敗することを要求する。これは今回生成を追加する範囲に含まれる。生成を追加したまま、この拒否の期待を維持して全件を成功させることはできない。現在の拒否を確認する試験は実行して成功した。

単純区間の行を実際の生成・check・test による受理の試験へ移し、関係・非対応の篩の拒否とファイルの不変の検査を残す案を提示し、期待の更新を認めるか確認を依頼した。回答を受けるまでは依存する変更を行わない。これは補足に明示された停止条件への対応であり、test-audit が別途承認を要求しているという意味ではない。

## 読み取った前提と変更したファイル

AGENTS.md の実装・再帰・テストの規約、test-audit・rtk・japanese-tech-writing の各 SKILL.md、処理系のテスト戦略の「テストの設計の原則」、R40.22 の units.md、detail.md の Property の節、signatures.md 第2.6節、checks.md の該当箇所、judgments.md 冒頭の回答、R40.05a・R40.05b・R40.20・R40.21 の results.md、現行の生成器・縮小器・有限基底のコードを読んだ。`private/AGENTS.md` はこの作業木に存在しない。

J-R40-18 は案 A であり、R40.05b の結果には `stringOfLength` の実装と検査の証拠がある。今回の対象は Integer の区間、List の長さ・非空に加え String の文字数である。String.byteLength と欄間の関係は明示拒否する指定である。units.md の R40.22 の写しと依頼の該当節に食い違いはなかった。

変更したファイルは本記録だけである。実装・既存の試験・README・標準のソース・生成物は変更していない。

開始版は読み取りのコマンドで確認した。

```text
git log -1 --format='%H %s'
3300d518441daf8578b12038ea77bad56772ab72 R40.05b: give Property refined generators and a refining shrinker
```

開始時の `git diff --stat 3300d518441daf8578b12038ea77bad56772ab72` は出力なしだった。

## 完全名の存在と基準版の確認

存在の確認は Python の unittest の読込みで、成功の確認とは分けて行った。

```text
python3 -B - （tools/derive を sys.path に加え、loadTestsFromModule と test.id を列挙）
test_derive.Management.test_property_refined_target_refusal_precedes_generation_and_leaves_files
test_derive.Management.test_property_whole_record_and_alias_refusals_without_refined_fields
tests: 62
```

```text
python3 -B tools/derive/test_derive.py -v Management.test_property_refined_target_refusal_precedes_generation_and_leaves_files Management.test_property_whole_record_and_alias_refusals_without_refined_fields
test_property_refined_target_refusal_precedes_generation_and_leaves_files (__main__.Management) ... ok
test_property_whole_record_and_alias_refusals_without_refined_fields (__main__.Management) ... ok
Ran 2 tests in 3.639s
OK
```

終了0。これは既存の拒否の確認であり、R40.22 の生成の完了の証拠ではない。

完全名ごとの個別実行も行った。

```text
python3 -B tools/derive/test_derive.py -v Management.test_property_refined_target_refusal_precedes_generation_and_leaves_files
test_property_refined_target_refusal_precedes_generation_and_leaves_files (__main__.Management) ... ok
Ran 1 test in 2.839s
OK
exit: 0
```

```text
python3 -B tools/derive/test_derive.py -v Management.test_property_whole_record_and_alias_refusals_without_refined_fields
test_property_whole_record_and_alias_refusals_without_refined_fields (__main__.Management) ... ok
Ran 1 test in 1.849s
OK
exit: 0
```

## 完了条件

| 項目 | 状態 |
|---|---|
| test_derive.py の全件 | 基準版は62件成功。下記の出力参照。R40.22 の変更後の結果ではない。 |
| 区間・長さ・非空・文字数の生成物の check | 未実施。実装を変更していない。 |
| Property.check による生成値の篩への所属 | 未実施。 |
| size = 0 でも長さの下限を満たす生成 | 未実施。 |
| 空の区間の derive.empty_refinement | 未実施。 |
| 関係の derive.unsupported_refinement | 既存の全体・別名の拒否試験は成功。新しい生成との対照は未実施。 |
| String.byteLength の拒否 | 未実施。 |
| 新規試験の完全名の個別実行 | 未実施。新規試験は追加していない。 |

## test-audit の四つの問い

試験の追加・変更は行っていない。続行する場合の試験設計の答えを記す。

1. そのテストは、どの観察可能な振る舞い、不変条件、独立した契約を守るのか。

derive の実際の生成物が check を通り、Property.check で生成した値が各欄の篩を満たすこと、size 0 の下限、生成不能・非対応の条件が生成前に明示診断となりファイルを変えないことを守る。

2. どんな現実的な退行（regression）があれば、そのテストは失敗するのか。

境界の開閉や向きの取り違え、size による下限の切詰め、文字数とバイト数の混同、関係の義務の脱落、空区間の通常生成への置換で失敗する試験とする。

3. 既存のテストがその失敗を捕まえないのはなぜか。一つの契約には、最も適した境界（下の「持ち主の境界」）に主となるテストを一つ置く。別の層にテストを足すのは、その層に固有の危険（持ち主のテストでは届かない失敗）があるときに限る。似たテストを足す代わりに、表の形のテスト（パラメータを並べたテスト）に行を足すか、共有の準備の処理を使う。重複した準備の処理は、同じ変更の中でまとめる。

既存の derive の試験は篩付きの生成を拒否する。Property の標準生成器の試験は、在庫の述語から境界を抽出する derive の変換を通らない。既存の Project と PropertyGeneration の実 CLI の準備を共有し、生成・apply・check・test の境界で表の行を確かめる。

4. 本番のコードが必要としない差し込み口（公開の範囲の拡大、フラグ、ラッパー、注入のための引数）を要するか。要するなら、テストを本当の境界へ移す。

不要である。通常の inventory・derive・CLI と公開の Property API を使う計画である。

## 局所の検査と差分の確認

次の検査はいずれも実装を変えていない基準版に対するものである。work と Lean のビルド・長い形式化の検査は取りまとめの指定に従い実行していない。

```text
python3 -B tools/derive/test_derive.py
Ran 62 tests in 137.664s
OK
exit: 0
```

```text
cargo build -p benitoite --all-targets
Compiling benitoite v0.0.13 (<repo>/crates/benitoite)
Finished `dev` profile [unoptimized + debuginfo] target(s) in 1m 10s
exit: 0
```

```text
cargo clippy -p benitoite --all-targets -- -D warnings
Compiling benitoite v0.0.13 (<repo>/crates/benitoite)
Finished `dev` profile [unoptimized + debuginfo] target(s) in 22.25s
exit: 0
```

```text
cargo fmt --all -- --check
（出力なし）
exit: 0
```

fmt の差分はなく、整形による書換えは行っていない。lib の存在の確認を成功の確認から分けて実行した。

```text
cargo test -p benitoite --lib -- --list
Finished `test` profile [unoptimized + debuginfo] target(s) in 1.17s
2154 tests, 0 benchmarks
exit: 0
```

共通の指示10の指定のコマンドを実行した。

```sh
git diff 3300d518441daf8578b12038ea77bad56772ab72 -- crates/benitoite/src crates/benitoite/examples | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b|=> true|unwrap_or|filter_map|continue;)'
```

出力0行、grep の終了1。Rust の対象の差分自体が0であり、試験のモジュールの外の該当行も0行である。事実や義務を落とす変更はしていない。`git diff --check` は出力なし、終了0だった。

局所の検査の最後に、lib 全件を一度実行した。

```text
cargo test -p benitoite --lib
running 2154 tests
test result: FAILED. 2115 passed; 6 failed; 33 ignored; 0 measured; 0 filtered out; finished in 126.47s
exit: 101
```

全2,154件の内訳は成功2,115件・sandbox の既知の失敗6件・既存の除外33件であり、その他の失敗はない。既知の失敗を成功とは数えていない。失敗した完全名は以下の6件である。

```text
runtime::io::http::tests::continue_waits_for_writable_before_reading_body_and_sends_once
runtime::io::http::tests::rejected_connection_closes_only_after_discard_limit
runtime::io::http::tests::rejected_connection_closes_when_peer_shuts_down_write
runtime::io::http::tests::rejected_connection_deadline_survives_registration_retry
runtime::io::http::tests::resume_finishes_pending_response_without_replacement_bytes
runtime::io::http::tests::stopping_an_exchange_with_a_pending_or_dispatched_release_closes_without_waiting
```

ソケット操作を拒否された出力は `Operation not permitted (os error 1)` または `PermissionDenied, message: "Operation not permitted"` である。golden の network の10入力は実行していない。

この手番で20分を超えたコマンドはない。標準のソースを変えていないため、gen_skill と標準の全本体の個別4件、標準の宣言を変える単位の desugar_export は対象外である。新しい受理形の実装はなく、Lean の入力の追加や照合を R40.22 の完了の証拠には数えていない。

## 計画からのずれと申し送り

R40.22 の実装は未完了である。停止条件と既存の拒否期待の扱いの確認待ちであり、試験を消す・除外する・実装の出力へ期待を合わせる変更は行っていない。取りまとめには、単純区間の一律拒否の期待を受理と非対応の拒否の対照へ置き換えることを、この単位の範囲として認めるか判断を求める。

## 続き1

2026-11-20。取りまとめから、単純な篩の一律拒否を生成・check・test による受理へ移し、関係と非対応の篩の拒否と無書込みを維持する判断を受けた。B_WORK は同じである。以下の作業でも git の書き込み操作はしていない。

### 変更したファイルと生成の方式

| ファイル | 変更と理由 |
|---|---|
| `tools/derive/property_gen.py` | 検証済みの在庫の述語から独立した定数区間を抽出する。Integer の区間、List の長さ・非空、String の文字数に標準の篩付き生成器を使う。再帰する List は最小費用を予約し、不足は正常に抜けず停止する。生成後の一度の篩の検査と、Error を停止させる非公開の補助を生成する。 |
| `tools/derive/derive.py` | 生成前の一律拒否を対応範囲の検証へ置き換える。record 全体の述語が欄の条件の射影と一致することを確かめ、独立した全体の義務を断る。生成器と縮小器へ篩付きの注釈を渡し、別名の展開で重なった篩は条件をすべて連言に残す。欄の縮小には標準の refineShrinker を合成する。 |
| `tools/derive/property_shrink.py`（指定外の追随） | 再帰する縮小器にも、篩付きの欄を検査して取り出す処理と、更新時に残りの欄の義務を保つ処理を渡す。関数の引数・戻り値や公開の API は変えていない。篩のない欄の生成する字面は維持する。 |
| `tools/derive/test_derive.py` | 生成した本体を実 CLI で検査・実行する4件を追加し、許可された既存の拒否の行を受理へ移した。未対応の条件の拒否と無書込みを残す。 |
| `tools/derive/README.md` | Property generation contracts と在庫の非対応の一覧を合わせ、境界・size・再帰の予算・拒否範囲・予期しない Error の停止を説明する。 |
| `r40/r40.22/results.md` | 本節と、完全名・出力・検査の証拠。 |

`property_shrink.py` の追随が必要になったのは、既存の再帰する縮小器が、欄の射影を直接 candidates に渡し、record の更新に spread を使っていたためである。新たに対応する篩付きの欄では、この形は E0474 となった。処理系の規則を変えず、期待型を示した Refinement.check の成功値を使い、更新する record の各欄の義務を再び検査する。義務を外した署名で本体を通す変更ではない。篩のない既存の入力、処理系の受理・診断、公開 API、既存の試験の期待には変更がない追随であり、依頼の補足の許可範囲として行った。

区間は等号・大小比較とその逆向き、連言、重なった篩の層を扱う。開いた端点は Python の整数で一つずらし、符号付き64ビットの両端との共通部分が空なら `derive.empty_refinement` で断る。List と String の下限は0以上とする。未知の述語や項、別の測度を真・Top・空へ置き換えることはない。

非再帰の生成では Property.integer・listOfLength・stringOfLength を使う。長さの上限は `min(宣言の上限, max(宣言の下限, size))` であり、size 0 でも下限を作る。再帰する List はさらに子の最小費用で個数を制限し、後の子の費用を予約したうえで前の子を生成し、実際の消費量を引く。最低限の予算の不足も検査する。独自の欄の生成器の内部の停止・確保量は、従来どおり道具の予算の保証に含めない。

生成した値を一度だけ、宣言した篩の型を期待型とする Refinement.check で確認する。これは義務の実行であり、拒否した候補を引き直す生成ではない。篩のない型を一時の期待型として使う箇所にも、直後の検査を残す。生成器の構築や検査の Error を定数・空の容器へ置き換えない。

純粋な `Gen[T]` の API を保つため、予期しない Error は非公開の多相の補助で実行時エラーとして停止させる。Error の腕は除数0の補助を呼び、その補助は除算の後の再帰に到達せず停止する。Process.Exit の追加や、Stop::Internal を作る新しい公開 API は加えていない。停止理由が算術の実行時エラーとなり、元の Error の表示を保持しない制約がある。この選択について途中で確認を求めたが、処理系の受理規則・公開 API の変更を伴わない通常の生成物の実装として追加の承認は不要と判断し、確認依頼を取り下げて進めた。

### 移した行と保った行

| 初回の行・条件 | 続き1の扱い | 確認先 |
|---|---|---|
| 直接の欄 `Integer{x \| x >= 0}` の拒否 | 受理へ移した。同じ非負の欄を生成し、check と Property.check で値を検査する。 | `PropertyGeneration.test_independent_refinements_generate_checked_values_at_zero_size` の natural |
| 依存先 Detail の `Integer{x \| x >= 0}` の拒否 | 受理へ移した。Detail と Person の双方を実際に生成し、check・test・derive check を通す。 | `PropertyGeneration.test_refined_dependency_generation` |
| `List[Integer{x \| x >= 0}]` の容器の内側の篩の拒否 | 元の行を維持した。 | `Management.test_property_refined_target_refusal_precedes_generation_and_leaves_files` |
| 直接と依存先の非対応の篩の拒否 | 上の受理へ移した二行の場所に `Integer{x \| x <> 0}` を置き、structure と preview の拒否と無書込みを検査する。 | 同じ Management の完全名 |
| 欄に篩のない独立した全体の述語・依存先の全体の述語・篩付きの record 別名 | すべて元の期待と無書込みの検査を維持した。 | `Management.test_property_whole_record_and_alias_refusals_without_refined_fields` |
| 長さ・非空・文字数 | 旧試験にはこの三種の個別の行はなかった。今回、生成と実行の行を追加した。 | independent_refinements と refined_list_minimum の2件 |
| 前の欄への参照・論理和・不等号・バイト数・内側の篩 | preview と derive check の両方で明示拒否し、全ファイルが前後で同じことを確認する。 | `PropertyGeneration.test_empty_and_unsupported_refinements_refuse_without_writes` |

試験の削除・除外の追加・拒否の行の単純な削減は行っていない。受理の期待は取りまとめが許可した範囲と標準の生成器の契約から定め、実装の出力から写していない。

### P1 と形式化との対応

この単位は処理系の受理の規則を変更していない。生成物は通常の本体であり、Property の新しい関数と生成の道具は合成表に独立の行を持たない。R40.05b と R40.21 の方式に従い、生成物を本作業木の実際の標準のソースとともに check・test へ渡す。生成物全体と同一の Lean の #guard を実行したという意味ではない。Lean のビルド・長い形式化の検査は行っていない。

読み取りで、`Surface/CheckAccept.lean` の checkProgramAccepted が checkProgram と acceptProgram の両方を要求すること、`StandardModelSignatures.lean` の p392 が RefinementCheck.signature と checkProvider を使うこと、`RefinementCheck.run` が目標の accepts を要求することを確認した。元の値へ篩を戻す処理はない。

既存の前提となる具体的な対照は、`Surface/ListLiteralEntryExamples.lean` の308・309行の長さ0の空のリテラルの受理と長さ1の拒否、`StringFromCharactersEntryExamples.lean` の158行の parameterMaterial false の証明書付きの受理と162行の parameterMaterial true のバイト数の拒否である。これらは今回追加した生成物全体の #guard ではなく、R40.05b が既に使う本体の前提である。処理系の交換の書き出しが証明書を載せないという R50 の範囲も変えていない。checks.md 第10節に R40.22 固有の追加の P3 行はない。

### test-audit の四問への続き1の回答

四問の原文は初回の節にそのまま記した。今回追加・変更した試験についての答えは次のとおりである。

1. 守る契約は、derive が抽出した区間を満たす値の実生成、size 0 の下限、再帰する子の最低費用の予約、空区間と対応外の義務の明示拒否、拒否時の無書込みである。
2. 端点の開閉・向き・64ビットの端での誤り、文字数とバイト数の混同、size による下限の切詰め、予約の消失、関係の義務を落とす変更で失敗する。依存先の欄の検査を忘れる退行も独立した実生成で捕まえる。
3. 標準の生成器の試験は、在庫からの抽出とテンプレートの合成を通らない。既存の derive は対象を拒否していた。既存の Project・normal・configure・execute を共有し、実際の preview・apply・CLI の check・test・再生成の照合を境界とする。原理的に同じ生成を別の層へ重ねた試験は加えていない。
4. 本番の試験専用の公開範囲・フラグ・注入の引数は不要である。通常の在庫、公開の Property API、実際の CLI とファイルを使う。

追加した入力は長さ4以下の非再帰の容器と、size 3・最低3節点の再帰であり、深い入れ子・長い List の試験ではない。gc-stress 用の大きさの切替えは不要と判断した。新しい4件の個別実行はすべて10秒未満であり、長い試験に分類しない。

### 途中の失敗と修正

生成の補助をまだ付けていない途中の3件は E0301 で失敗した。補助を追加した後、欄の射影と spread が篩の義務を示せない E0474、精密な生成器を型の注釈なしで総称の関数へ直接渡す E0474 を修正した。前者は欄の再検査、後者は Result[Gen[基の型], String] の局所の期待型とその後の篩の検査を使う。処理系の規則・標準の本体の解き方・義務は変えていない。

新しい試験入力の試行では、refinement binder と欄の同名の E0344、同じ名前のラムダ引数による E0338、callback の引数名の E0454、公開 record から非公開の別名を使った E0329、篩の層を直接連続して書いた E0212 を確認した。最後の形は書かず、公開の別名の展開で重なる層を使う。これらは試験入力の修正であり、既存の期待や処理系の規則の変更ではない。途中の Python 全件は補助の未完成の3件で失敗しており、最終の成功の証拠には数えない。

### 完全名の存在と個別の成功

Python の unittest の読込みで存在を確認し、成功の確認とは分けた。

```text
test_derive.Management.test_ordinary_generation_and_record_keep_baseline
test_derive.Management.test_property_refined_target_refusal_precedes_generation_and_leaves_files
test_derive.Management.test_property_whole_record_and_alias_refusals_without_refined_fields
test_derive.PropertyGeneration.test_empty_and_unsupported_refinements_refuse_without_writes
test_derive.PropertyGeneration.test_independent_refinements_generate_checked_values_at_zero_size
test_derive.PropertyGeneration.test_refined_dependency_generation
test_derive.RecursiveGeneration.test_refined_list_minimum_reserves_recursive_children_at_zero_size
tests: 66
```

統合試験の存在の確認は `cargo test -p benitoite --test property_library -- --list`（20件）と `cargo test -p benitoite --test desugar_export -- --list`（69件）を実行し、bounded_generators_meet_their_refinements・refine_shrinker_skips_failing_candidates・refined_generator_shapes_typecheck と named::export_generated_record_property の完全名があることを確認した。いずれも終了0である。

以下は最終のコードで、完全名を一つずつ実行した出力である。各コマンドに1200秒の上限を付け、上限に達したものはない。

```text
python3 -B tools/derive/test_derive.py -v PropertyGeneration.test_independent_refinements_generate_checked_values_at_zero_size
test_independent_refinements_generate_checked_values_at_zero_size (__main__.PropertyGeneration) ... ok

----------------------------------------------------------------------
Ran 1 test in 3.515s

OK
exit: 0; elapsed: 3.597s

python3 -B tools/derive/test_derive.py -v PropertyGeneration.test_refined_dependency_generation
test_refined_dependency_generation (__main__.PropertyGeneration) ... ok

----------------------------------------------------------------------
Ran 1 test in 1.683s

OK
exit: 0; elapsed: 1.763s

python3 -B tools/derive/test_derive.py -v PropertyGeneration.test_empty_and_unsupported_refinements_refuse_without_writes
test_empty_and_unsupported_refinements_refuse_without_writes (__main__.PropertyGeneration) ... ok

----------------------------------------------------------------------
Ran 1 test in 3.544s

OK
exit: 0; elapsed: 3.627s

python3 -B tools/derive/test_derive.py -v RecursiveGeneration.test_refined_list_minimum_reserves_recursive_children_at_zero_size
test_refined_list_minimum_reserves_recursive_children_at_zero_size (__main__.RecursiveGeneration) ... ok

----------------------------------------------------------------------
Ran 1 test in 2.921s

OK
exit: 0; elapsed: 3.029s

python3 -B tools/derive/test_derive.py -v Management.test_property_refined_target_refusal_precedes_generation_and_leaves_files
test_property_refined_target_refusal_precedes_generation_and_leaves_files (__main__.Management) ... ok

----------------------------------------------------------------------
Ran 1 test in 1.394s

OK
exit: 0; elapsed: 1.493s

python3 -B tools/derive/test_derive.py -v Management.test_property_whole_record_and_alias_refusals_without_refined_fields
test_property_whole_record_and_alias_refusals_without_refined_fields (__main__.Management) ... ok

----------------------------------------------------------------------
Ran 1 test in 0.878s

OK
exit: 0; elapsed: 0.956s

python3 -B tools/derive/test_derive.py -v Management.test_ordinary_generation_and_record_keep_baseline
test_ordinary_generation_and_record_keep_baseline (__main__.Management) ... ok

----------------------------------------------------------------------
Ran 1 test in 0.188s

OK
exit: 0; elapsed: 0.272s
```

### 完了条件と最終の検査

| 完了条件 | コマンド・完全名と出力の行 |
|---|---|
| test_derive.py の全件 | `python3 -B tools/derive/test_derive.py` → `Ran 66 tests in 169.224s`、`OK`、終了0。 |
| 区間・長さ・非空・文字数の生成物の check | `PropertyGeneration.test_independent_refinements_generate_checked_values_at_zero_size` → `Ran 1 test in 3.515s`、`OK`。実 CLI の check の終了0を要求する。 |
| 生成した値が篩を満たす | 同じ完全名。実 CLI の test が `1 passed` を出すことを要求し、seed 17・40試行・size 6 の Property.check を実行する。開いた区間、片側だけの区間、等号、空の容器、別名の展開で重なる層を含む。 |
| size 0 の長さの下限 | 同じ完全名で List の長さ2、非空の長さ1、String の文字数1と2を Assert.equal で確認する。再帰の最小費用は `RecursiveGeneration.test_refined_list_minimum_reserves_recursive_children_at_zero_size` → `Ran 1 test in 2.921s`、`OK`。size 0 で子2件・全3節点、size 3 の15試行で全6節点以下を確認する。 |
| 空区間の拒否 | `PropertyGeneration.test_empty_and_unsupported_refinements_refuse_without_writes` → `Ran 1 test in 3.544s`、`OK`。逆転、符号付き64ビットの両端を超える開いた区間、負の長さ上限を derive.empty_refinement で断る。 |
| 関係と対応外の篩の拒否 | 同じ完全名で前の欄への参照・論理和・不等号・内側の篩を断る。全体だけの述語と別名の既存の完全名も `Ran 1 test in 0.878s`、`OK`。 |
| String.byteLength の拒否 | 同じ拒否の完全名の byte-length 行で、preview と derive check の両方が derive.unsupported_refinement で失敗し、ファイルが同一であることを要求する。 |
| 依存先と既存の通常の生成 | refined_dependency_generation が `Ran 1 test in 1.683s`、`OK`。ordinary_generation_and_record_keep_baseline が `Ran 1 test in 0.188s`、`OK`。基準版の本文と意味構造のハッシュの期待は変更していない。 |

関係する統合試験は次のとおりである。標準のソースを変えていないため、標準本体の個別4件・gen_skill・標準の宣言を変える単位に課す desugar_export の全件は対象外である。

```text
cargo test -p benitoite --test property_library
running 20 tests
test result: ok. 18 passed; 0 failed; 2 ignored; 0 measured; 0 filtered out; finished in 8.21s
exit: 0
```

```text
cargo test -p benitoite --test l21_json
running 6 tests
test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.55s
exit: 0
```

```text
cargo test -p benitoite --test desugar_export -- --exact named::export_generated_record_property
test named::export_generated_record_property ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 68 filtered out; finished in 0.99s
exit: 0
```

続き1の局所の検査は以下を一度ずつ実行した。fmt の差分はなく、整形で書き換えたファイルはない。

```text
cargo build -p benitoite --all-targets
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.10s
exit: 0; elapsed: 0.174s

cargo clippy -p benitoite --all-targets -- -D warnings
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.18s
exit: 0; elapsed: 0.271s

cargo fmt --all -- --check
exit: 0; elapsed: 4.021s
```

局所の検査の最後に、lib 全件を一度実行した。存在の確認も、別の `cargo test -p benitoite --lib -- --list` で `2154 tests, 0 benchmarks`、終了0を確認した。

```text
cargo test -p benitoite --lib
running 2154 tests
test result: FAILED. 2115 passed; 6 failed; 33 ignored; 0 measured; 0 filtered out; finished in 136.49s
exit: 101
```

**sandbox の既知の失敗**は次の6件だけであり、その他の失敗は0件である。全件成功とは数えていない。

```text
runtime::io::http::tests::continue_waits_for_writable_before_reading_body_and_sends_once
runtime::io::http::tests::rejected_connection_closes_only_after_discard_limit
runtime::io::http::tests::rejected_connection_closes_when_peer_shuts_down_write
runtime::io::http::tests::rejected_connection_deadline_survives_registration_retry
runtime::io::http::tests::resume_finishes_pending_response_without_replacement_bytes
runtime::io::http::tests::stopping_an_exchange_with_a_pending_or_dispatched_release_closes_without_waiting
```

出力はソケット操作の `Operation not permitted (os error 1)` または `PermissionDenied, message: "Operation not permitted"` である。初回の基準版と全件の成功・既知の失敗・除外の件数は同じである。

### 作業末の grep と申し送り

```sh
git diff 3300d518441daf8578b12038ea77bad56772ab72 -- crates/benitoite/src crates/benitoite/examples | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b|=> true|unwrap_or|filter_map|continue;)'
```

出力0行、grep の終了1である。Rust の対象の差分自体が0であり、試験のモジュールの外の該当行も0行である。Python の新しい処理も、未知の項・述語・関係を省かず拒否し、生成器の Error と Refinement.check の Error を成功へ変換しない。連言の true だけを除くのは論理的な単位元の正規化であり、義務の脱落ではない。欄の篩を基の型に一度移す箇所は、その後の期待型付きの篩の検査を必ず実行する。

計画からのずれは、受理を追加する単位として取りまとめが許可した既存の拒否の移動と、前述の property_shrink.py の追随である。型・署名・在庫・版の定数、標準のソース、処理系の受理規則は変更していない。純粋な生成物の Error の停止理由の表示の制約は前述のとおりである。機能の未実装と追加の設計判断待ちはない。

checks.md 第2節の work は取りまとめが実施する指定であり、担当では未実施である。Lean のビルド・check-formal.sh・golden の network の10入力も実行していない。担当の検査に20分を超えたコマンドはなく、見込みの上端の2倍を超えた作業もない。レビューと取り込み・受け入れは取りまとめに委ねる。

最終の `git diff --check` は出力なし・終了0、Python の変更した4ファイルの AST の構文検査も成功した。本番の Python は225行追加・13行削除、試験は139行追加・2行削除、README は48行追加・13行削除である。試験の2行の削除は、受理へ移した旧拒否の2行を非対応の不等号の行へ置き換えた差分である。試験関数の削除と新しい除外はない。

## R40.27 の追記: 生成器の篩の示し方（RV-R40.DF 軽-4）

2026-11-20、R40.27 が追記した。生成器の方式は変えていない。

derive が生成する Property の生成器は、標準の篩付きの `Gen`（`Property.integer`・`listOfLength`・`stringOfLength`）の値を篩の無い型へ忘れ、値ごとに `Refinement.check` で欄の型へ戻し、`Error` なら `1 div 0` で停止する（`tools/derive/property_gen.py` の `refined_factory`・`checked`・`require` と `generate` の末尾）。引き直しや既定値への置き換えは無いので、篩を満たさない値は結果に出ない。一方で、O119 (2)「生成した全ての値の篩を型付けで示す」とは方式が違う。標準の関数は型付けで示し（`property_library: refined_generator_shapes_typecheck`）、derive の生成物は実行時の検査で示す（`test_derive: PropertyGeneration.test_independent_refinements_generate_checked_values_at_zero_size`）。区間の抽出の誤り（開いた端点の一つのずれなど）は `check` で見つからず、実行時の停止として現れる。

レビューの案は、欄の境界が定数の場合に `bind g: Property.Gen[<欄の型>] <- require(result: Property.integer(low: <定数>, high: <定数>))` のように欄の型を期待型に置き、処理系の部分型の検査で区間の抽出を静的に確かめる形である（長さの上限に `size` を含む List・String は実行時の検査を残す）。方式を直すか、O119 (2) の閉じ方を「標準の関数は型付け、derive の生成物は実行時の検査」に分けて obligations.md に書くかは取りまとめが決める。R40.27 の [inventory-final.md](../r40.27/inventory-final.md) 第4節の O119 の行は、今の方式のまま二つを分けて書いた。
