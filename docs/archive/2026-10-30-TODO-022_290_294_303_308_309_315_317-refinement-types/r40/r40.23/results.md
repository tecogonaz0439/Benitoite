# R40.23 の実装結果

2026-11-20。基準 B_WORK は `8451caa5ed9095b02e2c13f0cefe5fe780ba1d1f`、ブランチは `m014/r40.d` である。各コマンドの作業ディレクトリは `<repo>` である。git の書き込み操作は行っていない。`private/AGENTS.md` は存在しなかった。

## 前提と変更したファイル

AGENTS.md の実装・再帰・テストの規約、test-audit・rtk・japanese-tech-writing の各 SKILL.md、07-03「テストの設計の原則」、units.md の共通指示と R40.23、detail.md 第2.4節、signatures.md 第2.6節、checks.md 第2・10節、judgments.md 冒頭の判断、先行する R40.05a・.05b・.20・.21・.22 の結果を確認した。R40.23 の依頼文の写しと units.md の該当節に食い違いはない。work を取りまとめへ委ねる補足を優先した。

R40.22 で、欄の縮小器へ refineShrinker を合成し、欄を取り出すときと record を更新するときに篩の義務を検査する処理まで入っていた。本単位ではその動作を維持し、縮小用の非公開の組立てを property_shrink.py へ移した。全候補の観測と作業の予算を確認する試験を加えた。不具合を直したという主張ではなく、指定された契約の検査を追加したものである。

| ファイル | 変更と理由 |
|---|---|
| `tools/derive/property_shrink.py` | 基の縮小器・narrow・widen と標準の refineShrinker の合成を生成する非公開の補助を追加した。narrow は期待型付きで Refinement.check を返す。Error は標準のアダプタに届き Skip になる。 |
| `tools/derive/derive.py` | generate_property の篩付きの欄の縮小の組立てから前記の補助を呼ぶ。非再帰・再帰のどちらでも同じ成分の組立てを使い、元の生成する関数名・注釈・検査を維持する。 |
| `tools/derive/test_derive.py` | 実際の preview・apply・check・test・生成記録の照合を通す一件を追加した。正負の区間、等号、重なる篩、List の長さと非空、Unicode の文字数の全候補、欄を一つずつ更新すること、拒否した候補の作業の予算を検査する。 |
| `crates/benitoite/tests/property_library.rs` | 指定された bounded_shrinkers_keep_refinements と handwritten_whole_condition_generator_rechecks を追加した。 |
| `r40/r40.23/results.md` | 本記録。 |

指定外のファイルの追随変更はない。標準のソース、処理系の受理規則、公開の API、署名、在庫、生成規則の版の定数は変更していない。試験の削除・新しい除外・既存の期待の変更はない。Rust の本番の再帰関数に変更はない。

## test-audit の四つの問い（追加する前の判断）

1. そのテストは、どの観察可能な振る舞い、不変条件、独立した契約を守るのか。

公開の縮小器が Yield する値の区間・長さ・文字数と、反例の縮小後の値が篩を満たすことを守る。手書きの経路では record 全体の関係を再検査し、不適合の候補を Skip として shrinkWork に数え、shrinks を増やさず、maxShrinkWork で停止する契約を守る。derive では生成した欄の更新とアダプタの接続を実 CLI で検査する。

2. どんな現実的な退行（regression）があれば、そのテストは失敗するのか。

ゼロへ縮めて区間を外れる変更、短すぎる List や String の Yield、篩の層の脱落、元の他の欄の破壊、候補を property 側で捨てる変更、Skip を作業に数えない変更、全体の関係を欄の検査だけで済ませる変更で失敗する。

3. 既存のテストがその失敗を捕まえないのはなぜか。一つの契約には、最も適した境界（下の「持ち主の境界」）に主となるテストを一つ置く。別の層にテストを足すのは、その層に固有の危険（持ち主のテストでは届かない失敗）があるときに限る。似たテストを足す代わりに、表の形のテスト（パラメータを並べたテスト）に行を足すか、共有の準備の処理を使う。重複した準備の処理は、同じ変更の中でまとめる。

既存の refine_shrinker_skips_failing_candidates は非負の整数と固定の候補だけであり、標準の縮小列の区間・長さ・文字数や record 全体の関係を観測しない。R40.22 の derive の試験は maxShrinks = 0 であり縮小を実行しない。Rust は既存の script・collect・succeeds_source を、Python は既存の Project・install・normal・Manager を共用する。Python には、在庫から生成した成分の接続と欄の更新という、ライブラリ単体にない危険がある。

4. 本番のコードが必要としない差し込み口（公開の範囲の拡大、フラグ、ラッパー、注入のための引数）を要するか。要するなら、テストを本当の境界へ移す。

不要である。公開の Property API、通常の型検査と VM、実際の在庫・生成・CLI・ファイルだけを使う。新しい試験専用の公開 API や本番のフラグはない。

追加した入力の List は最大3要素、String は最大3文字である。深い入れ子・長いリストの試験を追加していないため、gc-stress 用の大きさの切替えは不要である。長い試験への分類の判断は後掲の個別実行時間に基づく。

## P1 と独立した期待

この単位は通常の本体を生成する指定であり、処理系の受理規則を広げていない。Property の新しい関数には Lean の合成表の行がなく、交換の入口は標準の header を trustedFuns として信頼する。今回の具体的な Property のスクリプトと同じ入力の Lean の #guard はなく、Lean でこれらの本体を照合したとは数えない。

読み取りで、`formal/Benitoite/Release/Refinement/Surface/CheckAccept.lean` の checkProgramAccepted が checkProgram と acceptProgram の両方を要求することを確認した。StandardModelSignatures.lean の p392 の provider は checkProvider、signature は RefinementCheck.signature である。checkProvider は PublicNames.checkName と同じ署名と RefinementCheck.delta を使う。PublicNames.checkAdmits は基の型へ篩を付ける型引数を要求し、RefinementCheck.run は同じ core かつ accepts = true のときだけ Ok を返す。型検査・精密な契約・標準の本体は変更していない。checks.md 第10節に R40.23 固有の追加行はなく、Shrinker の不変性は先行単位の行12のままである。

期待する Skip と予算の値は、既存の標準の refineSteps・advance・tryCandidates の定義から定めた。整数の候補は shrinkInteger のゼロと successive halves の契約に従い、12 の基の列 0, 6, 3, 1 から 6, 3 を、-12 から -6, -3 を残す。whole の基の候補は Span(low: 2, high: 1) と Span(low: 2, high: 3) であり、前者だけが関係 low <= high を落ちる。作業の予算4では入口1・拒否の Skip 1・適合の Yield 1・縮小した値からの再開で Done を返す入口1を数え、shrinks は1である。最終の reduced は Span(low: 2, high: 3) になる。予算2では拒否までで止まり、shrinks は0、limitReached は真である。

## 途中の試行

追加した Python の試験入力で、入れ子のラムダの同名による E0338 が出た。共有する Boolean の関数を渡す形へ直した。record の構築へ List と String のリテラルを直接渡した形では E0474 が出たため、篩付きの局所の型を明示してから構築する形にした。

追加した Rust の試験入力では、property の引数型を推論に任せると Shrinker[Integer] が要求され E0401 が出たため、篩付きの型を持つ名前付きの property を渡した。手書きの Gen のラムダは戻り値の型を省くと E0474 になるため、Pair[Window, Random.Generator] を明示した。いずれも新しい試験入力の修正であり、処理系の規則や既存の期待は変更していない。

整数の最初の追加の期待は一段の半分だけとしていたため失敗した。標準の integerHalves はゼロになるまで半分を列挙する定義であり、公開の successive halves の契約を読み直し、新しい期待を [6, 3] と [-6, -3] に訂正した。実装の出力を期待へ転記していない。この途中の失敗と途中の全件の失敗は、最終の成功の証拠に数えない。

## 完了条件の照合

| 項目 | 実行したコマンドと出力の行 | 確認した内容 |
|---|---|---|
| 区間の全候補が端点の中 | `cargo test -p benitoite --test property_library -- --exact bounded_shrinkers_keep_refinements` → `test result: ok. 1 passed` | 正の区間で6・3、負の区間で-6・-3だけを Yield する。 |
| 長さの全候補が下限以上 | 同じ完全名・同じ `1 passed` | List の全候補の長さが2〜3、Unicode の String の全候補の文字数が2〜3。空の列だけで通らないよう非空も要求する。 |
| maxShrinkWork による停止 | 同じ完全名・同じ `1 passed` | 予算2で shrinkWork = 2、shrinks = 0、limitReached = true。 |
| 手書きの record 全体の条件 | `cargo test -p benitoite --test property_library -- --exact handwritten_whole_condition_generator_rechecks` → `test result: ok. 1 passed` | low <= high の条件を持つ Window の生成器と縮小器を使い、不適合の候補だけを拒否し、適合した候補を最終の縮小値とする。 |
| 拒否の候補を Skip として数える | 同じ完全名・同じ `1 passed` | 予算4で shrinkWork = 4・shrinks = 1・limitReached = false、予算2で shrinkWork = 2・shrinks = 0・limitReached = true。 |
| derive の全件 | `python3 -B tools/derive/test_derive.py` → `Ran 67 tests in 128.139s`、`OK` | 新しい欄の縮小の実行と、既存の管理・JSON・再帰・拒否の全件。 |

## 完全名の存在と個別の成功

成功の確認とは別に、`cargo test -p benitoite --test property_library -- --list` を実行し、次を確認した（終了0）。

```text
bounded_shrinkers_keep_refinements: test
handwritten_whole_condition_generator_rechecks: test
22 tests, 0 benchmarks
```

Python は unittest.defaultTestLoader.loadTestsFromModule で存在を確認した。試験は実行せず、id と件数を列挙した（終了0）。

```text
test_derive.PropertyGeneration.test_refined_shrink_candidates_keep_all_fields_and_work_budget
tests: 67
```

最終のコードについて、完全名を個別に指定して実行した出力は次のとおりである。

```text
cargo test -p benitoite --test property_library -- --exact bounded_shrinkers_keep_refinements
running 1 test
test bounded_shrinkers_keep_refinements ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 21 filtered out; finished in 0.37s


exit: 0; elapsed: 0.467s
```

```text
cargo test -p benitoite --test property_library -- --exact handwritten_whole_condition_generator_rechecks
running 1 test
test handwritten_whole_condition_generator_rechecks ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 21 filtered out; finished in 0.34s


exit: 0; elapsed: 1.785s
```

```text
python3 -B tools/derive/test_derive.py -v PropertyGeneration.test_refined_shrink_candidates_keep_all_fields_and_work_budget
test_refined_shrink_candidates_keep_all_fields_and_work_budget (__main__.PropertyGeneration) ... ok

----------------------------------------------------------------------
Ran 1 test in 7.517s

OK

exit: 0; elapsed: 7.685s
```

新しい Rust の二件は0.37秒・0.34秒、Python の一件は7.517秒であり、いずれも10秒未満である。長い試験には分類しない。

## 途中の検査と局所の検査

各検査のコマンドには1200秒の上限を付けた。上限へ達したコマンドはない。

```text
cargo test -p benitoite --test property_library
running 22 tests
test handwritten_whole_condition_generator_rechecks ... ok
test bounded_shrinkers_keep_refinements ... ok
test result: ok. 20 passed; 0 failed; 2 ignored; 0 measured; 0 filtered out; finished in 8.37s
exit: 0; elapsed: 8.468s
```

```text
cargo build -p benitoite --all-targets
Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.08s

exit: 0; elapsed: 0.133s
```

```text
cargo clippy -p benitoite --all-targets -- -D warnings
Checking benitoite v0.0.13 (<repo>/crates/benitoite)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.25s

exit: 0; elapsed: 0.330s
```

```text
cargo fmt --all -- --check
exit: 0; elapsed: 3.746s
```

property_library の既存の長い試験の除外2件はそのままである。fmt の差分はなく、cargo fmt による書換えは行っていない。変更した三つの Python ファイルの ast.parse による構文の検査も成功した。

Python 全件の最初の実行は既存の JsonGeneration.test_refined_alias_decode_checks_fields_then_whole の apply で manifest differs from current generation plan となった。

```text
python3 -B tools/derive/test_derive.py
Ran 67 tests in 148.393s
FAILED (errors=1)
exit: 1
```

この実行中に all-targets のビルドを並行させていた。derive.py の tool のハッシュには BENITOITE と INVENTORY の実行ファイルも含まれるため、ビルドによる更新が原因と考え、ビルドと clippy の終了後、これらのファイルを更新するコマンドと並行させずに全件を再実行した。既存の試験やハッシュ照合は変更していない。最終の結果は以下に示す。

```text
python3 -B tools/derive/test_derive.py
...................................................................
----------------------------------------------------------------------
Ran 67 tests in 128.139s

OK

exit: 0; elapsed: 128.217s
```

67件の全件が成功した。既存の JSON の失敗も再発していない。以降は Python の生成・apply と実行ファイルのビルドを並行させていない。

手書きの経路の試験を最終の縮小値まで確認する形に補強した後、property_library と build・clippy・fmt を再確認した。上の出力は補強後のものである。再実行はこの試験入力の変更によるものであり、lib 全件を繰り返してはいない。

局所の検査の最後に lib 全件を一度実行した。存在の確認は別の `cargo test -p benitoite --lib -- --list` で行い、`2154 tests, 0 benchmarks`、終了0だった。

```text
cargo test -p benitoite --lib
running 2154 tests
test result: FAILED. 2115 passed; 6 failed; 33 ignored; 0 measured; 0 filtered out; finished in 115.60s
exit: 101; elapsed: 115.769s
```

全2,154件の内訳は成功2,115件・sandbox の既知の失敗6件・既存の除外33件である。先行単位と件数は同じであり、それ以外の失敗はない。終了101を全件成功とは数えない。失敗した完全名は以下である。

```text
runtime::io::http::tests::continue_waits_for_writable_before_reading_body_and_sends_once
    runtime::io::http::tests::rejected_connection_closes_only_after_discard_limit
    runtime::io::http::tests::rejected_connection_closes_when_peer_shuts_down_write
    runtime::io::http::tests::rejected_connection_deadline_survives_registration_retry
    runtime::io::http::tests::resume_finishes_pending_response_without_replacement_bytes
    runtime::io::http::tests::stopping_an_exchange_with_a_pending_or_dispatched_release_closes_without_waiting
```

失敗の出力はソケット操作の `Operation not permitted (os error 1)` または `PermissionDenied, message: "Operation not permitted"` である。

## 作業末の grep と変更の範囲

共通の指示10のコマンドを実行した。

```sh
git diff 8451caa5ed9095b02e2c13f0cefe5fe780ba1d1f -- crates/benitoite/src crates/benitoite/examples | grep -E '^\+.*(\.unwrap\(\)|\.expect\(|\bas (usize|u64|u32|i64|i32|u8|u16|i128)\b|=> true|unwrap_or|filter_map|continue;)'
```

出力0行、grep の終了1である。対象の Rust の本番のソースと examples には差分自体がなく、試験のモジュールの外の該当行も0行である。事実や義務を落とす変更はない。Python の補助の生成する widen は基の型へ値を渡すが、narrow の期待型付きの Refinement.check を候補ごとに実行する義務は維持する。Error を成功へ置き換えず、標準の refineShrinker の Skip へ渡す。

本番の Python は21行追加・11行削除、試験は180行追加・削除0行である。削除したのは補助へ移した本体とモジュールの説明の旧行だけである。試験の削除・期待の緩和・新しい ignore はない。

## 計画からのずれと申し送り

R40.22 で縮小のアダプタの組立てまで先に入ったため、R40.23 の本番の変更はその処理の移動である。指定された新しい二試験と derive の全候補の試験により、区間・長さ・非空・文字数と全体条件の維持を確認した。標準のソースは変えていないため、gen_skill と標準本体を確認する個別四件、標準の宣言を変える単位の desugar_export 全件は対象外である。

検査の並行実行中の実行ファイルの更新によると考えられる manifest の不一致が一度あり、ビルド完了後の Python 全件で成功を確認した。今後は derive の preview/apply の検査と、BENITOITE・INVENTORY を更新するビルドを重ねない。

checks.md 第2節の work は取りまとめが実施する指定であり、担当では未実施である。Lean のビルド・check-formal.sh・golden の network の10入力・既存の長い二試験の明示実行も未実施である。20分を超えたコマンドはない。追加の設計判断待ちや未実装の項目はない。レビュー・取り込みと受け入れの判断は取りまとめへ委ねる。

最終の `git diff --check` は出力なし・終了0である。本記録に手元の絶対パスがないこと、行末の空白とコードの囲みの欠落がないことも確認した。
