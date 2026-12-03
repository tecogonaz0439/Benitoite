# R50.20r 別名をリストの要素に置く形の誤った拒否を直す

2026-11-26。基準は `51d57833c94b569f881bcf1bc38f9716534a0970`、作業のブランチは `m014/r50.20r` である。原因の調査は同じディレクトリの [investigation.md](investigation.md) にある。設計者の決定（2026-11-26）に従い、案 B2 で直した。比較の入力（生成器）は変えていない。ビルド・試験・作業末の検査は m1macmini で行った。

## 変えた箇所

`crates/benitoite/src/typeck/context.rs`（53 行の追加、2 行の削除）。

- `prepare_list_destination_contexts`: 要素の義務の文脈を呼び出しの引数の文脈へ付け替えるとき、義務ごとに元の文脈と付け替えた先の文脈を `ListElementMove` として返す。付け替えの判定そのものは変えていない。
- `restore_list_element_contexts`（新設）: `finish_binding_values` の後に呼ぶ。付け替えた義務の出どころの型（束縛の値の関係を補った後の型）が読む局所が、付け替えた先の文脈に揃っていなければ、その義務だけを元の文脈（要素の位置の文脈）へ戻す。
- 義務の判定の前の手順で、上の二つを `finish_slot_values`・`finish_binding_values` の前後に置いた。`finish_slot_values` が読む文脈は変わらない。

設計書 [02-05「行き先から選ぶ型引数と要素型」](../../../../design/02-impl/02-05-typechecker.md#行き先から選ぶ型引数と要素型)に、要素の義務の文脈の選び方を一段落で加えた。付け替えはこれまで設計書に書かれていなかったので、付け替えの条件と、今回の戻す条件をあわせて書いた。

## 試験

`crates/benitoite/tests/refinement_domains.rs` に表の形の試験 `aliased_precise_results_as_list_elements` を加えた（11 行）。

| 行 | 期待 |
|---|---|
| `List.concatenate` の鎖（1・2・3・4・8）の後の別名を `[final]` に置く | 受理 |
| `List.append(xs: [0], x: 1)` の別名 | 受理 |
| `List.length([0, 1])` の別名（`List[Integer]` の要素） | 受理 |
| 別名を使わない・注釈つきの別名・局所の引数・空のリテラル（対照） | 受理 |

受理の期待は、各行と同じ入力を `formal-check` で Rust の型付き入力として Lean の実入口（`surfaceCheck`）に渡し、Lean が受理したことによる。対照の 4 行は修正の前から受理する。修正の前の `context.rs` に戻すと、この試験は最初の行（鎖 1）で E0474 により失敗し、修正の後は通ることを確かめた。

調査の残る形（行き先の型が呼び出しの引数のスロットを読み、出どころの型が後の局所を読む義務）の実例は作れなかった。値でない引数（`List.reverse(xs: input)` など）を持つ呼び出しの結果を別名に束縛してリストの要素に置く形、要素に別の呼び出しを並べる形など 9 本を試し、Rust はすべて受理した（うち 7 本を `formal-check` に渡し、Lean も受理した）。結果型が値でない引数の長さを読む形（`List[List[Integer]{r | List.length(r) = List.length(input) + 1}]` へ `List.append(xs: List.reverse(xs: input), x: 1)` の結果を返す形）は、別名の有無によらず E0474 である。これは値の項を作れない引数のスロットを読む層を閉じるときに除く既存の規則（02-05「呼び出しの結果型の閉じ方」）によるもので、残る形ではない。実例が無いので、試験には固定していない。

## 検査

| コマンド（m1macmini） | 終了状態 | 外側の時間 |
|---|---|---|
| `cargo fmt --all -- --check` | 1（試験の 2 箇所の整形。`cargo fmt --all` で直してコミットに含めた） | 数秒 |
| `cargo test --release -p benitoite --test refinement_domains`（修正の後） | 0（81 件） | 68 秒 |
| 同じ試験の `aliased`、修正の前の `context.rs` | 失敗（意図した失敗。鎖 1 の行で E0474） | 約 1 分 |
| `bash scripts/check.sh --level work --base 51d57833c94b569f881bcf1bc38f9716534a0970 --dry-run` | 0。選んだ単位は fmt・lint_default・lib_default・tests_related（全統合ターゲット）・source_rules・skill_generated・spec_tally | 数秒 |
| `bash scripts/check.sh --level work --base 51d57833c94b569f881bcf1bc38f9716534a0970` | 1。fmt・lint_default・lib_default は通り、tests_related の `random_programs` の `random_differential` が 60 秒の上限を超えて（72.8 秒、反例 0）失敗し、そこで止まった | 825 秒 |
| `cargo test -p benitoite --test random_programs random_differential`（debug）を基準の `context.rs` と修正後で交互に二回ずつ | 基準 72.2・72.1 秒、修正後 72.1・72.2 秒（いずれも反例 0 で上限超過） | 約 8 分 |
| `cargo test -p benitoite --no-fail-fast` に、止まった後の統合ターゲット 14（`reference_examples` から `vm_reference_cells` まで）を `--test` で名指し | 0（295 件） | 213 秒 |
| `bash scripts/check.sh --level work --base 51d57833c94b569f881bcf1bc38f9716534a0970 --only source_rules,skill_generated,spec_tally` | 0 | 1 秒 |

`formal-check`（release の CLI、機能 `formal-exchange`、`repo/formal/.lake/build/bin/surfaceCheck` を読み取りだけで使用）で、比較の入力（`n = 4`・`8`）、試験の 11 行、調査の最小の形 3 本、残る形の候補 7 本の計 23 本を Rust と Lean の両方が受理した。節 16.5 の全入力（本文の重複を除いて 205）を `check` した結果は 0.0.13 と同じ（受理 148、E0208 が 57）である。

## レビューの処置

レビュー（`8f4a8e515` が対象）の判定は、重・中の所見なしで取り込んでよい、だった。軽の所見を次のとおり処置した。

| 所見 | 内容 | 処置 |
|---|---|---|
| 2（軽・机上） | `restore_list_element_contexts` は戻す条件を出どころの型の局所だけで決めている。行き先の型に、要素の位置の文脈に無い呼び出しの開いたスロットが残る場合、戻すと sort を引けず処理系の不具合（終了 3）になりうる | 戻す条件に、確定した行き先の型が読む引数のスロットが要素の位置の文脈に全て在ることを加えた。揃わなければ付け替えのまま判定する（受理は広がらない）。補助の関数 `slots_present_in` を足した（`context.rs` に 41 行の追加） |
| 3 | `finish_slot_values` は付け替えた先の文脈で関係を決めるので、要素のスロットに別名との関係が付かず、Lean より関係が一つ少ない状態になりうる | 申し送りに記録した。コードは変えていない |
| 4（軽） | 試験の表に、match の腕の block・if の枝・入れ子のリストの行と、長さを越えて言い張る拒否の行を足す | 4 行を足した（受理 3 行、E0475 の拒否 1 行）。受理の 3 行は基準で E0474、修正後に受理し、`formal-check` で Lean も受理した。拒否の行は Rust の拒否の固定であり、Lean の判定は根拠にしない（`formal-check` は Rust が拒否した入力を Lean に渡さない） |

処置の後に m1macmini で走らせた検査は次のとおりである。

| コマンド | 終了状態 | 外側の時間 |
|---|---|---|
| `cargo fmt --all --check` | 0 | 数秒 |
| `cargo clippy -p benitoite --lib --tests --examples --no-default-features --features gc-mark-sweep` | 0（警告なし） | 数十秒 |
| `cargo test -p benitoite --lib typeck::`（debug） | 0（615 件） | 106 秒 |
| `cargo test --release -p benitoite --test refinement_domains` | 0（81 件） | 64 秒 |

節 16.5 の全入力の `check` は 0.0.13 と同じ（受理 148、E0208 が 57）で、比較の入力（`n = 4`・`8`）、鎖 1・4・8、`append`・`length`、足した受理の 3 行の計 10 本を、`formal-check` で Rust と Lean の両方が受理した。作業末の検査の全体は、指示により走らせていない。

## 計画からのずれ

- 作業末の検査の `tests_related` は、統合試験を名指ししなかったので、全統合ターゲットを走らせた。
- 作業末の検査は `random_differential` の時間の上限で止まった。基準の版でも同じ機械で同じ時間（約 72 秒）になり、この変更によるものではない（R50.20n の申し送りの遅れと同じ）。止まった後の統合ターゲットと残りの単位（source_rules・skill_generated・spec_tally）を上の表のとおり別に走らせ、すべて通った。作業末の検査の一度の実行という指定からは外れる。

## 申し送り

- `random_differential` は m1macmini の debug ビルドで基準の版でも約 72 秒で、60 秒の上限を超える。作業末の検査の `tests_related` は、これが直るまで失敗で止まる。

- `finish_slot_values` は要素の義務の付け替えた先の文脈（呼び出しの引数の文脈）でスロットの関係を決める。そのため、`restore_list_element_contexts` が戻した要素では、要素のスロットに別名との関係（`= final`）が付かず、Lean より関係が一つ少ない状態になりうる。前提が少ないので受理を狭める側にだけ働き、P1 は崩さない（レビューの所見 3）。
- P1 の全件の確認（全比較）は、設計者の決定により段末の前の全比較にまとめる。この作業では走らせていない。
- 節 16.5 の `n = 1024` の本文が 0.0.13 から E0208 で拒否される件と、`formal-check` で `n = 128` の交換の JSON が入れ子の上限 256 を超える件は、扱いを決めていない（investigation.md の「設計者に問う点」の 3）。

## 取り込みの後の作業末の検査

統合の枝 `m014/r50-f-int` の `c6341c636`（R50.20t・R50.20s・`random_differential` の予算の変更・R50.20r の取り込みを含む）を、m1macmini の新しい作業木で検査した。

| コマンド | 終了 | 外側の時間 | 選ばれた単位 |
|---|---|---|---|
| `bash scripts/check.sh --level work --base 51d57833c94b569f881bcf1bc38f9716534a0970` | 0 | 1,104 秒 | fmt・lint_default・lib_default・tests_related（全統合ターゲット）・source_rules・skill_generated・spec_tally・python_syntax・migrate_selftests・policy_selftest |

`random_differential` は予算 180 秒の下で通った。
